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

//! The shape of the two open enums of the typed details (`api.md` section 11.1): one variant per format or codec,
//! the catch-all `Unrecognized`, the kind's stable name through `as_str()` (`api.md` section 1, rule 7), and the
//! three lists that every detail gives the same way (`api.md` section 11.3).
//!
//! One macro writes both enums, so their methods share one body (R36). With the `serde` feature, a kind that this
//! version knows is the map of its `kind` and its members, each read once as it comes (`DetailsKind`), and any other
//! kind keeps its members as written.

use super::{Conflict, ExactValue, ObservedBound};

/// The three lists that every typed detail keeps beside its own fields, which the enums give without matching on
/// a variant (`api.md` section 11.3).
pub(crate) trait SharedDetails {
  /// The raw values of each conflict between sources.
  fn conflicts(&self) -> &[Conflict];

  /// The observed lower bounds of totals that were not established for the whole.
  fn observed_lower_bounds(&self) -> &[ObservedBound];

  /// The values beyond the exact range.
  fn exact_values(&self) -> &[ExactValue];
}

/// Defines an open enum of typed details: its variants, each holding the detail type of a format or codec that
/// implements `SharedDetails` and, with the `serde` feature, `DetailsKind`, and naming the constant that holds its
/// kind's serialized name, its catch-all, the kind's name through `as_str()`, and the three lists.
///
/// A variant that only some builds have, such as the toy format's of repository builds and fuzzing (plan section
/// 7.2), takes `if` and its configuration predicate after its name, `Toy if any(fuzzing, cc_media_probe_repository)
/// (ToyDetails) => …`, as `string_enumeration!` does: the variant and its arms are compiled under that predicate
/// alone. Every method reads its arguments in a build without such a variant too.
macro_rules! details_enumeration {
  (
    $(#[$attribute:meta])*
    $name:ident {
      $($(#[$variant_attribute:meta])* $variant:ident $(if $condition:meta)? ($details:ty) => $kind:expr $(; $shared:ident)?,)*
    }
    $(check = $check:ident;)?
  ) => {
    $(#[$attribute])*
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub enum $name {
      $($(#[$variant_attribute])* $(#[cfg($condition)])? $variant($details),)*
      /// The details of a kind that a newer version wrote, which keep the kind's name.
      Unrecognized($crate::details::UnrecognizedDetails<$name>),
    }

    impl $name {
      /// The kind's serialized name, which is stable, as the lowercase format or codec name (`api.md` section 2),
      /// or the name that the catch-all keeps.
      #[must_use]
      pub fn as_str(&self) -> &str {
        match self {
          $($(#[cfg($condition)])? $name::$variant(_) => $kind,)*
          $name::Unrecognized(details) => details.kind(),
        }
      }

      /// The raw values of each conflict between sources (`api.md` section 11.3). Like the two lists below, it is
      /// empty for the catch-all, which keeps the members of a kind of a newer version unread, its lists among
      /// them: an empty list from it says nothing about what its writer recorded.
      #[must_use]
      pub fn conflicts(&self) -> &[$crate::details::Conflict] {
        $crate::details::SharedDetails::conflicts(self.shared())
      }

      /// The observed lower bounds of totals that were not established for the whole; empty for the catch-all.
      #[must_use]
      pub fn observed_lower_bounds(&self) -> &[$crate::details::ObservedBound] {
        $crate::details::SharedDetails::observed_lower_bounds(self.shared())
      }

      /// The values beyond the exact range, as decimal strings; empty for the catch-all.
      #[must_use]
      pub fn exact_values(&self) -> &[$crate::details::ExactValue] {
        $crate::details::SharedDetails::exact_values(self.shared())
      }

      /// The variant's details, through the lists that every detail keeps.
      pub(crate) fn shared(&self) -> &dyn $crate::details::SharedDetails {
        match self {
          $($(#[cfg($condition)])? $name::$variant(details) => details,)*
          $name::Unrecognized(details) => details,
        }
      }

      /// The details of `kind` with no member read yet: a known kind's, or a catch-all that keeps none.
      #[cfg(feature = "serde")]
      fn unread(kind: &str) -> $name {
        $($(#[cfg($condition)])? if kind == $kind {
          return $name::$variant(<$details as $crate::details::DetailsKind>::unread());
        })*
        let members = $crate::form::KeptMembers::default();
        $name::Unrecognized($crate::details::UnrecognizedDetails::from_kept(kind.to_owned(), members))
      }

      /// The details of a known kind once its members are read, or the message of the rule that they break, such
      /// as a required member that is missing; a catch-all is never gathered.
      #[cfg(feature = "serde")]
      fn whole(self) -> Result<$name, &'static str> {
        $(self.$check()?;)?
        match self {
          $($(#[cfg($condition)])? $name::$variant(details) => {
            $crate::details::DetailsKind::check_kind(&details, $kind)?;
            $crate::details::DetailsKind::whole(details).map($name::$variant)
          })*
          $name::Unrecognized(_) => Err($crate::form::KIND_MESSAGE),
        }
      }
    }

    // The form of each kind (`json-output.md` section 8): a known kind's `kind` and its members, and the catch-all's
    // kept members. The match names every variant, so a phase that adds one writes its kind's form too.
    #[cfg(feature = "serde")]
    impl serde::Serialize for $name {
      fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
        match self {
          $($(#[cfg($condition)])? $name::$variant(details) => $crate::details::write_details(serializer, $kind, details),)*
          $name::Unrecognized(details) => details.write_kept(serializer),
        }
      }
    }

    #[cfg(feature = "serde")]
    impl $crate::form::KindRead for $name {
      const KINDS: &'static [&'static str] = &[$($(#[cfg($condition)])? $kind),*];

      const ONE_MEMBER: bool = false;

      fn reads(kind: &str, name: &str) -> bool {
        let known: &[(&str, &[&str])] =
          &[$($(#[cfg($condition)])? ($kind, <$details as $crate::details::DetailsKind>::MEMBERS)),*];
        let lists = $crate::details::DetailLists::MEMBERS;
        known.iter().any(|(known, members)| *known == kind && (lists.contains(&name) || members.contains(&name)))
      }

      fn gather<'input, Members: serde::de::MapAccess<'input>>(
        kind: &'static str,
        gathered: &mut Option<$name>,
        name: &str,
        value: $crate::form::MemberValue<'_, Members>,
      ) -> Result<(), Members::Error> {
        let member = $crate::form::Member { name, value };
        match gathered.get_or_insert_with(|| $name::unread(kind)) {
          $($(#[cfg($condition)])? $name::$variant(details) => {
            $crate::details::DetailsKind::read_member(details, member)
          })*
          $name::Unrecognized(_) => member.refuse(),
        }
      }

      fn finish(kind: &'static str, gathered: Option<$name>) -> Result<$name, &'static str> {
        gathered
          .filter(|details| details.as_str() == kind)
          .ok_or($crate::form::KIND_MESSAGE)
          .and_then($name::whole)
      }

      fn unrecognized(kind: String, members: $crate::form::KeptMembers) -> $name {
        $name::Unrecognized($crate::details::UnrecognizedDetails::from_kept(kind, members))
      }
    }

    #[cfg(feature = "serde")]
    impl<'input> $crate::form::ReadAlone<'input> for $name {
      fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<$name, Input::Error> {
        $crate::form::read_by_kind(deserializer)
      }
    }

    #[cfg(feature = "serde")]
    impl<'input> serde::Deserialize<'input> for $name {
      fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<$name, Input::Error> {
        $crate::form::read_alone(deserializer)
      }
    }

    // Each kind's type has the form that its variant writes, its `kind` first (`api.md` section 3.3, C-SERDE): read
    // alone, it is read as the enum is, and a detail of another kind is refused.
    $(
      $(#[cfg($condition)])?
      $crate::details::enumeration::details_enumeration!(@alone $name, $variant, $details, $kind $(; $shared)?);
    )*
  };
  // Two variants can share one type with a single implementation that selects the kind from its document type.
  (@alone $name:ident, $variant:ident, $details:ty, $kind:expr; shared) => {};
  (@alone $name:ident, $variant:ident, $details:ty, $kind:expr) => {
      #[cfg(feature = "serde")]
      impl serde::Serialize for $details {
        fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
          $crate::details::write_details(serializer, $kind, self)
        }
      }

      #[cfg(feature = "serde")]
      impl<'input> $crate::form::ReadAlone<'input> for $details {
        fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
          match <$name as $crate::form::ReadAlone<'input>>::read_members(deserializer)? {
            $name::$variant(details) => Ok(details),
            #[allow(unreachable_patterns)]
            _ => Err(<Input::Error as serde::de::Error>::custom($crate::form::KIND_MESSAGE)),
          }
        }
      }

      #[cfg(feature = "serde")]
      impl<'input> serde::Deserialize<'input> for $details {
        fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
          $crate::form::read_alone(deserializer)
        }
      }
  };
}

pub(crate) use details_enumeration;
