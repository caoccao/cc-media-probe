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

//! The values that each field of an AV1 sequence header OBU, of its operating points and of the configuration record
//! before it can have by itself (AV1 Bitstream & Decoding Process Specification, sections 5.3 and 5.5; AV1 ISO binding,
//! section 2.3), which is all that the reader of the form asks of it, in a record alone as in its details (JSON guide
//! section 8.9).

use super::constants::{
  ADDITIONAL_FRAME_IDENTIFIER_BITS, DELAY_LENGTH_BITS, DELTA_FRAME_IDENTIFIER_BITS, DISPLAY_DELAY_BITS,
  FRAME_SIZE_LENGTH_BITS, LEVEL_INDEX_BITS, OPERATING_POINT_COUNT_BITS, OPERATING_POINT_INDICATOR_BITS,
  ORDER_HINT_LENGTH_BITS, PRESENTATION_DELAY_BITS, PROFILE_BITS, RECORD_RESERVED_BITS, RECORD_VERSION_BITS,
  SAMPLE_POSITION_BITS, SPATIAL_IDENTIFIER_BITS, TEMPORAL_IDENTIFIER_BITS,
};
use super::{Av1CodecConfigurationValues, Av1OperatingPointValues, Av1Values};
use crate::details::widths::{fields_fit, fits_width};
use crate::utilities::av1::constants::OBU_EXTENSION_RESERVED_BITS;

/// Whether each field of the sequence header fits its syntax element.
pub(super) fn fits(values: &Av1Values) -> bool {
  [
    (values.temporal_identifier, TEMPORAL_IDENTIFIER_BITS),
    (values.spatial_identifier, SPATIAL_IDENTIFIER_BITS),
    (values.extension_header_reserved_bits, OBU_EXTENSION_RESERVED_BITS),
    (values.sequence_profile, PROFILE_BITS),
    (values.operating_points_count_minus_one, OPERATING_POINT_COUNT_BITS),
    (values.buffer_delay_length_minus_one, DELAY_LENGTH_BITS),
    (values.buffer_removal_time_length_minus_one, DELAY_LENGTH_BITS),
    (values.frame_presentation_time_length_minus_one, DELAY_LENGTH_BITS),
    (values.frame_width_bits_minus_one, FRAME_SIZE_LENGTH_BITS),
    (values.frame_height_bits_minus_one, FRAME_SIZE_LENGTH_BITS),
    (
      values.delta_frame_identifier_length_minus_two,
      DELTA_FRAME_IDENTIFIER_BITS,
    ),
    (
      values.additional_frame_identifier_length_minus_one,
      ADDITIONAL_FRAME_IDENTIFIER_BITS,
    ),
    (values.order_hint_bits_minus_one, ORDER_HINT_LENGTH_BITS),
    (values.chroma_sample_position, SAMPLE_POSITION_BITS),
  ]
  .into_iter()
  .all(|(value, width)| fits_width(value, width))
}

/// Whether each field of `point` fits its syntax element.
pub(super) fn operating_point_fits(point: &Av1OperatingPointValues) -> bool {
  fields_fit!(point, {
    operating_point_indicator: OPERATING_POINT_INDICATOR_BITS,
    sequence_level_index: LEVEL_INDEX_BITS,
    initial_display_delay_minus_one: DISPLAY_DELAY_BITS,
  })
}

/// Whether each field of the configuration record fits its syntax element.
pub(super) fn configuration_fits(values: &Av1CodecConfigurationValues) -> bool {
  [
    (values.version, RECORD_VERSION_BITS),
    (values.sequence_profile, PROFILE_BITS),
    (values.sequence_level_index, LEVEL_INDEX_BITS),
    (values.chroma_sample_position, SAMPLE_POSITION_BITS),
    (values.reserved, RECORD_RESERVED_BITS),
    (values.initial_presentation_delay_minus_one, PRESENTATION_DELAY_BITS),
    (values.presentation_delay_reserved, PRESENTATION_DELAY_BITS),
  ]
  .into_iter()
  .all(|(value, width)| fits_width(value, width))
}
