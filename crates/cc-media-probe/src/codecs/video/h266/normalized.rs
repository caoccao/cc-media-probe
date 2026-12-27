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

//! ITU-T H.266, sections 7.4.3.4 and 7.4.6, and ITU-T H.274, section 7.3: the normalized fields that one sequence
//! parameter set gives (field guide section 5.1), each that a forbidden value would give withheld with its warning.

use super::conformance::indicated;
use super::constants::{
  ASPECT_RATIO, BIT_DEPTH, CONFORMANCE_WINDOW, LARGEST_DEPTH_MINUS_EIGHT, LARGEST_ELEMENTAL_DURATION_MINUS_ONE,
  MATRIX_COEFFICIENTS, PICTURE_SIZE, RESERVED_EXTENSIONS, RESERVED_TREE_SIZE, SMALLEST_PICTURE_STEP, TIMING, TREE_SIZE,
  VIDEO_IDENTIFIER,
};
use super::sequence::Sequence;
use crate::codecs::video::parameter_sets::agreement::SetFields;
use crate::codecs::video::parameter_sets::constants::{MONOCHROME, STATED_DEPTHS};
use crate::codecs::video::parameter_sets::normalized::{
  Samples, bit_depth, chroma_format, color, pixel_aspect_ratio, window, window_units,
};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::h266::H266VideoParameterSetFields;
use crate::details::parameter_sets::VideoSignalValues;
use crate::model::{Rational, ScanType, Size};

/// The findings of a video parameter set, whose fields give no normalized value: its identifier is not 0, which a
/// sequence parameter set names where it names no set (section 7.4.3.3).
pub(super) fn video_findings(set: &H266VideoParameterSetFields, warn: &mut dyn FnMut(CodecFinding)) {
  if set
    .video_parameter_set_identifier
    .is_some_and(|identifier| identifier.0 == 0)
  {
    warn(VIDEO_IDENTIFIER);
  }
}

/// The normalized fields of the sequence parameter set `set`, each finding given to `warn`.
pub(super) fn set_fields(set: &Sequence, warn: &mut dyn FnMut(CodecFinding)) -> SetFields {
  if set.log2_coding_tree_unit_size_minus_five == Some(RESERVED_TREE_SIZE) {
    warn(TREE_SIZE);
  }
  if set.extension_reserved_bits.is_some_and(|reserved| reserved != 0) {
    warn(RESERVED_EXTENSIONS);
  }
  let indicated = indicated(set, warn);
  let format = set.chroma_format_indication.map(u32::from);
  let (coded_size, visible_size) = sizes(set, warn);
  let depths = [set.bit_depth_minus_eight; STATED_DEPTHS];
  let depth = bit_depth(depths, format == Some(MONOCHROME), LARGEST_DEPTH_MINUS_EIGHT, || {
    warn(BIT_DEPTH);
  });
  let signal = signal(set);
  let video = VideoHeader {
    coded_size,
    visible_size,
    pixel_aspect_ratio: pixel_aspect_ratio(&signal, || warn(ASPECT_RATIO)),
    bit_depth: depth,
    chroma_format: format.and_then(chroma_format),
    scan_type: scan_type(set),
    color: color(&signal, &Samples { format, depths }, MATRIX_COEFFICIENTS, warn),
    frame_rate: frame_rate(set, warn),
    ..VideoHeader::default()
  };
  SetFields {
    profile: indicated.profile,
    level: indicated.level,
    high_tier: indicated.high_tier,
    separate_depths: false,
    video,
  }
}

/// The aspect ratio and the color of `set`'s VUI, as the VUI of H.264 and H.265 states them: H.274's states the range
/// of the samples with the code points, behind one flag.
fn signal(set: &Sequence) -> VideoSignalValues {
  VideoSignalValues {
    aspect_ratio_indication: set.aspect_ratio_indication,
    sample_aspect_ratio_width: set.sample_aspect_ratio_width,
    sample_aspect_ratio_height: set.sample_aspect_ratio_height,
    video_signal_type_present_flag: set.color_description_present_flag,
    video_full_range_flag: set.video_full_range_flag,
    color_description_present_flag: set.color_description_present_flag,
    color_primaries: set.color_primaries,
    transfer_characteristics: set.transfer_characteristics,
    matrix_coefficients: set.matrix_coefficients,
    ..VideoSignalValues::default()
  }
}

