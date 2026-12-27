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

//! The records of a parameter set's fields, generic over where the set was read: one definition gives the record of
//! the form and the move of its fields to another origin, so that a parser keeps sets without an origin and the details
//! give each its own, through one list of fields (R36).

/// Defines a record of the form whose first field is `origin: Origin`, and `with_origin`, which gives the same fields
/// with another origin.
macro_rules! origin_record {
  (
    $(#[$attribute:meta])*
    $visibility:vis struct $name:ident<Origin> {
      $(#[$origin_attribute:meta])* $origin_visibility:vis origin: Origin,
      $($(#[$field_attribute:meta])* $field_visibility:vis $field:ident: $field_type:ty),* $(,)?
    }
    check = $check:path;
  ) => {
    $crate::form_record::form_record! {
      $(#[$attribute])*
      $visibility struct $name<Origin> {
        $(#[$origin_attribute])* $origin_visibility origin: Origin,
        $($(#[$field_attribute])* $field_visibility $field: $field_type,)*
      }
      check = $check;
    }

    impl<Origin> $name<Origin> {
      /// The same fields, read at `origin`.
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      pub(crate) fn with_origin<Other>(self, origin: Other) -> $name<Other> {
        $name {
          origin,
          $($field: self.$field,)*
        }
      }
    }
  };
}

pub(crate) use origin_record;
