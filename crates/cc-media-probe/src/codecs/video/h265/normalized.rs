/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! ITU-T H.265, sections 7.4.3.1, 7.4.3.2.1, 7.4.4, E.3.1 and E.3.2: the normalized fields that one sequence parameter
//! set gives (field guide section 5.1), each that a forbidden value would give withheld with its warning, and the
//! warnings of the other sets; and the fields of the two SEI messages (sections D.3.28 and D.3.35), each value that the
//! specification leaves unknown absent, and the one that it forbids beside another withheld with its warning.

use std::ops::RangeInclusive;

use super::conformance::{set_indicated, states_bits};
use super::constants::{
  ASPECT_RATIO, BIT_DEPTH, CHROMA_FORMAT, CHROMATICITY_DENOMINATOR, CONFORMANCE_WINDOW, EXTERNAL_BASE_LAYER,
  FRAME_FIELD_INFORMATION, FRAMES_ONLY, IDENTIFIER, INTERLACED_SOURCE, LARGEST_DEPTH_MINUS_EIGHT,
  LARGEST_ELEMENTAL_DURATION_MINUS_ONE, LUMINANCE_DENOMINATOR, MASTERING_DISPLAY_LUMINANCE, MATRIX_COEFFICIENTS,
  MAXIMUM_LUMINANCES, MINIMUM_LUMINANCES, PICTURE_IDENTIFIERS, PICTURE_SIZE, PROGRESSIVE_SOURCE,
  RESERVED_BESIDE_ONE_LAYER, RESERVED_COMPATIBILITY_FLAGS, RESERVED_EXTENSIONS, RESERVED_LAYER_COUNT, RESERVED_LAYERS,
  RESERVED_ONES, SEQUENCE_IDENTIFIERS, SMALLEST_BLOCK_BITS, TEMPORAL_NESTING, TIMING, VIDEO_RESERVED, X_COORDINATES,
  Y_COORDINATES,
};
use crate::codecs::video::parameter_sets::agreement::{SetFields, add};
use crate::codecs::video::parameter_sets::constants::MONOCHROME;
use crate::codecs::video::parameter_sets::normalized::{
  Samples, bit_depth, chroma_format, color, pixel_aspect_ratio, window, window_units,
};
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::h265::{
  H265ContentLightLevelValues, H265MasteringDisplayValues, H265PictureParameterSetFields,
  H265SequenceParameterSetFields, H265VideoParameterSetFields,
};
use crate::details::parameter_sets::{ProfileTierLevel, VideoSignal};
use crate::model::{Chromaticity, ContentLightLevel, MasteringDisplay, Rational, ScanType, Size};

/// Whether `nesting`, the temporal nesting flag of a set of `sub_layers` + 1 temporal sub-layers, is one that the
/// specification forbids: 0 beside a sole sub-layer (sections 7.4.3.1 and 7.4.3.2.1).
fn forbidden_nesting(sub_layers: Option<u8>, nesting: Option<bool>) -> bool {
  (sub_layers, nesting) == (Some(0), Some(false))
}

/// Whether `set`, a video parameter set whose base layer the bitstream does not hold, contradicts that: each bit of its
/// `profile_tier_level( )` and its `vps_sub_layer_ordering_info_present_flag` are 0, which decoders ignore, and it states
/// a layer beside the base layer (sections 7.4.3.1 and F.7.4.4; the review of revision 252 of plan Phase 4, task 9).
fn contradicts_external<Origin>(set: &H265VideoParameterSetFields<Origin>) -> bool {
  set.maximum_layers_minus_one == Some(0)
    || states_bits(&ProfileTierLevel::values(set))
    || set.sub_layer_ordering_information_present_flag == Some(true)
}

