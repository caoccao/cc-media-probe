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

//! `Rooted`, a root record's version with its other members, read version first (plan section 8.8). The members
//! before `schema_version` are held; the version is read and checked, so a missing version or another version is the
//! version error before any other member can fail to decode; then the held members are decoded, followed by the rest
//! as they come, all of them strictly and in the order written.
//!
//! A root record read alone checks its major version. A root record nested in another, as an entry's report or an
//! error record's partial report, compares its version with that of the record that holds it, as soon as it has read
//! it and before it decodes its own body (thirteenth review). The record that holds it already has a version of this
//! major and reads strictly, so a null or a repeated name before the nested record's version is malformed input,
//! while every other failure comes after the version error, whatever the order of the parent's members.
//!
//! A member's name before the version is read as any value, as the fifteenth review asked: a name that is not a
//! string, such as an integer key of CBOR, is held with its value and fails once the version is checked, as a value
//! that JSON does not carry.
//!
//! The record itself is asked for with `deserialize_any` too, as the eighteenth review asked: ciborium dropped a
//! tag around a whole detection when the record was asked for as a map, so the detection read in either order. A
//! root record in a tag is no object, and fails at once as a value that JSON does not carry, as an array fails as no
//! record. A nested root record is asked for as a value of no known type, since its type is known only once its
//! version is: the record that holds it refuses a null, a repeated name and a value that JSON does not carry before
//! that version, and its own body, read as a record, refuses the name of `serde_json`'s private map after the version
//! error, as the table of `json-output.md` section 2 orders them (eighteenth review).
//!
//! It takes its map from the record that holds it as the format holds it, and wraps it once, as one read alone does,
//! so that a record is read by the same code at whatever level it stands. Wrapped a second time, every type of a
//! report would be checked twice in a document, and compiled again for it (revision 249 of the plan).

use std::collections::HashSet;
use std::fmt;
use std::marker::PhantomData;
use std::vec;

use serde::de::value::MapAccessDeserializer;
use serde::de::{DeserializeSeed, EnumAccess, Error, Expected, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::constants::{
  ARBITRARY_PRECISION_NAME, HOLDER_VERSION_LABEL, MISSING_VERSION_MESSAGE, NESTED_VERSION_MESSAGE,
  NOT_JSON_VALUE_MESSAGE, OTHER_MAJOR_VERSION_MESSAGE, READ_ROOT_NAME, READER_VERSION_LABEL, ROOT_RECORD_EXPECTING,
  SCHEMA_VERSION_MEMBER, VERSION_TEXT_MESSAGE,
};
use super::held::HeldValue;
use super::numbers;
use super::scope::{ScopedRead, read_in_scope};
use super::strict::{Holder, StrictMap};
use crate::document::SchemaVersion;

/// A root record as read: its version, of this major, and the members of its body, which hold no version.
pub(crate) struct Rooted<Body> {
  pub(crate) version: SchemaVersion,
  pub(crate) body: Body,
}

impl<'input, Body: Deserialize<'input>> Deserialize<'input> for Rooted<Body> {
  fn deserialize<Input: Deserializer<'input>>(deserializer: Input) -> Result<Rooted<Body>, Input::Error> {
    read_in_scope(deserializer, RootRead(PhantomData))
  }
}

/// The read of a root record in its scope: alone, or inside the body of another of a known version.
struct RootRead<Body>(PhantomData<Body>);

impl<'input, Body: Deserialize<'input>> ScopedRead<'input> for RootRead<Body> {
  type Value = Rooted<Body>;

  /// A root record read alone, against this version's major.
  fn alone<Input: Deserializer<'input>>(self, deserializer: Input) -> Result<Rooted<Body>, Input::Error> {
    deserializer.deserialize_any(RootVisitor {
      nested: false,
      holder: None,
      body: PhantomData,
    })
  }

  fn within<Input: Deserializer<'input>>(
    self,
    deserializer: Input,
    holder: Holder,
  ) -> Result<Rooted<Body>, Input::Error> {
    let visitor = RootVisitor {
      nested: true,
      holder,
      body: PhantomData,
    };
    deserializer.deserialize_unit_struct(READ_ROOT_NAME, visitor)
  }
}

