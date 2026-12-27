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

//! AV1 Bitstream & Decoding Process Specification, sections 4.10.3, 5.3.4, 5.5 and 6.4: the sequence header OBU,
//! `sequence_header_obu()` with its `color_config()`, `timing_info()`, `decoder_model_info()` and
//! `operating_parameters_info()`, then its trailing bits, whose one bit and zero bits, through the zero padding bytes
//! that may follow to the OBU's end, are checked (sections 5.3.1 and 6.2.4; the review of revision 202 of plan Phase 4,
//! task 6, part 6b). The OBU's size, or a packet's rest where the OBU states none, ends the fields: once the fields
//! read leave fewer bits than the rest of the header takes at its fewest, with its trailing one bit, the header is
//! malformed at the field that shows it, before its later fields are read (plan section 7.4, "Malformed"). A reserved
//! `seq_profile` stops the reader before any field after it, since this version does not know their syntax (the
//! maintainer's choice at plan Phase 4, task 6).

use super::parser::Av1Header;
use super::unit::UnitHeader;
use crate::codecs::reading::{Bits, Record, Stop};
use crate::details::av1::constants::{
  ADDITIONAL_FRAME_IDENTIFIER_BITS, CODE_POINT_BITS, DELAY_LENGTH_BITS, DELTA_FRAME_IDENTIFIER_BITS,
  DISPLAY_DELAY_BITS, FRAME_SIZE_LENGTH_BITS, HIGH_PROFILE, LARGEST_LEADING_ZEROS, LAST_PROFILE, LAST_UNTIERED_LEVEL,
  LEVEL_INDEX_BITS, MOST_OPERATING_POINTS, OPERATING_POINT_COUNT_BITS, OPERATING_POINT_INDICATOR_BITS,
  ORDER_HINT_LENGTH_BITS, PROFESSIONAL_PROFILE, PROFILE_BITS, SAMPLE_POSITION_BITS, SRGB_CODE_POINTS, TICK_BITS,
};
use crate::details::av1::layout::extent;
use crate::details::av1::{Av1OperatingPointValues, Av1Values};
use crate::utilities::{BitRemainder, ByteReader};

/// The operating points that the reader keeps.
type Points = [Av1OperatingPointValues; MOST_OPERATING_POINTS];

impl Av1Header {
  /// The sequence header of the OBU whose header `unit` the walk read from `boundary`: its fields, kept as they are
  /// read once the record holds its payload or shows its end.
  pub(super) fn sequence<'bytes>(
    &mut self,
    unit: &UnitHeader,
    record: &mut Record<'bytes>,
    boundary: ByteReader<'bytes>,
  ) -> Result<(), Stop> {
    unit.keep(&mut self.kept.values);
    unit.hold_payload(record, boundary)?;
    // An OBU that states no size fills the packet's rest (`aom-av1-isobmff` 2.4).
    let bound = unit.payload().or_else(|| record.packet_room());
    let Self { kept, .. } = self;
    record.bits(BitRemainder::default(), |bits| {
      if let Some(bound) = bound {
        bits.bound(bound)?;
      }
      sequence_header(&mut Reading {
        bits,
        values: &mut kept.values,
        points: &mut kept.points,
      })
    })?;
    self.finish();
    Ok(())
  }
}

/// The fields of a sequence header as they are read, with the end that they must leave room before.
struct Reading<'reading, 'bytes> {
  bits: &'reading mut Bits<'bytes>,
  values: &'reading mut Av1Values,
  points: &'reading mut Points,
}

impl Reading<'_, '_> {
  /// Whether the end leaves room for the fewest bits of the fields not yet read and the trailing one bit.
  fn room(&self) -> Result<(), Stop> {
    self.fits(self.fewest())
  }

  /// The fewest bits of the fields not yet read.
  fn fewest(&self) -> u64 {
    extent(self.values, &self.points[..], usize::MAX).fewest
  }