/// The findings of a video parameter set, whose fields give no normalized value: its profile, its tier and its level
/// are judged as a sequence parameter set's, but where its base layer is not in the bitstream, which leaves none of them
/// (section F.7.4.4; the review of revision 251 of plan Phase 4, task 9).
pub(super) fn video_findings<Origin>(set: &H265VideoParameterSetFields<Origin>, findings: &mut Vec<CodecFinding>) {
  if forbidden_nesting(set.maximum_sub_layers_minus_one, set.temporal_identifier_nesting_flag) {
    add(findings, TEMPORAL_NESTING);
  }
  if [set.maximum_layers_minus_one, set.maximum_layer_identifier].contains(&Some(RESERVED_LAYERS)) {
    add(findings, RESERVED_LAYER_COUNT);
  }
  match set.base_layer_internal_flag {
    Some(true) => {
      // The base layer alone claims no profile of a layer beside it (the review of revision 253).
      let reserved = if set.maximum_layers_minus_one == Some(0) {
        RESERVED_BESIDE_ONE_LAYER
      } else {
        RESERVED_COMPATIBILITY_FLAGS
      };
      let mut warn = |finding| add(findings, finding);
      set_indicated(&ProfileTierLevel::values(set), reserved, &mut warn);
    }
    Some(false) if contradicts_external(set) => add(findings, EXTERNAL_BASE_LAYER),
    _ => {}
  }
  if set.reserved_ones.is_some_and(|reserved| reserved != RESERVED_ONES) {
    add(findings, VIDEO_RESERVED);
  }
  let timing = [set.number_of_units_in_tick, set.time_scale];
  if timing.contains(&Some(0)) {
    add(findings, TIMING);
  }
}

/// The findings of a picture parameter set.
pub(super) fn picture_findings<Origin>(set: &H265PictureParameterSetFields<Origin>, findings: &mut Vec<CodecFinding>) {
  let beyond = |identifier: Option<u32>, count: u32| identifier.is_some_and(|identifier| identifier >= count);
  if beyond(
    set.picture_parameter_set_identifier.map(|identifier| identifier.0),
    PICTURE_IDENTIFIERS,
  ) || beyond(
    set.sequence_parameter_set_identifier.map(|identifier| identifier.0),
    SEQUENCE_IDENTIFIERS,
  ) {
    add(findings, IDENTIFIER);
  }
}

/// The normalized fields of the sequence parameter set `set`, each finding given to `warn`.
pub(super) fn set_fields<Origin>(
  set: &H265SequenceParameterSetFields<Origin>,
  warn: &mut dyn FnMut(CodecFinding),
) -> SetFields {
  let identifier = set.sequence_parameter_set_identifier.map(|identifier| identifier.0);
  if identifier.is_some_and(|identifier| identifier >= SEQUENCE_IDENTIFIERS) {
    warn(IDENTIFIER);
  }
  if forbidden_nesting(set.maximum_sub_layers_minus_one, set.temporal_identifier_nesting_flag) {
    warn(TEMPORAL_NESTING);
  }
  if set.extension_reserved_bits.is_some_and(|reserved| reserved != 0) {
    warn(RESERVED_EXTENSIONS);
  }
  let indicated = set_indicated(&ProfileTierLevel::values(set), RESERVED_COMPATIBILITY_FLAGS, warn);
  let format = set.chroma_format_indication;
  let chroma = format.and_then(chroma_format);
  if format.is_some() && chroma.is_none() {
    warn(CHROMA_FORMAT);
  }
  let (coded_size, visible_size) = sizes(set, warn);
  let depths = [set.bit_depth_luma_minus_eight, set.bit_depth_chroma_minus_eight];
  let monochrome = format == Some(MONOCHROME);
  let depth = bit_depth(depths, monochrome, LARGEST_DEPTH_MINUS_EIGHT, || warn(BIT_DEPTH));
  let within = |depth: &u32| *depth <= LARGEST_DEPTH_MINUS_EIGHT;
  let separate_depths = depth.is_none() && !monochrome && depths.iter().all(|depth| depth.as_ref().is_some_and(within));
  let signal = VideoSignal::values(set);
  let samples = Samples { format, depths };
  let video = VideoHeader {
    coded_size,
    visible_size,
    pixel_aspect_ratio: pixel_aspect_ratio(&signal, || warn(ASPECT_RATIO)),
    bit_depth: depth,
    chroma_format: chroma,
    scan_type: set.constraint_indicator_flags.and_then(scan_type),
    color: color(&signal, &samples, MATRIX_COEFFICIENTS, warn),
    frame_rate: frame_rate(set, warn),
    ..VideoHeader::default()
  };
  SetFields {
    profile: indicated.profile,
    level: indicated.level,
    high_tier: indicated.high_tier,
    separate_depths,
    video,
  }
}

