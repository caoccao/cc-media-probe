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

//! The fields of one font of a 3GPP timed text font table (3GPP TS 26.245, section 5.16), which the parser fills and
//! the public record `ThreeGppTimedTextFont` holds.

use crate::form_record::form_record;

form_record! {
  /// The fields of one `FontRecord`, read together.
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct ThreeGppTimedTextFontValues {
    /// `font-ID`, which the form writes as a decimal string (R24).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) identifier: Option<u16>,
    /// `font`, where its bytes decode, without a byte-order mark; none where it is empty.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) name: Option<String>,
    /// The bytes of `font`, where they do not decode (`json-output.md` section 5.3).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_bytes",
        deserialize_with = "crate::form::read_optional_bytes"
      )
    )]
    pub(crate) undecoded_name: Option<Vec<u8>>,
  }
  check = ThreeGppTimedTextFontValues::check_form;
}

impl ThreeGppTimedTextFontValues {
  /// Whether its name is kept once, in the record alone as inside its details.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let fits = super::form::font_fits(self);
    fits.then_some(()).ok_or(super::constants::FONT_MESSAGE)
  }
}