  /// Whether the end leaves room for `bits` more bits and the trailing one bit.
  fn fits(&self, bits: u64) -> Result<(), Stop> {
    let least = self.bits.position().saturating_add(bits);
    if least.saturating_add(1) > self.bits.known_end() {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// A flag, kept where `slot` puts it.
  fn flag(&mut self, slot: fn(&mut Av1Values) -> &mut Option<bool>) -> Result<bool, Stop> {
    let value = self.bits.flag()?;
    *slot(self.values) = Some(value);
    self.room()?;
    Ok(value)
  }

  /// A number of `width` bits, kept where `slot` puts it.
  fn number<Value: TryFrom<u64> + Copy>(
    &mut self,
    width: u32,
    slot: fn(&mut Av1Values) -> &mut Option<Value>,
  ) -> Result<Value, Stop> {
    let value = self.bits.read(width)?;
    *slot(self.values) = Some(value);
    self.room()?;
    Ok(value)
  }

  /// A flag of the operating point of `index`.
  fn point_flag(
    &mut self,
    index: usize,
    slot: fn(&mut Av1OperatingPointValues) -> &mut Option<bool>,
  ) -> Result<bool, Stop> {
    let value = self.bits.flag()?;
    if let Some(point) = self.points.get_mut(index) {
      *slot(point) = Some(value);
    }
    self.room()?;
    Ok(value)
  }

  /// A number of `width` bits of the operating point of `index`.
  fn point_number<Value: TryFrom<u64> + Copy>(
    &mut self,
    index: usize,
    width: u32,
    slot: fn(&mut Av1OperatingPointValues) -> &mut Option<Value>,
  ) -> Result<Value, Stop> {
    let value = self.bits.read(width)?;
    if let Some(point) = self.points.get_mut(index) {
      *slot(point) = Some(value);
    }
    self.room()?;
    Ok(value)
  }

  /// `num_ticks_per_picture_minus_1`, a `uvlc()`: its leading zeros, then as many value bits, or none from 32 zeros on,
  /// which give `(1 << 32) - 1` (section 4.10.3). Each leading zero is checked against the end as a field is: the rest
  /// of the `uvlc()` takes at least its one bit and as many value bits as zeros, or the zeros to 32 and the one bit,
  /// whichever are fewer, so that a size too small for any value it can still take is malformed at the zero that shows
  /// it, before the zeros after it are read (the review of revision 203 of plan Phase 4, task 6, part 6b). Its one bit
  /// gives its width, which is checked before its value bits are read (the review of revision 204). The fields after it
  /// take as many bits at their fewest at each check, since no value is kept while it is read, so they are counted once.
  fn ticks(&mut self) -> Result<(), Stop> {
    // The fields not read count the `uvlc()` at its fewest, its one bit.
    let after = self.fewest().saturating_sub(1);
    let mut zeros = 0_u32;
    while !self.bits.flag()? {
      zeros = zeros.saturating_add(1);
      // The one bit, and the value bits or the zeros to 32.
      let rest = zeros.min(LARGEST_LEADING_ZEROS.saturating_sub(zeros)).saturating_add(1);
      self.fits(after.saturating_add(u64::from(rest)))?;
    }
    let value = if zeros >= LARGEST_LEADING_ZEROS {
      u32::MAX
    } else {
      self.fits(after.saturating_add(u64::from(zeros)))?;
      let bits: u64 = self.bits.read(zeros)?;
      let base = 1_u64.checked_shl(zeros).unwrap_or_default().saturating_sub(1);
      u32::try_from(base.saturating_add(bits)).map_err(|_| Stop::Malformed)?
    };
    self.values.number_of_ticks_per_picture_minus_one = Some(value);
    self.room()
  }
}

/// `sequence_header_obu()` (section 5.5.1), then `trailing_bits()` to the OBU's end (sections 5.3.1 and 5.3.4).
fn sequence_header(reading: &mut Reading<'_, '_>) -> Result<(), Stop> {
  let profile: u8 = reading.bits.read(PROFILE_BITS)?; // seq_profile
  reading.values.sequence_profile = Some(profile);
  if profile > LAST_PROFILE {
    return Err(Stop::Version);
  }
  reading.room()?;
  reading.flag(|values| &mut values.still_picture)?; // still_picture
  let reduced = reading.flag(|values| &mut values.reduced_still_picture_header)?; // reduced_still_picture_header
  if reduced {
    reading.point_number::<u8>(0, LEVEL_INDEX_BITS, |point| &mut point.sequence_level_index)?; // seq_level_idx[0]
  } else {
    operating_points(reading)?;
  }
  frame_tools(reading, reduced)?;
  color_configuration(reading, profile)?;
  reading.flag(|values| &mut values.film_grain_parameters_present)?; // film_grain_params_present
  if !reading.bits.flag()? {
    return Err(Stop::Malformed); // trailing_one_bit
  }
  while reading.bits.position().checked_rem(u64::from(u8::BITS)) != Some(0) {
    if reading.bits.flag()? {
      return Err(Stop::Malformed); // trailing_zero_bit
    }
  }
  // The zero bits run on as padding bytes to the OBU's end (section 6.2.4).
  while reading.bits.position() < reading.bits.known_end() {
    if reading.bits.read::<u8>(u8::BITS)? != 0 {
      return Err(Stop::Malformed); // trailing_zero_bit
    }
  }
  Ok(())
}

/// The timing information, the decoder model information and the operating points of a header that is not reduced
/// (sections 5.5.1 and 5.5.3 to 5.5.5).
fn operating_points(reading: &mut Reading<'_, '_>) -> Result<(), Stop> {
  let timing = reading.flag(|values| &mut values.timing_information_present_flag)?; // timing_info_present_flag
  let mut model = false;
  if timing {
    reading.number::<u32>(TICK_BITS, |values| &mut values.number_of_units_in_display_tick)?; // num_units_in_display_tick
    reading.number::<u32>(TICK_BITS, |values| &mut values.time_scale)?; // time_scale
    if reading.flag(|values| &mut values.equal_picture_interval)? {
      reading.ticks()?; // num_ticks_per_picture_minus_1
    }
    model = reading.flag(|values| &mut values.decoder_model_information_present_flag)?; // decoder_model_info_present_flag
    if model {
      reading.number::<u8>(DELAY_LENGTH_BITS, |values| &mut values.buffer_delay_length_minus_one)?; // buffer_delay_length_minus_1
      reading.number::<u32>(TICK_BITS, |values| &mut values.number_of_units_in_decoding_tick)?; // num_units_in_decoding_tick
      reading.number::<u8>(DELAY_LENGTH_BITS, |values| {
        &mut values.buffer_removal_time_length_minus_one
      })?; // buffer_removal_time_length_minus_1
      reading.number::<u8>(DELAY_LENGTH_BITS, |values| {
        &mut values.frame_presentation_time_length_minus_one
      })?; // frame_presentation_time_length_minus_1
    }
  }
  let display = reading.flag(|values| &mut values.initial_display_delay_present_flag)?; // initial_display_delay_present_flag
  let count: u8 = reading.number(OPERATING_POINT_COUNT_BITS, |values| {
    &mut values.operating_points_count_minus_one
  })?; // operating_points_cnt_minus_1
  let delays = reading
    .values
    .buffer_delay_length_minus_one
    .map_or(1, |length| u32::from(length).saturating_add(1));
  for index in 0..=usize::from(count) {
    reading.point_number::<u16>(index, OPERATING_POINT_INDICATOR_BITS, |point| {
      &mut point.operating_point_indicator
    })?; // operating_point_idc[i]
    let level: u8 = reading.point_number(index, LEVEL_INDEX_BITS, |point| &mut point.sequence_level_index)?; // seq_level_idx[i]
    if level > LAST_UNTIERED_LEVEL {
      reading.point_flag(index, |point| &mut point.sequence_tier)?; // seq_tier[i]
    }
    if model && reading.point_flag(index, |point| &mut point.decoder_model_present)? {
      // decoder_model_present_for_this_op[i], then operating_parameters_info(i)
      reading.point_number::<u32>(index, delays, |point| &mut point.decoder_buffer_delay)?; // decoder_buffer_delay[op]
      reading.point_number::<u32>(index, delays, |point| &mut point.encoder_buffer_delay)?; // encoder_buffer_delay[op]
      reading.point_flag(index, |point| &mut point.low_delay_mode_flag)?; // low_delay_mode_flag[op]
    }
    if display && reading.point_flag(index, |point| &mut point.initial_display_delay_present)? {
      // initial_display_delay_present_for_this_op[i]
      reading.point_number::<u8>(index, DISPLAY_DELAY_BITS, |point| {
        &mut point.initial_display_delay_minus_one
      })?; // initial_display_delay_minus_1[i]
    }
  }
  Ok(())
}

/// The frame size, the frame identifiers and the coding tools (section 5.5.1).
fn frame_tools(reading: &mut Reading<'_, '_>, reduced: bool) -> Result<(), Stop> {
  let width: u8 = reading.number(FRAME_SIZE_LENGTH_BITS, |values| &mut values.frame_width_bits_minus_one)?; // frame_width_bits_minus_1
  let height: u8 = reading.number(FRAME_SIZE_LENGTH_BITS, |values| &mut values.frame_height_bits_minus_one)?; // frame_height_bits_minus_1
  let stated = |bits: u8| u32::from(bits).saturating_add(1);
  reading.number::<u16>(stated(width), |values| &mut values.maximum_frame_width_minus_one)?; // max_frame_width_minus_1
  reading.number::<u16>(stated(height), |values| &mut values.maximum_frame_height_minus_one)?; // max_frame_height_minus_1
  if !reduced && reading.flag(|values| &mut values.frame_identifier_numbers_present_flag)? {
    // frame_id_numbers_present_flag
    reading.number::<u8>(DELTA_FRAME_IDENTIFIER_BITS, |values| {
      &mut values.delta_frame_identifier_length_minus_two
    })?; // delta_frame_id_length_minus_2
    reading.number::<u8>(ADDITIONAL_FRAME_IDENTIFIER_BITS, |values| {
      &mut values.additional_frame_identifier_length_minus_one
    })?; // additional_frame_id_length_minus_1
  }
  reading.flag(|values| &mut values.use_128_by_128_superblock)?; // use_128x128_superblock
  reading.flag(|values| &mut values.enable_filter_intra)?; // enable_filter_intra
  reading.flag(|values| &mut values.enable_intra_edge_filter)?; // enable_intra_edge_filter
  if !reduced {
    reading.flag(|values| &mut values.enable_inter_intra_compound)?; // enable_interintra_compound
    reading.flag(|values| &mut values.enable_masked_compound)?; // enable_masked_compound
    reading.flag(|values| &mut values.enable_warped_motion)?; // enable_warped_motion
    reading.flag(|values| &mut values.enable_dual_filter)?; // enable_dual_filter
    let hint = reading.flag(|values| &mut values.enable_order_hint)?; // enable_order_hint
    if hint {
      reading.flag(|values| &mut values.enable_joint_compound)?; // enable_jnt_comp
      reading.flag(|values| &mut values.enable_reference_frame_motion_vectors)?; // enable_ref_frame_mvs
    }
    let choose = reading.flag(|values| &mut values.sequence_choose_screen_content_tools)?; // seq_choose_screen_content_tools
    // `SELECT_SCREEN_CONTENT_TOOLS`, which choosing sets, is above 0, as a forced 1 is.
    let tools = choose || reading.flag(|values| &mut values.sequence_force_screen_content_tools)?; // seq_force_screen_content_tools
    if tools && !reading.flag(|values| &mut values.sequence_choose_integer_motion_vector)? {
      // seq_choose_integer_mv
      reading.flag(|values| &mut values.sequence_force_integer_motion_vector)?; // seq_force_integer_mv
    }
    if hint {
      reading.number::<u8>(ORDER_HINT_LENGTH_BITS, |values| &mut values.order_hint_bits_minus_one)?; // order_hint_bits_minus_1
    }
  }
  reading.flag(|values| &mut values.enable_super_resolution)?; // enable_superres
  reading.flag(|values| &mut values.enable_constrained_directional_enhancement_filter)?; // enable_cdef
  reading.flag(|values| &mut values.enable_restoration)?; // enable_restoration
  Ok(())
}

/// `color_config()` (section 5.5.2).
fn color_configuration(reading: &mut Reading<'_, '_>, profile: u8) -> Result<(), Stop> {
  let high = reading.flag(|values| &mut values.high_bit_depth)?; // high_bitdepth
  let professional = profile == PROFESSIONAL_PROFILE;
  let twelve = professional && high && reading.flag(|values| &mut values.twelve_bit)?; // twelve_bit
  let monochrome = profile != HIGH_PROFILE && reading.flag(|values| &mut values.monochrome)?; // mono_chrome
  let mut code_points = [None; SRGB_CODE_POINTS.len()];
  if reading.flag(|values| &mut values.color_description_present_flag)? {
    // color_description_present_flag
    code_points = [
      Some(reading.number::<u8>(CODE_POINT_BITS, |values| &mut values.color_primaries)?), // color_primaries
      Some(reading.number::<u8>(CODE_POINT_BITS, |values| &mut values.transfer_characteristics)?), // transfer_characteristics
      Some(reading.number::<u8>(CODE_POINT_BITS, |values| &mut values.matrix_coefficients)?), // matrix_coefficients
    ];
  }
  if monochrome {
    reading.flag(|values| &mut values.color_range)?; // color_range
    return Ok(());
  }
  if code_points != SRGB_CODE_POINTS.map(Some) {
    reading.flag(|values| &mut values.color_range)?; // color_range
    let (horizontal, vertical) = if professional && twelve {
      let horizontal = reading.flag(|values| &mut values.subsampling_x)?; // subsampling_x
      (
        horizontal,
        horizontal && reading.flag(|values| &mut values.subsampling_y)?,
      ) // subsampling_y
    } else {
      (profile != HIGH_PROFILE, profile == 0)
    };
    if horizontal && vertical {
      reading.number::<u8>(SAMPLE_POSITION_BITS, |values| &mut values.chroma_sample_position)?; // chroma_sample_position
    }
  }
  reading.flag(|values| &mut values.separate_chroma_delta_quantizers)?; // separate_uv_delta_q
  Ok(())
}