/// The scan type that `general_progressive_source_flag` and `general_interlaced_source_flag` state, absent where
/// neither or both are set, since the picture timing messages then say it (section 7.4.4).
fn scan_type(constraints: u64) -> Option<ScanType> {
  let progressive = constraints & PROGRESSIVE_SOURCE != 0;
  let interlaced = constraints & INTERLACED_SOURCE != 0;
  match (progressive, interlaced) {
    (true, false) => Some(ScanType::Progressive),
    (false, true) => Some(ScanType::Interlaced),
    _ => None,
  }
}

/// Whether `width` and `height`, those of `set` that were read, are sizes that the specification allows: neither is 0,
/// and each is a multiple of `MinCbSizeY`, once the set gives the smallest coding block (section 7.4.3.2.1). A block of
/// more samples than any size has none that is its multiple.
fn conforms<Origin>(set: &H265SequenceParameterSetFields<Origin>, (width, height): (Option<u32>, Option<u32>)) -> bool {
  let block = set
    .log2_minimum_luma_coding_block_size_minus_three
    .map(|bits| 1_u32.checked_shl(bits.saturating_add(SMALLEST_BLOCK_BITS)));
  [width, height]
    .into_iter()
    .flatten()
    .all(|size| size != 0 && block.is_none_or(|block| block.is_some_and(|block| size.is_multiple_of(block))))
}

/// The size of the coded picture and that of its conformance window, where each picture is a frame: one whose VUI says
/// that its pictures are fields gives neither, and neither does one cut before the VUI says so (section E.3.1), nor one
/// whose size the specification forbids, which warns (the review of revision 247 of plan Phase 4, task 9).
fn sizes<Origin>(
  set: &H265SequenceParameterSetFields<Origin>,
  warn: &mut dyn FnMut(CodecFinding),
) -> (Option<Size>, Option<Size>) {
  let stated = (set.picture_width_in_luma_samples, set.picture_height_in_luma_samples);
  if !conforms(set, stated) {
    warn(PICTURE_SIZE);
    return (None, None);
  }
  let (Some(width), Some(height)) = stated else {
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
      let separate = set.separate_color_plane_flag == Some(true);
      window_units(format, separate).and_then(|units| window(coded, offsets, units, || warn(CONFORMANCE_WINDOW)))
    }
    _ => None,
  };
  let frames = match set.video_usability_information_present_flag {
    Some(true) => set.field_sequence_flag == Some(false),
    Some(false) => true,
    None => false,
  };
  if frames {
    (Size::new(coded.0, coded.1), visible)
  } else {
    (None, None)
  }
}

/// Whether `field_seq_flag` and `frame_field_info_present_flag` of `set` contradict its other flags, as section E.3.1
/// forbids: the second is 1 where the pictures are fields and where both source scan flags are 1, and the first is 0
/// beside `general_frame_only_constraint_flag` (the review of revision 251 of plan Phase 4, task 9).
fn contradictory_fields<Origin>(set: &H265SequenceParameterSetFields<Origin>) -> bool {
  let constraints = set.constraint_indicator_flags.unwrap_or_default();
  let both = PROGRESSIVE_SOURCE | INTERLACED_SOURCE;
  let fields = set.field_sequence_flag == Some(true);
  let unstated = set.frame_field_information_present_flag == Some(false);
  (unstated && (fields || constraints & both == both)) || (fields && constraints & FRAMES_ONLY != 0)
}

