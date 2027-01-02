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

//! The values that each field of a TrueHD major sync or of the MLP specific box can have by itself (the Dolby TrueHD
//! high-level bitstream description, sections 3.3, 4.2 and 4.4), which is all that the reader of the form asks of it
//! (JSON guide section 8.5).

use super::TrueHdValues;
use super::constants::{
  CONTENT_DESCRIPTION_BITS, DYNAMIC_OBJECT_COUNT_BITS, EIGHT_CHANNEL_ASSIGNMENT_BITS,
  EXTENDED_SUBSTREAM_INFORMATION_BITS, INTERMEDIATE_SPATIAL_FORMAT_BITS, MODIFIER_BITS, PEAK_DATA_RATE_BITS,
  SAMPLE_RATE_CODE_BITS, SIX_CHANNEL_ASSIGNMENT_BITS, SIXTEEN_CHANNEL_ASSIGNMENT_BITS, SIXTEEN_CHANNEL_COUNT_BITS,
  SUBSTREAMS_BITS,
};
use crate::details::widths::fields_fit;

/// Whether each field fits its syntax element.
pub(super) fn fits(values: &TrueHdValues) -> bool {
  fields_fit!(values, {
    sample_rate_code: SAMPLE_RATE_CODE_BITS,
    six_channel_multichannel_type: 1,
    eight_channel_multichannel_type: 1,
    two_channel_presentation_modifier: MODIFIER_BITS,
    six_channel_presentation_modifier: MODIFIER_BITS,
    six_channel_presentation_assignment: SIX_CHANNEL_ASSIGNMENT_BITS,
    eight_channel_presentation_modifier: MODIFIER_BITS,
    eight_channel_presentation_assignment: EIGHT_CHANNEL_ASSIGNMENT_BITS,
    peak_data_rate: PEAK_DATA_RATE_BITS,
    substream_count: SUBSTREAMS_BITS,
    extended_substream_information: EXTENDED_SUBSTREAM_INFORMATION_BITS,
    sixteen_channel_count_minus_one: SIXTEEN_CHANNEL_COUNT_BITS,
    sixteen_channel_content_description: CONTENT_DESCRIPTION_BITS,
    sixteen_channel_assignment: SIXTEEN_CHANNEL_ASSIGNMENT_BITS,
    sixteen_channel_intermediate_spatial_format: INTERMEDIATE_SPATIAL_FORMAT_BITS,
    sixteen_channel_dynamic_object_count_minus_one: DYNAMIC_OBJECT_COUNT_BITS,
  })
}
