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

//! `DetailsKind`, the form of a typed detail of a kind that this version knows (`json-output.md` section 8), and
//! `write_details`, which writes one: its `kind`, then its members. Its members are read as they come, each once, as
//! the kind reader of `crate::form` hands them over. The toy format's details of repository builds were the first
//! known kind, and FLAC's codec details of plan Phase 4, task 1, the first of every build, so both are compiled with
//! the `serde` feature alone since then.

use serde::Serializer;
use serde::de::{DeserializeOwned, Error, MapAccess};
use serde::ser::SerializeMap;

use super::DetailValue;
use super::constants::DETAIL_VALUE_MESSAGE;
use crate::form::{KIND_MEMBER, Member};

/// The form of a typed detail of a kind that this version knows.
pub(crate) trait DetailsKind: Sized {
  /// The names of its own members, which it reads beside the three lists of every detail (`DetailLists::MEMBERS`).
  const MEMBERS: &'static [&'static str];

  /// The detail with no member read yet.
  fn unread() -> Self;

  /// Checks the discriminator for detail types shared by several variants.
  fn check_kind(&self, _kind: &str) -> Result<(), &'static str> {
    Ok(())
  }

  /// Reads `member`, one of `MEMBERS`; a member read twice is malformed.
  fn read_member<'input, Members: MapAccess<'input>>(
    &mut self,
    member: Member<'_, '_, Members>,
  ) -> Result<(), Members::Error>;

  /// The detail once its members are read, or the message of the rule that they break, such as a required member
  /// that is missing; a member that a later revision added, which an earlier one's object lacks, is given the
  /// default of its type (`json-output.md` section 5.2), as the review of plan Phase 3, task 12, asked of the toy's
  /// titles.
  fn whole(self) -> Result<Self, &'static str>;

  /// Writes its members, after the kind.
  fn write_members<Map: SerializeMap>(&self, map: &mut Map) -> Result<(), Map::Error>;
}

/// Writes `details`, of the kind `kind`: the kind first, then its members.
pub(crate) fn write_details<Output: Serializer, Details: DetailsKind>(
  serializer: Output,
  kind: &str,
  details: &Details,
) -> Result<Output::Ok, Output::Error> {
  details.check_kind(kind).map_err(serde::ser::Error::custom)?;
  let mut map = serializer.serialize_map(None)?;
  map.serialize_entry(KIND_MEMBER, kind)?;
  details.write_members(&mut map)?;
  map.end()
}

/// Reads the value of `member`, of the name `name`, into `slot`, which a detail holds once: a member named twice is
/// malformed, as Serde's derive of a struct refuses it with `duplicate_field`.
pub(crate) fn read_once<'input, Value: DeserializeOwned, Members: MapAccess<'input>>(
  slot: &mut Option<Value>,
  name: &'static str,
  member: Member<'_, '_, Members>,
) -> Result<(), Members::Error> {
  if slot.is_some() {
    return Err(Members::Error::duplicate_field(name));
  }
  *slot = Some(member.value.read()?);
  Ok(())
}

/// Reads the value of `member` into `slot`, which a detail holds once, from the form of its type, so that a 64-bit
/// integer comes from a decimal string and a byte string from lowercase hexadecimal (`DetailValue`): a member named
/// twice, by the name `name`, is malformed, and so is a value that is not in the form of its type.
pub(crate) fn read_value_once<'input, Value: DetailValue, Members: MapAccess<'input>>(
  slot: &mut Option<Value>,
  name: &'static str,
  member: Member<'_, '_, Members>,
) -> Result<(), Members::Error> {
  if slot.is_some() {
    return Err(Members::Error::duplicate_field(name));
  }
  let form: Value::Form = member.value.read()?;
  *slot = Some(Value::from_form(form).ok_or_else(|| Members::Error::custom(DETAIL_VALUE_MESSAGE))?);
  Ok(())
}

/// Writes `value` under `name` in the form of its type where it is present; an absent value is no member.
pub(crate) fn write_value<Map: SerializeMap, Value: DetailValue>(
  map: &mut Map,
  name: &'static str,
  value: Option<&Value>,
) -> Result<(), Map::Error> {
  value.map_or(Ok(()), |value| map.serialize_entry(name, &value.to_form()))
}
