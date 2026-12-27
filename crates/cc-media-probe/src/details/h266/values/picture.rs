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

//! The fields of an H.266 picture parameter set that the reader keeps (ITU-T H.266, section 7.3.2.5), which the parser
//! fills by value and the public record `H266PictureParameterSetDetails` holds.

use crate::details::parameter_sets::Decimal;
use crate::form_record::form_record;

form_record! {
  /// The two identifiers of one picture parameter set, which lead from a picture to its sequence parameter set, and
  /// the size of its pictures; the fields after them are not read.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H266PictureParameterSetFields {
    /// `pps_pic_parameter_set_id`: the identifier of the set, 0 to 63.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_parameter_set_identifier: Option<Decimal<u32>>,
    /// `pps_seq_parameter_set_id`: the sequence parameter set that the set names.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) sequence_parameter_set_identifier: Option<Decimal<u32>>,
    /// `pps_pic_width_in_luma_samples`: the width of each decoded picture that names the set.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_width_in_luma_samples: Option<u32>,
    /// `pps_pic_height_in_luma_samples`: the height of each decoded picture that names the set.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) picture_height_in_luma_samples: Option<u32>,
  }
  check = super::super::validation::check_picture;
}
