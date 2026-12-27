/*
* Copyright (c) 2026-2027. caoccao.com Sam Cao
* All rights reserved.

* Licensed under the Apache License, Version 2.0 (the "License");
* you may not use this file except in compliance with the License.
* You may obtain a copy of the License at

* http://www.apache.org/licenses/LICENSE-2.0

* Unless required by applicable law or agreed to in writing, software
* distributed under the License is distributed on an "AS IS" BASIS,
* WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
* See the License for the specific language governing permissions and
* limitations under the License.
*/

//! The fields that the details keep of a parameter set's walk, in the order of its syntax, as the rules of the details
//! check them, and the values that no Exp-Golomb code gives (R36).

use super::layout::{Item, Role, Value};
use crate::details::Shape;
use crate::details::ordered::{Field, ordered};

/// The field of the rules that `item` gives.
fn field(item: Item) -> Field {
  match (item.taken, item.role) {
    (false, _) => Field::Absent(item.present),
    (true, Role::Optional) => Field::Optional(item.present),
    (true, _) => Field::Required(item.present),
  }
}

/// Whether no value of `numbers` is the one that an Exp-Golomb code within 31 leading zero bits never gives (ITU-T
/// H.264 section 9.1): `u32::MAX` for a `ue(v)`, `i32::MIN` for an `se(v)`.
pub(crate) fn codes_fit(unsigned: &[Option<u32>], signed: &[Option<i32>]) -> bool {
  !unsigned.contains(&Some(u32::MAX)) && !signed.contains(&Some(i32::MIN))
}

/// Whether the configuration record's sets come first in a list in the order read, whose sets `recorded` says are the
/// record's: the stream's own data is read after the record.
pub(crate) fn record_first(recorded: impl Iterator<Item = bool>) -> bool {
  recorded.skip_while(|recorded| *recorded).all(|recorded| !recorded)
}

/// The fields that the details keep of a walk, in the order of the syntax.
pub(crate) fn kept_order(walk: impl FnOnce(&mut dyn FnMut(Item))) -> Vec<Field> {
  let mut order = Vec::new();
  walk(&mut |item: Item| {
    if item.role != Role::Run {
      order.push(field(item));
    }
  });
  order
}

/// The shape of a set whose walk is `items`: `Invalid` where its fields follow no branch of its syntax, where one holds
/// a value that its syntax element cannot, or where one stands after a value that stops the reader, and `Malformed`
/// where such a value is the last.
pub(crate) fn set_shape(items: impl Fn(&mut dyn FnMut(Item))) -> Shape {
  let (mut stopped, mut follows) = (false, true);
  items(&mut |item| {
    if item.present && item.role != Role::Run {
      follows &= !stopped && item.value != Value::Impossible;
      stopped |= item.value == Value::Stopping;
    }
  });
  let shape = ordered(&kept_order(items));
  match (follows, stopped) {
    (false, _) => Shape::Invalid,
    // A value that ends fields read alone, as a sub-layer's count of buffers, leaves none of them out.
    (true, true) if shape != Shape::Invalid => Shape::Malformed,
    (true, _) => shape,
  }
}
