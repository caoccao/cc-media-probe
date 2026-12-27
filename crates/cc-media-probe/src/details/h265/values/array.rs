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

//! The header of one array of an `HEVCDecoderConfigurationRecord` (the committed description of ISO/IEC 14496-15,
//! section 3), which the public record `H265ConfigurationArrayDetails` holds.

use crate::form_record::form_record;

form_record! {
  /// The header of one array of NAL units, its three bytes read together.
  #[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H265ConfigurationArrayValues {
    /// `array_completeness`.
    pub(crate) array_completeness: bool,
    /// The reserved bit, 0.
    pub(crate) reserved_zero_bit: bool,
    /// `NAL_unit_type`, six bits: the type of each NAL unit of the array.
    pub(crate) network_abstraction_layer_unit_type: u8,
    /// `numNalus`: the NAL units of the array.
    pub(crate) number_of_units: u16,
  }
  check = super::super::validation::check_array;
}
