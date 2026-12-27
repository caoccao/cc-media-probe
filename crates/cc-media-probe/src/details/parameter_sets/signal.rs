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

//! The walk over the video signal of a VUI, which H.264's and H.265's sequence parameter sets state in the same syntax
//! (ITU-T H.264, section E.1.1; ITU-T H.265, section E.2.1; R36).

use super::VideoSignalValues;
use super::constants::{BYTE_BITS, EXTENDED_SAMPLE_ASPECT_RATIO, SAMPLE_ASPECT_RATIO_BITS, VIDEO_FORMAT_BITS};
use super::layout::Walk;

/// The fields of the video signal `fields`, which the branch reads where `vui`.
pub(crate) fn signal_items(walk: &mut Walk<'_>, fields: &VideoSignalValues, vui: bool) {
  let aspect = walk.flag(vui, fields.aspect_ratio_information_present_flag);
  let indication = walk.number(aspect, BYTE_BITS, fields.aspect_ratio_indication);
  let extended = indication == Some(u64::from(EXTENDED_SAMPLE_ASPECT_RATIO));
  walk.number(extended, SAMPLE_ASPECT_RATIO_BITS, fields.sample_aspect_ratio_width);
  walk.number(extended, SAMPLE_ASPECT_RATIO_BITS, fields.sample_aspect_ratio_height);
  let overscan = walk.flag(vui, fields.overscan_information_present_flag);
  walk.flag(overscan, fields.overscan_appropriate_flag);
  let signal = walk.flag(vui, fields.video_signal_type_present_flag);
  walk.number(signal, VIDEO_FORMAT_BITS, fields.video_format);
  walk.flag(signal, fields.video_full_range_flag);
  let described = walk.flag(signal, fields.color_description_present_flag);
  for code_point in [
    fields.color_primaries,
    fields.transfer_characteristics,
    fields.matrix_coefficients,
  ] {
    walk.number(described, BYTE_BITS, code_point);
  }
  let location = walk.flag(vui, fields.chroma_location_information_present_flag);
  walk.code(location, fields.chroma_sample_location_type_top_field);
  walk.code(location, fields.chroma_sample_location_type_bottom_field);
}