/// The members of a root record before its version, in their order, each with its name where that is a string.
type HeldMembers = Vec<(Option<String>, HeldValue)>;

/// Reads a root record's map, version first, beside the version of the record that holds it, if any.
struct RootVisitor<Body> {
  /// Whether the record is read inside another read of the form, which is strict from the record's first member on.
  nested: bool,
  holder: Holder,
  body: PhantomData<Body>,
}

impl<'input, Body: Deserialize<'input>> RootVisitor<Body> {
  /// The members through the version, which each read holds or takes as any value.
  fn through_version<Members: MapAccess<'input>>(
    &self,
    mut members: Members,
  ) -> Result<(HeldMembers, SchemaVersion), Members::Error> {
    let mut held = Vec::new();
    loop {
      let Some(name) = members.next_key::<HeldValue>()? else {
        return Err(missing_version(&held, self));
      };
      let name = match name {
        HeldValue::Text(name) if name == SCHEMA_VERSION_MEMBER => {
          return Ok((held, version_of(members.next_value::<HeldValue>()?)?));
        }
        HeldValue::Text(name) => Some(name),
        _ => None,
      };
      held.push((name, members.next_value::<HeldValue>()?));
    }
  }
}

impl<'input, Body: Deserialize<'input>> Visitor<'input> for RootVisitor<Body> {
  type Value = Rooted<Body>;

  fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(ROOT_RECORD_EXPECTING)
  }

  /// A tagged value of ciborium around the whole record, which JSON does not carry (eighteenth review).
  fn visit_enum<Access: EnumAccess<'input>>(self, _access: Access) -> Result<Rooted<Body>, Access::Error> {
    Err(Access::Error::custom(NOT_JSON_VALUE_MESSAGE))
  }

  fn visit_map<Members: MapAccess<'input>>(self, mut members: Members) -> Result<Rooted<Body>, Members::Error> {
    let (held, version) = if self.nested {
      self.through_version(StrictMap::new(&mut members, self.holder, false))?
    } else {
      self.through_version(&mut members)?
    };
    check_version::<Members::Error>(version, self.holder)?;
    let body = Body::deserialize(MapAccessDeserializer::new(StrictMap::with_names(
      ChainedMembers {
        held: held.into_iter(),
        pending: None,
        live: members,
      },
      HashSet::from([SCHEMA_VERSION_MEMBER.to_owned()]),
      Some(version),
    )))?;
    Ok(Rooted { version, body })
  }
}

/// The version error of a map that ended without a version. A map of the one member that `serde_json`'s
/// `arbitrary_precision` gives for a number, with a number's text, is that number at the root, so the root is no
/// object, in every build, as a build without the feature reads it and as the maintainer chose at the nineteenth
/// review: the review read `1.25` as a document, which failed as no object without the feature and as a root record without
/// its version with it.
fn missing_version<Failure: Error>(held: &[(Option<String>, HeldValue)], expected: &dyn Expected) -> Failure {
  if let [(Some(name), HeldValue::Text(text))] = held
    && name == ARBITRARY_PRECISION_NAME
    && let Some(unexpected) = numbers::unexpected(text)
  {
    return Failure::invalid_type(unexpected, expected);
  }
  Failure::custom(MISSING_VERSION_MESSAGE)
}

/// The version that a member holds, read as any value so that one of another type, a number or `null` alone, is the
/// version error too (fourteenth review). Inside a strict read, the parent has refused a `null` already.
fn version_of<Failure: Error>(value: HeldValue) -> Result<SchemaVersion, Failure> {
  match value {
    HeldValue::Text(text) => SchemaVersion::from_text(&text).map_err(Failure::custom),
    _ => Err(Failure::custom(VERSION_TEXT_MESSAGE)),
  }
}

/// The version error, or nothing: a nested record has the version of the record that holds it, and a record read
/// alone has this version's major.
fn check_version<Failure: Error>(version: SchemaVersion, holder: Holder) -> Result<(), Failure> {
  match holder {
    Some(holder) if version != holder => Err(Failure::custom(format!(
      "{NESTED_VERSION_MESSAGE}: {}; {HOLDER_VERSION_LABEL} {}",
      version.to_text(),
      holder.to_text()
    ))),
    None if version.major() != SchemaVersion::CURRENT.major() => Err(Failure::custom(format!(
      "{OTHER_MAJOR_VERSION_MESSAGE}: {}; {READER_VERSION_LABEL} {}",
      version.to_text(),
      SchemaVersion::CURRENT.to_text()
    ))),
    _ => Ok(()),
  }
}

