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

//! ITU-T H.264, sections 7.4.2.1.1, A.3, E.2.1 and Tables 6-1, E-1 and E-6: the normalized fields that one sequence
//! parameter set gives (field guide section 5.1), each that a forbidden value would give withheld with its warning,
//! which the primary set, the candidates' agreement and the warnings of every set read share.

use super::constants::{
  ASPECT_RATIO, BIT_DEPTH, CHROMA_FORMAT, CROPPING, FIELDS_PER_FRAME, LARGEST_DEPTH_MINUS_EIGHT, LEVEL,
  MACROBLOCK_SIDE, MATRIX_COEFFICIENTS, PROFILE, TICKS_PER_FRAME, TIMING,
};
use super::names::indicated;
use super::warnings::Warnings;
use crate::codecs::VideoHeader;
use crate::codecs::video::parameter_sets::agreement::Named;
use crate::codecs::video::parameter_sets::constants::{FOUR_TWO_ZERO, MONOCHROME, STATED_DEPTHS};
use crate::codecs::video::parameter_sets::normalized::{
  Samples, bit_depth, chroma_format, color, pixel_aspect_ratio, window, window_units,
};
use crate::details::h264::H264SequenceParameterSetFields;
use crate::details::h264::constants::CHROMA_PROFILES;
use crate::details::parameter_sets::VideoSignal;
use crate::model::{Rational, Size};

/// The normalized fields of the sequence parameter set `set`, its profile and its level last: each that a forbidden
/// value would give withheld, with its warning added to `warnings`.
pub(super) fn sequence_fields<Origin>(
  set: &H264SequenceParameterSetFields<Origin>,
  warnings: &mut Warnings,
) -> (VideoHeader, (Option<Named>, Option<Named>)) {
  let profile_code = set.profile_indication.unwrap_or_default();
  let stated = (set.profile_indication, set.constraint_set_flags, set.level_indication);
  let indicated = indicated(stated, (PROFILE, LEVEL), &mut |finding| warnings.add(finding));
  // A set of a profile that does not read chroma_format_idc takes 1, 4:2:0 (section 7.4.2.1.1).
  let reads_chroma = CHROMA_PROFILES.contains(&profile_code);
  let format = if reads_chroma {
    set.chroma_format_indication
  } else {
    Some(FOUR_TWO_ZERO)
  };
  let chroma_format = format.and_then(chroma_format);
  if format.is_some() && chroma_format.is_none() {
    warnings.add(CHROMA_FORMAT);
  }
  let (coded_size, visible_size) = sizes(set, format, warnings);
  let signal = set.values();
  let pixel_aspect_ratio = pixel_aspect_ratio(&signal, || warnings.add(ASPECT_RATIO));
  // A set of a profile that does not read the bit depths takes 8 bits of each (section 7.4.2.1.1).
  let depths = if reads_chroma {
    [set.bit_depth_luma_minus_eight, set.bit_depth_chroma_minus_eight]
  } else {
    [Some(0); STATED_DEPTHS]
  };
  let bit_depth = bit_depth(depths, format == Some(MONOCHROME), LARGEST_DEPTH_MINUS_EIGHT, || {
    warnings.add(BIT_DEPTH);
  });
  let samples = Samples { format, depths };
  let color = color(&signal, &samples, MATRIX_COEFFICIENTS, &mut |finding| {
    warnings.add(finding);
  });
  let frame_rate = frame_rate(set, warnings);
  let video = VideoHeader {
    coded_size,
    visible_size,
    pixel_aspect_ratio,
    bit_depth,
    chroma_format,
    color,
    frame_rate,
    ..VideoHeader::default()
  };
  (video, indicated)
}

/// The coded size of the decoded frame and the visible size of its cropping window (section 7.4.2.1.1).
fn sizes<Origin>(
  set: &H264SequenceParameterSetFields<Origin>,
  format: Option<u32>,
  warnings: &mut Warnings,
) -> (Option<Size>, Option<Size>) {
  let (Some(width), Some(height), Some(frames_only)) = (
    set.picture_width_in_macroblocks_minus_one,
    set.picture_height_in_map_units_minus_one,
    set.frame_macroblocks_only_flag,
  ) else {
    return (None, None);
  };
  let fields = if frames_only { 1 } else { FIELDS_PER_FRAME };
  let coded_width = u64::from(width).saturating_add(1).saturating_mul(MACROBLOCK_SIDE);
  let coded_height = u64::from(height)
    .saturating_add(1)
    .saturating_mul(MACROBLOCK_SIDE)
    .saturating_mul(fields);
  let coded = Size::new(coded_width, coded_height);
  let Some(cropping) = set.frame_cropping_flag else {
    return (coded, None);
  };
  if !cropping {
    return (coded, coded);
  }
  let offsets = [
    set.frame_crop_left_offset,
    set.frame_crop_right_offset,
    set.frame_crop_top_offset,
    set.frame_crop_bottom_offset,
  ];
  let (Some(format), [Some(_), ..]) = (format, offsets) else {
    return (coded, None);
  };
  // ChromaArrayType 0 crops in luma samples; otherwise in chroma samples (equations 7-19 to 7-22). A chroma_format_idc
  // beyond 3, which its own warning names, has no crop unit, so no visible size.
  let Some((unit_width, unit_height)) = window_units(format, set.separate_color_plane_flag == Some(true)) else {
    return (coded, None);
  };
  // The offsets read already empty the window where they leave no sample, though the set ends before the others.
  let units = (unit_width, unit_height.saturating_mul(fields));
  let visible = window((coded_width, coded_height), offsets, units, || warnings.add(CROPPING));
  (coded, visible)
}

/// The constant frame rate `time_scale` ÷ (2 × `num_units_in_tick`), where a fixed frame rate without picture
/// structures gives every frame two clock ticks (section E.2.1, Table E-6); a `num_units_in_tick` of 0 warns though
/// the set ends before `time_scale`.
fn frame_rate<Origin>(set: &H264SequenceParameterSetFields<Origin>, warnings: &mut Warnings) -> Option<Rational> {
  let (tick, scale) = (set.number_of_units_in_tick, set.time_scale);
  if tick == Some(0) || scale == Some(0) {
    warnings.add(TIMING);
    return None;
  }
  let (tick, scale) = (tick?, scale?);
  let fixed = set.fixed_frame_rate_flag == Some(true) && set.picture_structure_present_flag == Some(false);
  fixed.then(|| Rational::new(i64::from(scale), u64::from(tick).saturating_mul(TICKS_PER_FRAME)))?
}
