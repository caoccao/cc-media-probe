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

//! What a root record inside another is given of its value (`crate::form::root`): its map as the format holds it, which
//! the record reads strictly itself, since it reads its version first and then its body against that version; and any
//! other value as `Strict` gives it, which no record is.

use std::fmt;

use serde::de::{Deserializer, EnumAccess, Error, MapAccess, SeqAccess, Visitor};

use super::visitor::StrictVisitor;

/// The strict visitor of a root record, which gives the record its map unwrapped.
pub(super) struct RootGate<'slot, Read>(StrictVisitor<'slot, Read>);

impl<'slot, Read> RootGate<'slot, Read> {
  pub(super) fn new(visitor: StrictVisitor<'slot, Read>) -> RootGate<'slot, Read> {
    RootGate(visitor)
  }
}

/// Hands a value that is no map to the strict visitor.
macro_rules! no_record {
  ($($method:ident($($value:ident: $type:ty)?)),* $(,)?) => {
    $(
      fn $method<Failure: Error>(self $(, $value: $type)?) -> Result<Read::Value, Failure> {
        self.0.$method($($value)?)
      }
    )*
  };
}

impl<'input, Read: Visitor<'input>> Visitor<'input> for RootGate<'_, Read> {
  type Value = Read::Value;

  fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.0.expecting(formatter)
  }

  no_record! {
    visit_bool(value: bool), visit_i64(value: i64), visit_u64(value: u64), visit_i128(value: i128),
    visit_u128(value: u128), visit_f64(value: f64), visit_char(value: char), visit_str(value: &str),
    visit_bytes(value: &[u8]), visit_none(), visit_unit(),
  }

  fn visit_some<Inner: Deserializer<'input>>(self, deserializer: Inner) -> Result<Read::Value, Inner::Error> {
    deserializer.deserialize_any(self)
  }

  fn visit_newtype_struct<Inner: Deserializer<'input>>(self, deserializer: Inner) -> Result<Read::Value, Inner::Error> {
    deserializer.deserialize_any(self)
  }

  fn visit_seq<Items: SeqAccess<'input>>(self, items: Items) -> Result<Read::Value, Items::Error> {
    self.0.visit_seq(items)
  }

  fn visit_map<Members: MapAccess<'input>>(self, members: Members) -> Result<Read::Value, Members::Error> {
    self.0.into_read::<Members::Error>()?.visit_map(members)
  }

  fn visit_enum<Access: EnumAccess<'input>>(self, access: Access) -> Result<Read::Value, Access::Error> {
    self.0.visit_enum(access)
  }
}
