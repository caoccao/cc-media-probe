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
//! The fields of an AV1 sequence header in their order (AV1 Bitstream & Decoding Process Specification, sections 4.10.3,
//! 5.5 and 6.4), along the branch of the syntax that its values take, each with its width in bits and whether it was
//! read. A value not yet read takes the branch of the fewest bits, so that the fields after the last one read give the
//! fewest bits that the rest of the header can take, which a stated size must hold (plan section 7.4, "Malformed"),
//! and the rules of the details check the fields read in their order (consistency check, section 8.9). One walk gives
//! both, so that the reader and the rules follow one syntax (R36). A walk can count only the first fields read, the
//! later ones taken as not yet read, which gives the bits that the reader saw at each field it read.

use super::constants::{
  ADDITIONAL_FRAME_IDENTIFIER_BITS, CODE_POINT_BITS, DELAY_LENGTH_BITS, DELTA_FRAME_IDENTIFIER_BITS,
  DISPLAY_DELAY_BITS, FRAME_SIZE_LENGTH_BITS, HIGH_PROFILE, LARGEST_LEADING_ZEROS, LAST_PROFILE, LAST_UNTIERED_LEVEL,
  LEVEL_INDEX_BITS, OPERATING_POINT_COUNT_BITS, OPERATING_POINT_INDICATOR_BITS, ORDER_HINT_LENGTH_BITS,
  PROFESSIONAL_PROFILE, PROFILE_BITS, SAMPLE_POSITION_BITS, SRGB_CODE_POINTS, TICK_BITS,
};
use super::{Av1OperatingPointValues, Av1Values};

/// One field of a sequence header along the branch that its values take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Field {
  /// Its width in bits: 0 where the branch does not read it, and the fewest that it can take where its width is not
  /// certain.
  pub(crate) width: u32,
  /// Whether it was read.
  pub(crate) read: bool,
  /// Whether its width is certain: a `uvlc()` not read, or read as `(1 << 32) - 1`, whose leading zeros may have been
  /// more than 32, is not (section 4.10.3).
  pub(crate) certain: bool,
  /// Whether it is the `uvlc()` of the branch, which the reader checks against the end at each of its leading zeros
  /// and, once its one bit gives its width, before its value bits (the review of revision 204 of plan Phase 4, task 6,
  /// part 6b).
  pub(crate) variable: bool,
}

/// The bits that the first fields read of a sequence header take, and the fewest that the fields after them can take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Extent {
  /// The bits of the fields read, the fewest where a width is not certain.
  pub(crate) read: u64,
  /// The fewest bits of the fields not read, before the trailing bits.
  pub(crate) fewest: u64,
  /// Whether the widths of the fields read are certain.
  pub(crate) certain: bool,
  /// Whether the last field read is the `uvlc()`, whose checks within it ask for the bits that the one after it asks
  /// for: at its last leading zero, or once its one bit gives its width, those of its whole width, before the fields
  /// after it at their fewest and the trailing one bit.
  pub(crate) last_variable: bool,
  /// Whether the first field not read along the branch is the `uvlc()`, whose leading zeros, which a check follows
  /// each of, ask for more bits at each, without bound.
  pub(crate) next_variable: bool,
}

/// The fields that a walk visits, the first `reads` of those read counting as read.
struct Walk<'visit, Visit> {
  visit: &'visit mut Visit,
  /// The fields read that still count as read: those after them are taken as not yet read.
  reads: usize,
  /// Whether the field visited last counts as read.
  kept: bool,
}

