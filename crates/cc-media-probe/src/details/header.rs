/*
* Copyright (c) 2026. caoccao.com Sam Cao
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
//! and both directions of the wire format, so a field cannot be written without a corresponding reader.

/// Declare one header's fields, their public detail type and its strict form (JSON guide section 8).
macro_rules! header_details {
  (
    $(#[$attribute:meta])* $details:ident, $values:ident {
      $($(#[$description:meta])* $field:ident: $kind:ty $(=> $wire:ident)?,)*
    }
    $(owned { $($(#[$note:meta])* $extra:ident: $stored:ty => $view:ty,)* })?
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
      lists: DetailLists,
    }

    impl $details {
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      pub(crate) fn new(values: $values, $($($extra: Option<$stored>,)*)? exact: Vec<ExactValue>) -> Self {
        let lists = DetailLists::with_exact_values(exact);
        Self { kept: Box::new(Kept { values, $($($extra,)*)? lists }) }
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

      #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
      pub(crate) fn fits_status(&self, status: &$crate::completeness::HeaderStatus) -> bool {
        self.shape().fits(status)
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
      const MEMBERS: &'static [&'static str] = &[$(stringify!($field),)* $($(stringify!($extra),)*)?];

      fn unread() -> Self {
        let values = $values::default();
        let lists = DetailLists::unread();
        Self { kept: Box::new(Kept { values, $($($extra: None,)*)? lists }) }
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
          _ => member.refuse(),
        }
      }

      fn whole(self) -> Result<Self, &'static str> {
        (self.kept.lists.is_whole() && self.shape() != $crate::details::Shape::Invalid)
          .then_some(self).ok_or($crate::form::KIND_MESSAGE)
      }

      fn write_members<Map: serde::ser::SerializeMap>(&self, map: &mut Map) -> Result<(), Map::Error> {
        use $crate::details::write_value;
        self.kept.lists.write(map)?;
        $(write_value(map, stringify!($field), self.kept.values.$field $(.map($wire))?.as_ref())?;)*
        $($(write_value(map, stringify!($extra), self.kept.$extra.as_ref())?;)*)?
        Ok(())
      }
    }
  };
}

pub(crate) use header_details;
