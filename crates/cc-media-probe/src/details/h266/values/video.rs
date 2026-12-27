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

//! The fields of an H.266 video parameter set that the reader keeps (ITU-T H.266, section 7.3.2.3), which the parser
//! fills by value and the public record `H266VideoParameterSetDetails` holds.

use crate::details::parameter_sets::Decimal;
use crate::form_record::form_record;

form_record! {
  /// The identifier of one video parameter set and its numbers of layers and sublayers; the fields after them are not
  /// read (the maintainer's choice at plan Phase 4, task 9, part 9c).
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H266VideoParameterSetFields {
    /// `vps_video_parameter_set_id`: the identifier of the set, 1 to 15.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) video_parameter_set_identifier: Option<Decimal<u32>>,
    /// `vps_max_layers_minus1`: the layers that the set specifies, less 1, 0 to 63.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_layers_minus_one: Option<u8>,
    /// `vps_max_sublayers_minus1`: the most temporal sublayers of a layer, less 1, 0 to 6.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) maximum_sublayers_minus_one: Option<u8>,
  }
  check = super::super::validation::check_video;
}