impl<Visit: FnMut(Field)> Walk<'_, Visit> {
  /// Whether a field that `read` says was read counts as read.
  fn count(&mut self, read: bool) -> bool {
    self.kept = read && self.reads > 0;
    if self.kept {
      self.reads = self.reads.saturating_sub(1);
    }
    self.kept
  }

  /// A field of `width` bits, 0 off the branch.
  fn field(&mut self, width: u32, read: bool) {
    let read = self.count(read);
    (self.visit)(Field {
      width,
      read,
      certain: true,
      variable: false,
    });
  }

  /// A field of `width` bits whose `value` decides the branch: the value where it counts as read.
  fn value<Value>(&mut self, width: u32, value: Option<Value>) -> Option<Value> {
    self.field(width, value.is_some());
    value.filter(|_| self.kept)
  }

  /// A `uvlc()` that the branch reads where `taken`: `2L + 1` bits for a value whose `L` leading zeros are below 32,
  /// and at least 33 otherwise (section 4.10.3).
  fn variable(&mut self, taken: bool, value: Option<u32>) {
    let read = self.count(value.is_some());
    let field = match value.filter(|_| read) {
      _ if !taken => Field {
        width: 0,
        read,
        certain: true,
        variable: false,
      },
      Some(value) if value < u32::MAX => {
        let zeros = u64::BITS
          .saturating_sub(1)
          .saturating_sub((u64::from(value).saturating_add(1)).leading_zeros());
        Field {
          width: zeros.saturating_add(zeros).saturating_add(1),
          read: true,
          certain: true,
          variable: true,
        }
      }
      value => Field {
        width: if value.is_some() {
          LARGEST_LEADING_ZEROS.saturating_add(1)
        } else {
          1
        },
        read,
        certain: false,
        variable: true,
      },
    };
    (self.visit)(field);
  }
}

/// The bits of `bits` where `taken`, and none otherwise.
fn width(taken: bool, bits: u32) -> u32 {
  if taken { bits } else { 0 }
}

/// The bits of a field whose width is a stated length less 1, `length`, and of one bit before it is read.
fn stated(length: Option<u8>) -> u32 {
  length.map_or(1, |length| u32::from(length).saturating_add(1))
}

/// Visits the fields of `sequence_header_obu()` (section 5.5.1) along the branch that `values` and `points` take, a
/// value not read taking the branch of the fewest bits; the fields after a reserved `seq_profile` are not visited,
/// since this version does not know their syntax.
pub(crate) fn sequence_fields(values: &Av1Values, points: &[Av1OperatingPointValues], visit: &mut impl FnMut(Field)) {
  fields_through(values, points, usize::MAX, visit);
}

/// Visits the fields as `sequence_fields` does, the first `reads` fields read alone counting as read.
fn fields_through(values: &Av1Values, points: &[Av1OperatingPointValues], reads: usize, visit: &mut impl FnMut(Field)) {
  let mut walk = Walk {
    visit,
    reads,
    kept: false,
  };
  let profile = walk.value(PROFILE_BITS, values.sequence_profile);
  if profile.is_some_and(|profile| profile > LAST_PROFILE) {
    return;
  }
  walk.field(1, values.still_picture.is_some());
  let reduced = walk.value(1, values.reduced_still_picture_header);
  let full = !reduced.unwrap_or(true);
  operating_points(&mut walk, values, points, full);
  frame_tools(&mut walk, values, full);
  color(&mut walk, values, profile.unwrap_or_default());
  walk.field(1, values.film_grain_parameters_present.is_some());
}

