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

//! The common shape of codec details (API sections 11.1 to 11.3). The parser keeps the fixed fields by
//! value. Only the builder copies variable fields out of the bounded input. The field list defines accessors
//! and both directions of the wire format, so a field cannot be written without a corresponding reader. A list is
//! read through a slice, empty where no item was found, and written always, as `[]` when empty, and required on input
//! (`api.md` section 5.1, `json-output.md` section 5.2), as the review of plan Phase 4, task 5, part 5a, revision 183,
//! asked of the E-AC-3 substreams. An index names an item of a list by its position, as H.264's primary sequence
//! parameter set does (plan Phase 4, task 8, part 8b): the form writes it as a number of 32 bits, so that a list as
//! long as a newer reader keeps can name its item, the rules of the details holding it within its list, and the
//! details give the item through an accessor of their own (the review of revision 223). The constructor takes the
//! records and the lists as one tuple each, so that a header of many records and lists, as H.265's, stays within
//! Clippy's arguments.

/// Declare one header's fields, their public detail type and its strict form (JSON guide section 8).
macro_rules! header_details {
  (
    $(#[$attribute:meta])* $details:ident, $values:ident {
      $($(#[$description:meta])* $field:ident: $kind:ty $(=> $wire:ident)?,)*
    }
    $(owned { $($(#[$note:meta])* $extra:ident: $stored:ty => $view:ty,)* })?
    $(lists { $($(#[$list_note:meta])* $list:ident: $item:ty,)* })?
    $(indexes { $($(#[$index_note:meta])* $index:ident,)* })?
  ) => {
    use $crate::details::{DetailLists, ExactValue, SharedDetails};

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    pub(crate) struct $values {
      $(pub(crate) $field: Option<$kind>,)*
    }

    $(#[$attribute])*
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub struct $details {
      kept: Box<Kept>,
    }

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    struct Kept {
      values: $values,
      $($($extra: Option<$stored>,)*)?
      $($($list: Option<Vec<$item>>,)*)?
      $($($(#[$index_note])* $index: Option<u32>,)*)?
      lists: DetailLists,
    }

    impl $details {
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      pub(crate) fn new(
        values: $values, $(($($extra,)*): ($(Option<$stored>,)*),)? $(($($list,)*): ($(Vec<$item>,)*),)?
        $($($index: Option<u32>,)*)? exact: Vec<ExactValue>,
      ) -> Self {
        let lists = DetailLists::with_exact_values(exact);
        Self { kept: Box::new(Kept { values, $($($extra,)*)? $($($list: Some($list),)*)? $($($index,)*)? lists }) }
      }

      $(
        $(#[$description])*
        #[must_use]
        pub fn $field(&self) -> Option<$kind> {
          self.kept.values.$field
        }
      )*
      $($(
        $(#[$note])*
        #[must_use]
        pub fn $extra(&self) -> Option<&$view> {
          self.kept.$extra.as_ref().map(std::borrow::Borrow::borrow)
        }
      )*)?

      $($(
        $(#[$list_note])*
        #[must_use]
        pub fn $list(&self) -> &[$item] {
          self.kept.$list.as_deref().unwrap_or_default()
        }
      )*)?

      #[cfg(any(fuzzing, cc_media_probe_repository))]
      pub(crate) fn fits_status(&self, status: &$crate::completeness::HeaderStatus) -> bool {
        self.retained_shape().fits(status)
      }

      #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
      pub(in crate::details) fn retained_shape(&self) -> $crate::details::Shape {
        self.shape()
      }
    }

    impl SharedDetails for $details {
      fn conflicts(&self) -> &[$crate::details::Conflict] {
        self.kept.lists.conflicts()
      }
      fn observed_lower_bounds(&self) -> &[$crate::details::ObservedBound] {
        self.kept.lists.observed_lower_bounds()
      }
      fn exact_values(&self) -> &[ExactValue] {
        self.kept.lists.exact_values()
      }
    }

    #[cfg(feature = "serde")]
    impl $crate::details::DetailsKind for $details {
      const MEMBERS: &'static [&'static str] = &[
        $(stringify!($field),)* $($(stringify!($extra),)*)? $($(stringify!($list),)*)? $($(stringify!($index),)*)?
      ];

      fn unread() -> Self {
        let values = $values::default();
        let lists = DetailLists::unread();
        Self { kept: Box::new(Kept { values, $($($extra: None,)*)? $($($list: None,)*)? $($($index: None,)*)? lists }) }
      }

      fn read_member<'input, Members: serde::de::MapAccess<'input>>(
        &mut self, member: $crate::form::Member<'_, '_, Members>,
      ) -> Result<(), Members::Error> {
        use $crate::details::read_value_once;
        let Some(member) = self.kept.lists.read_member(member)? else {
          return Ok(());
        };
        match member.name {
          $(stringify!($field) => {
            // An optional wire type distinguishes an identifier from a quantity of the same width.
            let mut slot = self.kept.values.$field $(.map($wire))?;
            read_value_once(&mut slot, stringify!($field), member)?;
            self.kept.values.$field = slot $(.map(|$wire(value)| value))?;
            Ok(())
          },)*
          $($(stringify!($extra) => read_value_once(&mut self.kept.$extra, stringify!($extra), member),)*)?
          $($(stringify!($list) => read_value_once(&mut self.kept.$list, stringify!($list), member),)*)?
          $($(stringify!($index) => read_value_once(&mut self.kept.$index, stringify!($index), member),)*)?
          _ => member.refuse(),
        }
      }

      fn whole(self) -> Result<Self, &'static str> {
        if !(self.kept.lists.is_whole() $($(&& self.kept.$list.is_some())*)?) {
          return Err($crate::form::KIND_MESSAGE);
        }
        (self.shape() != $crate::details::Shape::Invalid)
          .then_some(self).ok_or($crate::details::constants::DETAILS_FIELDS_MESSAGE)
      }

      fn write_members<Map: serde::ser::SerializeMap>(&self, map: &mut Map) -> Result<(), Map::Error> {
        use $crate::details::write_value;
        self.kept.lists.write(map)?;
        $(write_value(map, stringify!($field), self.kept.values.$field $(.map($wire))?.as_ref())?;)*
        $($(write_value(map, stringify!($extra), self.kept.$extra.as_ref())?;)*)?
        $($(write_value(map, stringify!($list), Some(self.kept.$list.as_ref().unwrap_or(&Vec::new())))?;)*)?
        $($(write_value(map, stringify!($index), self.kept.$index.as_ref())?;)*)?
        Ok(())
      }
    }
  };
}

pub(crate) use header_details;
