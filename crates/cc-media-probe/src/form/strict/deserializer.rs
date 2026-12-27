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

//! `Strict` itself. It asks the wrapped deserializer for every value with `deserialize_any`, whatever the type
//! requested, and tells its visitor what the type asked for, as the seventeenth review of `api.md` asked. A format
//! answers a typed request in ways of its own: ciborium drops a tag around a value that a type asks for, and
//! `serde_json` gives a number of arbitrary precision as its private map only to `deserialize_any`. The neutral form
//! that holds the members before a root record's version reads them with `deserialize_any` too, so a value reaches
//! its type through the same calls whether it stood before the version or after it. An option is present, since the
//! form writes no null. A value that the type ignores is walked all the same, so that null, a repeated name and a
//! value that JSON does not carry are refused inside it as anywhere else.
//!
//! `Strict` also carries the scope of the read, as the fourteenth review asked: the version of the root record whose
//! body it reads, if any. A value of the form asks for it with a newtype request of a reserved name, which only
//! `Strict` answers, with an enum whose identifier is a private static and whose variant carries the version and
//! `Strict` itself (nineteenth review). Every format gives the plain newtype, and Serde's value deserializers give the
//! value itself. So the scope belongs to the deserializer that reads, and an independent read on the same thread,
//! such as one inside a reader's callback, starts with none (`crate::form::scope`).
//!
//! **Each type is read, and so compiled, by one `Strict` for each source, at whatever level it stands** (revision 249
//! of the plan). `Strict` never gives itself to a visitor that wraps what it is given in `Strict` again, since the
//! compiler builds each such way for every type, once more at each level of nesting, whether or not a read takes it,
//! which took it 12 GB for the serialization tests:
//!
//! - The request for the scope is the one newtype request that it answers. No type of the form is a newtype of Serde's
//!   derive, and giving one its value would give `Strict` to the visitor of the scope, which wraps the deserializer of
//!   a format, as well.
//! - A root record inside another asks with a unit-struct request of a reserved name for its map as the format holds
//!   it, which the record reads strictly itself, as it reads one that stands alone (`crate::form::root`).

use serde::de::{Deserializer, Error, IgnoredAny, Visitor};

use super::answer::ScopeAnswer;
use super::root::RootGate;
use super::visitor::{Note, Request, StrictVisitor};
use crate::document::SchemaVersion;
use crate::form::constants::{READ_ROOT_MESSAGE, READ_ROOT_NAME, READ_SCOPE_NAME, READ_SCOPE_NEWTYPE_MESSAGE};

/// The version of the root record whose body a strict read is reading, if any.
pub(crate) type Holder = Option<SchemaVersion>;

/// A deserializer read strictly: no null, no member named twice, no record as an array and no value that JSON does
/// not carry, at any depth.
pub(crate) struct Strict<'slot, Inner> {
  inner: Inner,
  note: Note<'slot>,
  holder: Holder,
}

impl<'slot, Inner> Strict<'slot, Inner> {
  /// The deserializer of a value, inside the body of a root record of that version, or of none.
  pub(crate) fn value(inner: Inner, holder: Holder) -> Strict<'slot, Inner> {
    Strict::noting(inner, Note::Nothing, holder)
  }

  /// The deserializer of a value whose visitor notes what `note` asks for: a member's name, or whether the value of a
  /// map's member named like `serde_json`'s private map is a number that is not finite.
  pub(super) fn noting(inner: Inner, note: Note<'slot>, holder: Holder) -> Strict<'slot, Inner> {
    Strict { inner, note, holder }
  }

  /// Asks the wrapped deserializer for the value as the format holds it, for a visitor of that request.
  fn read<'input, Read: Visitor<'input>>(self, request: Request, visitor: Read) -> Result<Read::Value, Inner::Error>
  where
    Inner: Deserializer<'input>,
  {
    self
      .inner
      .deserialize_any(StrictVisitor::new(visitor, request, self.note, self.holder))
  }
}

/// Hands a request without arguments of its own to the wrapped deserializer as `deserialize_any`.
macro_rules! read_as {
  ($request:ident: $($method:ident),* $(,)?) => {
    $(
      fn $method<Read: Visitor<'input>>(self, visitor: Read) -> Result<Read::Value, Inner::Error> {
        self.read(Request::$request, visitor)
      }
    )*
  };
}

/// Hands a request with arguments of its own, which only the type needs, to the wrapped deserializer as
/// `deserialize_any`.
macro_rules! read_ignoring {
  ($request:ident: $($method:ident($($type:ty),*)),* $(,)?) => {
    $(
      fn $method<Read: Visitor<'input>>(self, $(_: $type,)* visitor: Read) -> Result<Read::Value, Inner::Error> {
        self.read(Request::$request, visitor)
      }
    )*
  };
}

impl<'input, Inner: Deserializer<'input>> Deserializer<'input> for Strict<'_, Inner> {
  type Error = Inner::Error;

  read_as! { Any: deserialize_any }

  read_as! {
    Typed: deserialize_bool, deserialize_i8, deserialize_i16, deserialize_i32, deserialize_i64, deserialize_i128,
    deserialize_u8, deserialize_u16, deserialize_u32, deserialize_u64, deserialize_u128, deserialize_f32,
    deserialize_f64, deserialize_char, deserialize_str, deserialize_string, deserialize_bytes, deserialize_byte_buf,
    deserialize_unit, deserialize_seq, deserialize_map, deserialize_identifier,
  }

