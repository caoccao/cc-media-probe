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

//! The public record of a parameter set's fields, which it holds by value, writes and reads in the form of its fields,
//! alone as inside the details that list it (`api.md` section 3.3; R36).

/// Defines a public record that holds `$fields` as its member `fields`, with its form.
macro_rules! stored_record {
  ($(#[$attribute:meta])* $details:ident holds $fields:ty;) => {
    $(#[$attribute])*
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub struct $details {
      fields: $fields,
    }

    impl $details {
      /// The record of `fields`, which the parser read or the form gave.
      #[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
      pub(crate) fn new(fields: $fields) -> Self {
        Self { fields }
      }
    }

    $crate::details::parameter_sets::record_form!($details holds $fields);
  };
}

/// Gives the public record `$details`, whose `new` takes its fields and whose member `fields` holds them, the form of
/// those fields.
macro_rules! record_form {
  ($details:ident holds $fields:ty) => {
    /// The record writes the form of its fields.
    #[cfg(feature = "serde")]
    impl serde::Serialize for $details {
      fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
        self.fields.serialize(serializer)
      }
    }

    /// The record reads the form of its fields, whose own rules hold alone as inside the details.
    #[cfg(feature = "serde")]
    impl<'input> $crate::form::ReadAlone<'input> for $details {
      fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
        <$fields as $crate::form::ReadAlone<'input>>::read_members(deserializer).map(Self::new)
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

/// Gives each listed record, or list of records, of the details its own form as its value.
macro_rules! detail_values {
  ($($stored:ty,)*) => {
    $(
      #[cfg(feature = "serde")]
      impl $crate::details::DetailValue for $stored {
        type Form = $stored;

        fn to_form(&self) -> Self::Form {
          self.clone()
        }

        fn from_form(form: Self::Form) -> Option<Self> {
          Some(form)
        }
      }
    )*
  };
}

pub(crate) use {detail_values, record_form, stored_record};
