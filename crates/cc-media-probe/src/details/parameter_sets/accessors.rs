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

//! The accessors of the H.264, H.265 and H.266 records, one for each field kept as stored, which every record declares through
//! one macro (R36).

/// Declares, inside an `impl` block, an accessor of each listed field of the record's member `$member`, returning the
/// field as stored.
macro_rules! stored_accessors {
  ($member:ident; $($(#[$note:meta])* $field:ident: $kind:ty,)*) => {
    $(
      $(#[$note])*
      #[must_use]
      pub fn $field(&self) -> Option<$kind> {
        self.$member.$field
      }
    )*
  };
}

/// Declares, inside an `impl` block, an accessor of each listed identifier of the record's member `$member`, which the
/// form writes as a decimal string, returning its value.
macro_rules! identifier_accessors {
  ($member:ident; $($(#[$note:meta])* $field:ident,)*) => {
    $(
      $(#[$note])*
      #[must_use]
      pub fn $field(&self) -> Option<u32> {
        self.$member.$field.map(|identifier| identifier.0)
      }
    )*
  };
}

/// Declares, inside an `impl` block, an accessor of each listed list of values of the record's member `$member`,
/// returning the values read, none where none was.
macro_rules! entries_accessors {
  ($member:ident; $($(#[$note:meta])* $field:ident: $kind:ty,)*) => {
    $(
      $(#[$note])*
      #[must_use]
      pub fn $field(&self) -> &[$kind] {
        self.$member.$field.as_slice()
      }
    )*
  };
}

pub(crate) use {entries_accessors, identifier_accessors, stored_accessors};