/// The body's members: the held ones first, as they were read, then those after the version, from the input. The
/// map around them reads both strictly and notes every name, so a repeated name fails where it stands. A held member
/// whose name is not a string has no name, and fails where it stands.
struct ChainedMembers<Members> {
  held: vec::IntoIter<(Option<String>, HeldValue)>,
  pending: Option<HeldValue>,
  live: Members,
}

impl<'input, Members: MapAccess<'input>> MapAccess<'input> for ChainedMembers<Members> {
  type Error = Members::Error;

  fn next_key_seed<Seed: DeserializeSeed<'input>>(
    &mut self,
    seed: Seed,
  ) -> Result<Option<Seed::Value>, Members::Error> {
    match self.held.next() {
      Some((None, _)) => Err(Members::Error::custom(NOT_JSON_VALUE_MESSAGE)),
      Some((Some(name), value)) => {
        self.pending = Some(value);
        seed
          .deserialize(IntoDeserializer::<Members::Error>::into_deserializer(name))
          .map(Some)
      }
      None => self.live.next_key_seed(seed),
    }
  }

  fn next_value_seed<Seed: DeserializeSeed<'input>>(&mut self, seed: Seed) -> Result<Seed::Value, Members::Error> {
    match self.pending.take() {
      Some(value) => seed.deserialize(IntoDeserializer::<Members::Error>::into_deserializer(value)),
      None => self.live.next_value_seed(seed),
    }
  }
}

#[cfg(test)]
mod tests {
  use serde::Deserialize;

  use super::Rooted;

  /// The body of a root record that holds another of its kind, as an error record holds a report.
  #[derive(Deserialize)]
  struct Body {
    name: String,
    inner: Option<Box<Rooted<Body>>>,
  }

  /// The names of the records of that text, the outermost first, or why it does not read.
  fn names(text: &str) -> Result<Vec<String>, String> {
    let mut next = Some(serde_json::from_str::<Rooted<Body>>(text).map_err(|error| error.to_string())?);
    let mut names = Vec::new();
    while let Some(Rooted { body, .. }) = next {
      names.push(body.name);
      next = body.inner.map(|inner| *inner);
    }
    Ok(names)
  }

  /// This compiles only while a record inside another is read by the code that reads one alone: were its map wrapped
  /// once more at each level, the types of a record that holds its own kind would never end.
  #[test]
  fn a_record_that_holds_its_own_kind_is_read_by_one_reader_at_every_level() {
    let text = r#"{"schema_version": "1.0", "name": "a", "inner":
      {"name": "b", "inner": {"schema_version": "1.0", "name": "c"}, "schema_version": "1.0"}}"#;
    assert_eq!(names(text), Ok(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]));
    // Each record inside is held to the version around it, and read strictly before its version and after it.
    let refused = |inner: &str, message: &str| {
      let read = names(&format!(
        r#"{{"schema_version": "1.0", "name": "a", "inner": {inner}}}"#
      ));
      assert!(
        read.as_ref().is_err_and(|error| error.contains(message)),
        "{inner}: {read:?}"
      );
    };
    refused(r#"{"name": 1, "schema_version": "1.1"}"#, "version");
    refused(r#"{"name": null, "schema_version": "2.0"}"#, "null");
    refused(r#"{"name": "b", "name": "b", "schema_version": "2.0"}"#, "twice");
    refused(r#"{"schema_version": "1.0", "name": null}"#, "null");
    refused(r#"{"name": "b", "schema_version": "1.0", "name": "b"}"#, "twice");
    refused(
      r#"{"schema_version": "1.0", "name": "b", "schema_version": "1.0"}"#,
      "twice",
    );
    refused(
      r#"{"schema_version": "1.0", "name": "b", "$serde_json::private::Number": "1"}"#,
      "private number",
    );
    refused("null", "null");
    refused("[]", "sequence");
    refused("1", "integer");
  }
}