/// The timing, the decoder model and the operating points (sections 5.5.1, 5.5.3 to 5.5.5); a reduced still-picture
/// header, not `full`, reads the first operating point's level alone.
fn operating_points<Visit: FnMut(Field)>(
  walk: &mut Walk<'_, Visit>,
  values: &Av1Values,
  points: &[Av1OperatingPointValues],
  full: bool,
) {
  let present = walk.value(width(full, 1), values.timing_information_present_flag);
  let timing = full && present.unwrap_or(false);
  walk.field(
    width(timing, TICK_BITS),
    values.number_of_units_in_display_tick.is_some(),
  );
  walk.field(width(timing, TICK_BITS), values.time_scale.is_some());
  let equal = walk.value(width(timing, 1), values.equal_picture_interval);
  walk.variable(
    timing && equal.unwrap_or(false),
    values.number_of_ticks_per_picture_minus_one,
  );
  let present = walk.value(width(timing, 1), values.decoder_model_information_present_flag);
  let model = timing && present.unwrap_or(false);
  let delays = stated(walk.value(width(model, DELAY_LENGTH_BITS), values.buffer_delay_length_minus_one));
  walk.field(
    width(model, TICK_BITS),
    values.number_of_units_in_decoding_tick.is_some(),
  );
  walk.field(
    width(model, DELAY_LENGTH_BITS),
    values.buffer_removal_time_length_minus_one.is_some(),
  );
  walk.field(
    width(model, DELAY_LENGTH_BITS),
    values.frame_presentation_time_length_minus_one.is_some(),
  );
  let present = walk.value(width(full, 1), values.initial_display_delay_present_flag);
  let display = full && present.unwrap_or(false);
  let count = walk.value(
    width(full, OPERATING_POINT_COUNT_BITS),
    values.operating_points_count_minus_one,
  );
  let stated_points = if full {
    count.map_or(1, |count| usize::from(count).saturating_add(1))
  } else {
    1
  };
  for index in 0..stated_points {
    let point = points.get(index).copied().unwrap_or_default();
    walk.field(
      width(full, OPERATING_POINT_INDICATOR_BITS),
      point.operating_point_indicator.is_some(),
    );
    let level = walk.value(LEVEL_INDEX_BITS, point.sequence_level_index);
    let tiered = full && level.is_some_and(|level| level > LAST_UNTIERED_LEVEL);
    walk.field(width(tiered, 1), point.sequence_tier.is_some());
    let present = walk.value(width(model, 1), point.decoder_model_present);
    let parameters = model && present.unwrap_or(false);
    walk.field(width(parameters, delays), point.decoder_buffer_delay.is_some());
    walk.field(width(parameters, delays), point.encoder_buffer_delay.is_some());
    walk.field(width(parameters, 1), point.low_delay_mode_flag.is_some());
    let present = walk.value(width(display, 1), point.initial_display_delay_present);
    let delay = display && present.unwrap_or(false);
    walk.field(
      width(delay, DISPLAY_DELAY_BITS),
      point.initial_display_delay_minus_one.is_some(),
    );
  }
}

/// The operating points that `values` state, one before `operating_points_cnt_minus_1` is read and for a reduced
/// still-picture header (section 5.5.1).
pub(crate) fn operating_point_count(values: &Av1Values) -> usize {
  if values.reduced_still_picture_header == Some(false) {
    values
      .operating_points_count_minus_one
      .map_or(1, |count| usize::from(count).saturating_add(1))
  } else {
    1
  }
}

/// The frame size, the frame identifiers and the coding tools (section 5.5.1); a reduced still-picture header, not
/// `full`, leaves out what a still picture does not need.
fn frame_tools<Visit: FnMut(Field)>(walk: &mut Walk<'_, Visit>, values: &Av1Values, full: bool) {
  let width_bits = walk.value(FRAME_SIZE_LENGTH_BITS, values.frame_width_bits_minus_one);
  let height_bits = walk.value(FRAME_SIZE_LENGTH_BITS, values.frame_height_bits_minus_one);
  walk.field(stated(width_bits), values.maximum_frame_width_minus_one.is_some());
  walk.field(stated(height_bits), values.maximum_frame_height_minus_one.is_some());
  let present = walk.value(width(full, 1), values.frame_identifier_numbers_present_flag);
  let identifiers = full && present.unwrap_or(false);
  walk.field(
    width(identifiers, DELTA_FRAME_IDENTIFIER_BITS),
    values.delta_frame_identifier_length_minus_two.is_some(),
  );
  walk.field(
    width(identifiers, ADDITIONAL_FRAME_IDENTIFIER_BITS),
    values.additional_frame_identifier_length_minus_one.is_some(),
  );
  walk.field(1, values.use_128_by_128_superblock.is_some());
  walk.field(1, values.enable_filter_intra.is_some());
  walk.field(1, values.enable_intra_edge_filter.is_some());
  walk.field(width(full, 1), values.enable_inter_intra_compound.is_some());
  walk.field(width(full, 1), values.enable_masked_compound.is_some());
  walk.field(width(full, 1), values.enable_warped_motion.is_some());
  walk.field(width(full, 1), values.enable_dual_filter.is_some());
  let enabled = walk.value(width(full, 1), values.enable_order_hint);
  let hint = full && enabled.unwrap_or(false);
  walk.field(width(hint, 1), values.enable_joint_compound.is_some());
  walk.field(width(hint, 1), values.enable_reference_frame_motion_vectors.is_some());
  let choose = walk
    .value(width(full, 1), values.sequence_choose_screen_content_tools)
    .unwrap_or(false);
  let force = walk.value(width(full && !choose, 1), values.sequence_force_screen_content_tools);
  // `SELECT_SCREEN_CONTENT_TOOLS`, which choosing sets, is above 0, as a forced 1 is.
  let tools = full && (choose || force.unwrap_or(false));
  let integer = walk
    .value(width(tools, 1), values.sequence_choose_integer_motion_vector)
    .unwrap_or(true);
  walk.field(
    width(tools && !integer, 1),
    values.sequence_force_integer_motion_vector.is_some(),
  );
  walk.field(
    width(hint, ORDER_HINT_LENGTH_BITS),
    values.order_hint_bits_minus_one.is_some(),
  );
  walk.field(1, values.enable_super_resolution.is_some());
  walk.field(1, values.enable_constrained_directional_enhancement_filter.is_some());
  walk.field(1, values.enable_restoration.is_some());
}

