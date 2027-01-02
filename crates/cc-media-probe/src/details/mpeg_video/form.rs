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

//! The values that each field of an MPEG video sequence header and its extensions can have by itself (ITU-T H.262,
//! sections 6.2.2.1 to 6.2.2.5), which is all that the reader of the form asks of it (JSON guide section 8.10).

use super::MpegVideoValues;
use super::constants::{
  BIT_RATE_EXTENSION_BITS, BIT_RATE_VALUE_BITS, BUFFER_SIZE_VALUE_BITS, CODE_BITS, DISPLAY_SIZE_BITS,
  FRAME_RATE_DENOMINATOR_BITS, LAYER_BITS, PAIR_BITS, SIZE_VALUE_BITS, VIDEO_FORMAT_BITS,
};
use crate::details::widths::fields_fit;

/// Whether each field fits its syntax element.
pub(super) fn fits(values: &MpegVideoValues) -> bool {
  fields_fit!(values, {
    horizontal_size_value: SIZE_VALUE_BITS,
    vertical_size_value: SIZE_VALUE_BITS,
    aspect_ratio_information: CODE_BITS,
    frame_rate_code: CODE_BITS,
    bit_rate_value: BIT_RATE_VALUE_BITS,
    video_buffering_verifier_buffer_size_value: BUFFER_SIZE_VALUE_BITS,
    chroma_format: PAIR_BITS,
    horizontal_size_extension: PAIR_BITS,
    vertical_size_extension: PAIR_BITS,
    bit_rate_extension: BIT_RATE_EXTENSION_BITS,
    frame_rate_extension_numerator: PAIR_BITS,
    frame_rate_extension_denominator: FRAME_RATE_DENOMINATOR_BITS,
    video_format: VIDEO_FORMAT_BITS,
    display_horizontal_size: DISPLAY_SIZE_BITS,
    display_vertical_size: DISPLAY_SIZE_BITS,
    scalable_mode: PAIR_BITS,
    layer_identifier: LAYER_BITS,
  })
}