/// The scan type that `vui_progressive_source_flag` and `vui_interlaced_source_flag` state, absent where neither or
/// both are set, since the messages of the pictures then say it (ITU-T H.274, section 7.3).
fn scan_type(set: &Sequence) -> Option<ScanType> {
  match (set.progressive_source_flag?, set.interlaced_source_flag?) {
    (true, false) => Some(ScanType::Progressive),
    (false, true) => Some(ScanType::Interlaced),
    _ => None,
  }
}

/// The size of the coded picture and that of its conformance window, where every picture of a sequence is a frame of the
/// largest size: a set that lets the size change within a sequence gives neither, and neither does one whose pictures
/// are fields, nor one cut before the flag that says so (section 7.4.3.4), nor one whose size the specification
/// forbids, 0 or no multiple of 8, which warns.
fn sizes(set: &Sequence, warn: &mut dyn FnMut(CodecFinding)) -> (Option<Size>, Option<Size>) {
  let stated = [
    set.maximum_picture_width_in_luma_samples,
    set.maximum_picture_height_in_luma_samples,
  ];
  let allowed = |size: u32| size != 0 && size.is_multiple_of(SMALLEST_PICTURE_STEP);
  if !stated.into_iter().flatten().all(allowed) {
    warn(PICTURE_SIZE);
    return (None, None);
  }
  let [Some(width), Some(height)] = stated else {
    return (None, None);
  };
  let coded = (u64::from(width), u64::from(height));
  let visible = match (set.conformance_window_flag, set.chroma_format_indication) {
    (Some(false), _) => Size::new(coded.0, coded.1),
    (Some(true), Some(format)) => {
      let offsets = [
        set.conformance_window_left_offset,
        set.conformance_window_right_offset,
        set.conformance_window_top_offset,
        set.conformance_window_bottom_offset,
      ];
      window_units(format.into(), false).and_then(|units| window(coded, offsets, units, || warn(CONFORMANCE_WINDOW)))
    }
    _ => None,
  };
  let frames = set.field_sequence_flag == Some(false) && set.resolution_change_allowed_flag != Some(true);
  if frames {
    (Size::new(coded.0, coded.1), visible)
  } else {
    (None, None)
  }
}

/// The constant picture rate `time_scale` ÷ (`num_units_in_tick` × (`elemental_duration_in_tc_minus1` + 1)) of the
/// highest sublayer, where the timing fixes it within the coded video sequence, each picture is a frame and no buffer is
/// stated, beside which a picture timing message can repeat a picture (sections 7.4.6.1 and 7.4.6.2; field guide
/// section 5.1). A tick or a time scale of 0, or a duration beyond its range, warns and gives none.
fn frame_rate(set: &Sequence, warn: &mut dyn FnMut(CodecFinding)) -> Option<Rational> {
  let (tick, scale) = (set.number_of_units_in_tick, set.time_scale);
  let duration = set.elemental_duration_in_ticks_minus_one;
  let beyond = duration.is_some_and(|duration| duration > LARGEST_ELEMENTAL_DURATION_MINUS_ONE);
  if beyond || [tick, scale].contains(&Some(0)) {
    warn(TIMING);
    return None;
  }
  let without_buffers = set.network_abstraction_layer_parameters_present_flag == Some(false)
    && set.video_coding_layer_parameters_present_flag == Some(false);
  if !without_buffers || set.field_sequence_flag != Some(false) {
    return None;
  }
  let period = u64::from(tick?).saturating_mul(u64::from(duration?).saturating_add(1));
  Rational::new(i64::from(scale?), period)
}
