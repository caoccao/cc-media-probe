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

//! The reading of the video signal of a VUI, from `aspect_ratio_info_present_flag` to
//! `chroma_sample_loc_type_bottom_field`, which H.264's and H.265's sequence parameter sets state in the same syntax
//! (ITU-T H.264, section E.1.1; ITU-T H.265, section E.2.1; R36).

use super::rbsp::Halt;
use super::reading::Reading;
use crate::details::parameter_sets::VideoSignal;
use crate::details::parameter_sets::constants::{
  BYTE_BITS, EXTENDED_SAMPLE_ASPECT_RATIO, SAMPLE_ASPECT_RATIO_BITS, VIDEO_FORMAT_BITS,
};

/// Reads the video signal.
pub(crate) fn signal<Fields: VideoSignal>(reading: &mut Reading<'_, '_, Fields>) -> Result<(), Halt> {
  // aspect_ratio_info_present_flag
  if reading.flag(Fields::aspect_ratio_information_present_flag)?
    && reading.bits(BYTE_BITS, Fields::aspect_ratio_indication)? == EXTENDED_SAMPLE_ASPECT_RATIO
  {
    reading.bits(SAMPLE_ASPECT_RATIO_BITS, Fields::sample_aspect_ratio_width)?; // sar_width
    reading.bits(SAMPLE_ASPECT_RATIO_BITS, Fields::sample_aspect_ratio_height)?; // sar_height
  }
  // overscan_info_present_flag
  if reading.flag(Fields::overscan_information_present_flag)? {
    reading.flag(Fields::overscan_appropriate_flag)?; // overscan_appropriate_flag
  }
  // video_signal_type_present_flag
  if reading.flag(Fields::video_signal_type_present_flag)? {
    reading.bits(VIDEO_FORMAT_BITS, Fields::video_format)?; // video_format
    reading.flag(Fields::video_full_range_flag)?; // video_full_range_flag
    // colour_description_present_flag
    if reading.flag(Fields::color_description_present_flag)? {
      reading.bits(BYTE_BITS, Fields::color_primaries)?; // colour_primaries
      reading.bits(BYTE_BITS, Fields::transfer_characteristics)?; // transfer_characteristics
      reading.bits(BYTE_BITS, Fields::matrix_coefficients)?; // matrix_coefficients
    }
  }
  // chroma_loc_info_present_flag
  if reading.flag(Fields::chroma_location_information_present_flag)? {
    reading.unsigned(Fields::chroma_sample_location_type_top_field)?; // chroma_sample_loc_type_top_field
    reading.unsigned(Fields::chroma_sample_location_type_bottom_field)?; // chroma_sample_loc_type_bottom_field
  }
  Ok(())
}
