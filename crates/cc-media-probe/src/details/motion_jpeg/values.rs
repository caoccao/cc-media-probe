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

//! The fields of one component specification of a JPEG frame header (ITU-T T.81, section B.2.2), which the parser
//! fills and the public record `MotionJpegComponent` holds. The records of the report model are neither copied nor
//! made by default (`api.md` section 3.3), so these values are private to the crate.

use crate::form_record::form_record;

form_record! {
  /// The fields of one component specification, read together.
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct MotionJpegComponentValues {
    /// `Ci`, the component identifier, which the form writes as a decimal string (R24).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) identifier: Option<u8>,
    /// `Hi`, the horizontal sampling factor.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) horizontal_sampling_factor: Option<u8>,
    /// `Vi`, the vertical sampling factor.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) vertical_sampling_factor: Option<u8>,
    /// `Tqi`, the quantization table destination selector.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) quantization_table_selector: Option<u8>,
  }
  check = MotionJpegComponentValues::check_form;
}

impl MotionJpegComponentValues {
  /// Whether the record follows the rules of its own members, alone as inside its details: its four fields read
  /// together, each sampling factor within its 4 bits.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    super::validation::component(self).alone(super::constants::COMPONENT_MESSAGE)
  }
}