/// `color_config()` (section 5.5.2) of a header of `profile`.
fn color<Visit: FnMut(Field)>(walk: &mut Walk<'_, Visit>, values: &Av1Values, profile: u8) {
  let high = walk.value(1, values.high_bit_depth).unwrap_or(false);
  let professional = profile == PROFESSIONAL_PROFILE;
  let twelve = walk.value(width(professional && high, 1), values.twelve_bit);
  let twelve = professional && high && twelve.unwrap_or(false);
  let monochrome = walk.value(width(profile != HIGH_PROFILE, 1), values.monochrome);
  let monochrome = profile != HIGH_PROFILE && monochrome.unwrap_or(true);
  let described = walk.value(1, values.color_description_present_flag).unwrap_or(false);
  let code_points = [
    values.color_primaries,
    values.transfer_characteristics,
    values.matrix_coefficients,
  ]
  .map(|code_point| walk.value(width(described, CODE_POINT_BITS), code_point));
  // sRGB, which reads no range, is the branch of the fewest bits until a code point read shows another.
  let srgb = described
    && code_points
      .iter()
      .zip(SRGB_CODE_POINTS)
      .all(|(read, srgb)| read.is_none_or(|read| read == srgb));
  walk.field(width(monochrome || !srgb, 1), values.color_range.is_some());
  let chroma = !monochrome && !srgb;
  let read = chroma && professional && twelve;
  let horizontal = walk.value(width(read, 1), values.subsampling_x);
  // The subsampling that the profile sets, or the fewest bits where it is read.
  let horizontal = if read {
    horizontal.unwrap_or(false)
  } else {
    chroma && profile != HIGH_PROFILE
  };
  let vertical = walk.value(width(read && horizontal, 1), values.subsampling_y);
  let vertical = if read {
    horizontal && vertical.unwrap_or(false)
  } else {
    chroma && profile == 0
  };
  walk.field(
    width(chroma && horizontal && vertical, SAMPLE_POSITION_BITS),
    values.chroma_sample_position.is_some(),
  );
  walk.field(width(!monochrome, 1), values.separate_chroma_delta_quantizers.is_some());
}

/// The bits of the first `reads` fields read of `values` and `points`, and the fewest that the fields after them can
/// take, the fields read after them taken as not yet read, with whether the last of them or the first after them is
/// the `uvlc()`.
pub(crate) fn extent(values: &Av1Values, points: &[Av1OperatingPointValues], reads: usize) -> Extent {
  let mut extent = Extent {
    certain: true,
    ..Extent::default()
  };
  let mut next = None;
  fields_through(values, points, reads, &mut |field| {
    let bits = u64::from(field.width);
    if field.read {
      extent.read = extent.read.saturating_add(bits);
      extent.certain = extent.certain && field.certain;
      extent.last_variable = field.variable;
    } else if bits > 0 {
      extent.fewest = extent.fewest.saturating_add(bits);
      next = next.or(Some(field.variable));
    }
  });
  extent.next_variable = next == Some(true);
  extent
}
