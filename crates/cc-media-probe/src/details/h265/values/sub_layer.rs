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

//! The fields of one temporal sub-layer of an H.265 `hrd_parameters()` (ITU-T H.265, sections E.2.2 and E.3.2), which
//! the public record `H265SubLayerDetails` holds.

use crate::form_record::form_record;

form_record! {
  /// The fields of one sub-layer, in their order: a field that its branch of the syntax does not read is absent, and a
  /// cut leaves the fields after it absent. The values of its coded picture buffers are read past (the maintainer's
  /// choice at plan Phase 4, task 9).
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H265SubLayerValues {
    /// `fixed_pic_rate_general_flag[ i ]`: whether the pictures of the sub-layer are output at a fixed rate throughout.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) fixed_picture_rate_general_flag: Option<bool>,
    /// `fixed_pic_rate_within_cvs_flag[ i ]`: whether they are within the coded video sequence; read where the general
    /// flag is 0, and 1 otherwise.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) fixed_picture_rate_within_sequence_flag: Option<bool>,
    /// `elemental_duration_in_tc_minus1[ i ]`: the clock ticks between two pictures, less 1, 0 to 2047; read where the
    /// rate is fixed within the sequence.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) elemental_duration_in_ticks_minus_one: Option<u32>,
    /// `low_delay_hrd_flag[ i ]`: whether a picture may be larger than its buffer allows at its time; read where the
    /// rate is not fixed.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) low_delay_flag: Option<bool>,
    /// `cpb_cnt_minus1[ i ]`: the coded picture buffers of the sub-layer, less 1, 0 to 31, whose values are read past;
    /// read where the low delay flag is 0.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) coded_picture_buffer_count_minus_one: Option<u32>,
  }
  check = super::super::validation::check_sub_layer;
}
