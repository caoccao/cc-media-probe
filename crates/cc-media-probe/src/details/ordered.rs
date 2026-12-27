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

//! The fields of a record in the order of its syntax, where the presence flags that the details do not keep leave
//! fields optional, and a cut leaves every field after it absent: the rule that DTS's records and AC-4's follow, alone
//! as inside their details (`json-output.md` section 2, "Alone or nested").

use super::Shape;

/// A field in the order of the syntax, with whether it is present.
#[derive(Clone, Copy)]
pub(crate) enum Field {
  /// A field that the syntax reads here: once one is absent, every field after it is.
  Required(bool),
  /// A field that a presence flag that the details do not keep may leave out.
  Optional(bool),
  /// A field that the branch taken leaves out.
  Absent(bool),
}

impl Field {
  /// A field that the syntax reads where `read`, and leaves out otherwise.
  pub(crate) fn when(read: bool, present: bool) -> Field {
    if read {
      Field::Required(present)
    } else {
      Field::Absent(present)
    }
  }
}

/// The shape of `fields` in the order of the syntax: every required field present, the leading ones up to a cut, or
/// none; a field present after a cut, or one that the branch leaves out, is invalid.
pub(crate) fn ordered(fields: &[Field]) -> Shape {
  let mut cut = false;
  let mut any = false;
  for &field in fields {
    match field {
      Field::Absent(true) => return Shape::Invalid,
      Field::Required(true) | Field::Optional(true) if cut => return Shape::Invalid,
      Field::Required(true) | Field::Optional(true) => any = true,
      Field::Required(false) => cut = true,
      Field::Optional(false) | Field::Absent(false) => {}
    }
  }
  match (any, cut) {
    (false, _) => Shape::Empty,
    (true, true) => Shape::Prefix,
    (true, false) => Shape::Complete,
  }
}

/// Whether any of `fields` after the one at `place` is present.
pub(crate) fn any_after(fields: &[Field], place: usize) -> bool {
  any(fields.get(place.saturating_add(1)..).unwrap_or_default())
}

/// Whether any of `fields` is present.
pub(crate) fn any(fields: &[Field]) -> bool {
  fields.iter().any(|field| {
    matches!(
      field,
      Field::Required(true) | Field::Optional(true) | Field::Absent(true)
    )
  })
}