  /// A member that is present holds a value, since the form writes no null; a null fails where the value is read.
  fn deserialize_option<Read: Visitor<'input>>(self, visitor: Read) -> Result<Read::Value, Inner::Error> {
    visitor.visit_some(self)
  }

  fn deserialize_ignored_any<Read: Visitor<'input>>(self, visitor: Read) -> Result<Read::Value, Inner::Error> {
    self.read(Request::Any, IgnoredAny)?;
    visitor.visit_unit()
  }

  /// The request of the reserved name asks for the scope, which `Strict` gives as the enum that only it gives, with
  /// itself; the form has no other newtype.
  fn deserialize_newtype_struct<Read: Visitor<'input>>(
    self,
    name: &'static str,
    visitor: Read,
  ) -> Result<Read::Value, Inner::Error> {
    if name != READ_SCOPE_NAME {
      return Err(Inner::Error::custom(READ_SCOPE_NEWTYPE_MESSAGE));
    }
    let holder = self.holder;
    visitor.visit_enum(ScopeAnswer::new(holder, Strict::value(self.inner, holder)))
  }

  /// The request of the reserved name asks for a root record's map, which the visitor reads strictly itself; the form
  /// has no unit struct.
  fn deserialize_unit_struct<Read: Visitor<'input>>(
    self,
    name: &'static str,
    visitor: Read,
  ) -> Result<Read::Value, Inner::Error> {
    if name != READ_ROOT_NAME {
      return Err(Inner::Error::custom(READ_ROOT_MESSAGE));
    }
    let visitor = StrictVisitor::new(visitor, Request::Any, self.note, self.holder);
    self.inner.deserialize_any(RootGate::new(visitor))
  }

  read_ignoring! {
    Typed: deserialize_tuple(usize), deserialize_tuple_struct(&'static str, usize),
    deserialize_enum(&'static str, &'static [&'static str]),
  }

  read_ignoring! { Record: deserialize_struct(&'static str, &'static [&'static str]) }

  fn is_human_readable(&self) -> bool {
    self.inner.is_human_readable()
  }
}

#[cfg(test)]
mod tests {
  use serde::{Deserialize, Deserializer};

  use super::Strict;
  use crate::form::{ReadAlone, read_alone};

  /// A record of the requests that the model never makes, read through `Strict` from that text.
  fn read<'input, Value: Deserialize<'input>>(text: &'input str) -> Result<Value, serde_json::Error> {
    Value::deserialize(Strict::value(&mut serde_json::Deserializer::from_str(text), None))
  }

  #[derive(Deserialize, Debug, PartialEq)]
  struct Unit;

  #[derive(Deserialize, Debug, PartialEq)]
  struct Pair(u8, u8);

  #[derive(Deserialize, Debug, PartialEq)]
  enum Choice {
    First,
  }

  #[derive(Deserialize, Debug, PartialEq)]
  struct Newtype(u8);

  /// A type that holds itself, each read as every type of the form reads, alone or inside another.
  #[derive(Debug, PartialEq)]
  struct Link(Option<Box<Link>>);

  #[derive(Deserialize)]
  struct LinkForm {
    next: Option<Box<Link>>,
  }

  impl<'input> ReadAlone<'input> for Link {
    fn read_members<Input: Deserializer<'input>>(deserializer: Input) -> Result<Link, Input::Error> {
      LinkForm::deserialize(deserializer).map(|form| Link(form.next))
    }
  }

  impl<'input> Deserialize<'input> for Link {
    fn deserialize<Input: Deserializer<'input>>(deserializer: Input) -> Result<Link, Input::Error> {
      read_alone(deserializer)
    }
  }

  /// This compiles only while a value read inside another takes the strict deserializer as it is: were it wrapped in
  /// `Strict` once more at each level, though no read took that way, the types of a `Link` would never end.
  #[test]
  fn a_type_that_holds_itself_is_read_by_one_deserializer_at_every_level() {
    let link = |next| Link(Some(Box::new(next)));
    let text = r#"{"next": {"next": {"next": {}}}}"#;
    assert_eq!(
      serde_json::from_str::<Link>(text).ok(),
      Some(link(link(link(Link(None)))))
    );
    assert_eq!(
      serde_json::from_value::<Link>(serde_json::json!({ "next": {} })).ok(),
      Some(link(Link(None)))
    );
    // Strictly at every level.
    assert!(serde_json::from_str::<Link>(r#"{"next": {"next": null}}"#).is_err());
    assert!(serde_json::from_str::<Link>(r#"{"next": {"next": {}, "next": {}}}"#).is_err());
    assert!(serde_json::from_str::<Link>(r#"{"next": [{}]}"#).is_err());
  }

  #[test]
  fn reads_every_request_as_the_value_that_the_format_holds() {
    assert_eq!(read::<(u8, u8)>("[1, 2]").ok(), Some((1, 2)));
    assert_eq!(read::<Pair>("[1, 2]").ok(), Some(Pair(1, 2)));
    assert!(read::<Unit>("null").is_err(), "a unit struct, which the form never has");
    assert!(
      read::<Choice>("\"First\"").is_err(),
      "an enum's name reaches its visitor as a string"
    );
    let newtype = read::<Newtype>("1").map_err(|error| error.to_string());
    assert!(newtype.is_err_and(|error| error.contains("no newtype")));
    assert_eq!(read::<char>("\"x\"").ok(), Some('x'));
    assert_eq!(read::<f32>("1.5").ok(), Some(1.5));
    assert_eq!(read::<i8>("-1").ok(), Some(-1));
    assert!(read::<serde::de::IgnoredAny>("{\"a\": [1, {\"b\": null}]}").is_err());
    let mut input = serde_json::Deserializer::from_str("1");
    assert!(serde::Deserializer::is_human_readable(&Strict::value(&mut input, None)));
  }
}