/// The constant picture rate `vui_time_scale` ÷ (`vui_num_units_in_tick` × (`elemental_duration_in_tc_minus1` + 1)) of
/// the highest sub-layer, where the HRD parameters fix it within the coded video sequence, no picture timing message
/// repeats a picture and each picture is a frame (sections E.3.1 and E.3.2; Table E.7), none where the flags that say so
/// contradict others. A tick or a time scale of 0 warns though the set ends before the other, and so does a duration of
/// any sub-layer beyond its range, whether or not a rate would come from it (the review of revision 251 of plan Phase 4,
/// task 9).
fn frame_rate<Origin>(
  set: &H265SequenceParameterSetFields<Origin>,
  warn: &mut dyn FnMut(CodecFinding),
) -> Option<Rational> {
  let (tick, scale) = (set.number_of_units_in_tick, set.time_scale);
  let layers = set
    .hypothetical_reference_decoder
    .as_ref()
    .map_or(&[][..], |decoder| decoder.sub_layers.as_slice());
  let allowed = |duration: &u32| *duration <= LARGEST_ELEMENTAL_DURATION_MINUS_ONE;
  let mut durations = layers
    .iter()
    .filter_map(|layer| layer.elemental_duration_in_ticks_minus_one.as_ref());
  let without_clock = [tick, scale].contains(&Some(0));
  if without_clock || !durations.all(allowed) {
    warn(TIMING);
  }
  let contradictory = contradictory_fields(set);
  if contradictory {
    warn(FRAME_FIELD_INFORMATION);
  }
  let stated = set.field_sequence_flag == Some(false) && set.frame_field_information_present_flag == Some(false);
  if without_clock || contradictory || !stated {
    return None;
  }
  let layer = layers.get(usize::from(set.maximum_sub_layers_minus_one?))?;
  let fixed =
    layer.fixed_picture_rate_general_flag == Some(true) || layer.fixed_picture_rate_within_sequence_flag == Some(true);
  let duration = layer
    .elemental_duration_in_ticks_minus_one
    .filter(|duration| fixed && allowed(duration))?;
  let period = u64::from(tick?).saturating_mul(u64::from(duration).saturating_add(1));
  Rational::new(i64::from(scale?), period)
}

/// `value` in units of 1 ÷ `denominator` where it lies in `range`, outside which the specification leaves it unknown.
fn specified(value: u32, range: &RangeInclusive<u32>, denominator: u64) -> Option<Rational> {
  let known = range.contains(&value).then(|| i64::from(value))?;
  Rational::new(known, denominator)
}

/// The mastering display of `display`, each coordinate and luminance outside the range that the specification gives it
/// unknown: the primaries in the order that it suggests, green, blue and red (section D.3.28). The smallest maximum
/// luminance forbids the largest minimum, the same, which is withheld, its finding given to `warn` (the review of
/// revision 250 of plan Phase 4, task 9).
pub(super) fn mastering_display(
  display: &H265MasteringDisplayValues,
  warn: &mut dyn FnMut(CodecFinding),
) -> Option<MasteringDisplay> {
  let (maximum, minimum) = (
    display.maximum_display_mastering_luminance,
    display.minimum_display_mastering_luminance,
  );
  let forbidden = maximum == *MAXIMUM_LUMINANCES.start() && minimum == *MINIMUM_LUMINANCES.end();
  if forbidden {
    warn(MASTERING_DISPLAY_LUMINANCE);
  }
  let point = |horizontal: u16, vertical: u16| {
    Chromaticity::of_bitstream(
      specified(horizontal.into(), &X_COORDINATES, CHROMATICITY_DENOMINATOR),
      specified(vertical.into(), &Y_COORDINATES, CHROMATICITY_DENOMINATOR),
    )
  };
  let [green_x, blue_x, red_x] = display.display_primaries_x;
  let [green_y, blue_y, red_y] = display.display_primaries_y;
  MasteringDisplay::of_bitstream(
    point(red_x, red_y),
    point(green_x, green_y),
    point(blue_x, blue_y),
    point(display.white_point_x, display.white_point_y),
    specified(maximum, &MAXIMUM_LUMINANCES, LUMINANCE_DENOMINATOR),
    specified(minimum, &MINIMUM_LUMINANCES, LUMINANCE_DENOMINATOR).filter(|_| !forbidden),
  )
}

/// The content light level of `light`, a value of 0 stating no bound (section D.3.35).
pub(super) fn content_light_level(light: H265ContentLightLevelValues) -> Option<ContentLightLevel> {
  let bound = |value: u16| (value > 0).then(|| u64::from(value));
  ContentLightLevel::of_bitstream(
    bound(light.maximum_content_light_level),
    bound(light.maximum_picture_average_light_level),
  )
}
