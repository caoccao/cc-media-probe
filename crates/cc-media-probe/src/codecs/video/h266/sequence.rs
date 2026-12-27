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

//! ITU-T H.266, section 7.3.2.4: `seq_parameter_set_rbsp( )`, whose fields that describe the format are kept as they
//! are read, with the timing of `timing.rs` and the VUI of `usability.rs`, through the flags of its extensions. The
//! coding tools between them, which decide where the fields after them lie, are read past (`tools.rs`), and so are the
//! general constraints, the levels of the sublayers, the sub-profiles and the places of the subpictures. A set without
//! an extension that this version of the specification reserves ends at its trailing bits. A count beyond the range that
//! the specification gives it, whose loop runs past what a set can hold, makes the set malformed there, and so does a
//! bit of alignment that is not the one that the syntax writes.

use super::constants::{
  ADDITIONAL_COUNT_BITS, CONSTRAINT_BITS, CONSTRAINT_HALF_BITS, LARGEST_SUBPICTURE_IDENTIFIER_BITS_MINUS_ONE,
  PICTURE_AXES, RANGE_EXTENSION_FLAGS, SMALLEST_TREE_BITS, SUBPICTURE_FLAGS,
};
use super::timing::timing;
use super::tools::{Coding, tools, within};
use super::usability::usability;
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::codecs::video::parameter_sets::reading::Reading;
use crate::details::h266::H266SequenceParameterSetFields;
use crate::details::h266::constants::{
  EXTENSION_RESERVED_BITS, PAIR_BITS, PROFILE_BITS, SET_IDENTIFIER_BITS, SUB_PROFILE_BITS,
};
use crate::details::h266::layout::sequence_items;
use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::constants::BYTE_BITS;
use crate::details::parameter_sets::layout::fewest_bits;

/// A sequence parameter set's fields as the parser keeps them.
pub(crate) type Sequence = H266SequenceParameterSetFields;

/// The reading of a sequence parameter set.
pub(super) type SequenceReading<'reading, 'bytes> = Reading<'reading, 'bytes, Sequence>;

/// The fewest bits that the fields of `fields` not read take.
fn fewest(fields: &Sequence) -> u64 {
  fewest_bits(|visit| sequence_items(fields, visit))
}

/// The identifier of a set in `width` bits, kept where `slot` puts it.
pub(super) fn identifier<Fields>(
  reading: &mut Reading<'_, '_, Fields>,
  width: u32,
  slot: fn(&mut Fields) -> &mut Option<Decimal<u32>>,
) -> Result<u32, Halt> {
  let value = reading.rbsp.bits(width)?;
  *slot(reading.fields) = Some(Decimal(value));
  reading.room().map(|()| value)
}

/// Reads the bits to the end of the byte, which the syntax writes as 0.
pub(super) fn align(rbsp: &mut Rbsp<'_>) -> Result<(), Halt> {
  let width = rbsp.unaligned();
  if rbsp.bits::<u8>(width)? == 0 {
    Ok(())
  } else {
    Err(Halt::Malformed)
  }
}

/// Reads the fields of a sequence parameter set's payload into `fields`.
pub(super) fn sequence(rbsp: &mut Rbsp<'_>, fields: &mut Sequence) -> Result<(), Halt> {
  let mut reading = Reading {
    rbsp,
    fields,
    fewest: &fewest,
  };
  // sps_seq_parameter_set_id, then sps_video_parameter_set_id
  identifier(&mut reading, SET_IDENTIFIER_BITS, |fields| {
    &mut fields.sequence_parameter_set_identifier
  })?;
  let video = identifier(&mut reading, SET_IDENTIFIER_BITS, |fields| {
    &mut fields.video_parameter_set_identifier
  })?;
  // sps_max_sublayers_minus1
  let sublayers = reading.sublayers(|fields| &mut fields.maximum_sublayers_minus_one)?;
  let format = reading.bits(PAIR_BITS, |fields| &mut fields.chroma_format_indication)?; // sps_chroma_format_idc
  // sps_log2_ctu_size_minus5
  let tree: u8 = reading.bits(PAIR_BITS, |fields| &mut fields.log2_coding_tree_unit_size_minus_five)?;
  // sps_ptl_dpb_hrd_params_present_flag
  let own = reading.flag(|fields| &mut fields.profile_and_buffer_parameters_present_flag)?;
  if own {
    profile_tier_level(&mut reading, sublayers)?;
  }
  reading.rbsp.flag()?; // sps_gdr_enabled_flag
  // sps_ref_pic_resampling_enabled_flag, then sps_res_change_in_clvs_allowed_flag
  if reading.flag(|fields| &mut fields.reference_picture_resampling_enabled_flag)? {
    reading.flag(|fields| &mut fields.resolution_change_allowed_flag)?;
  }
  let tree = u32::from(tree).saturating_add(SMALLEST_TREE_BITS);
  pictures(&mut reading, tree)?;
  reading.unsigned(|fields| &mut fields.bit_depth_minus_eight)?; // sps_bitdepth_minus8
  let skipped = tools(
    reading.rbsp,
    &Coding {
      format,
      tree,
      layered: video > 0,
      buffers: own.then_some(sublayers),
    },
  )?;
  if own {
    timing(&mut reading, sublayers)?;
  }
  reading.flag(|fields| &mut fields.field_sequence_flag)?; // sps_field_seq_flag
  // sps_vui_parameters_present_flag
  if reading.flag(|fields| &mut fields.video_usability_information_present_flag)? {
    usability(&mut reading)?;
  }
  extensions(&mut reading, skipped)
}

/// Reads `profile_tier_level( 1, sublayers )` (section 7.3.3.1), past the general constraints, the levels of the
/// sublayers and the sub-profiles.
fn profile_tier_level(reading: &mut SequenceReading<'_, '_>, sublayers: u8) -> Result<(), Halt> {
  reading.bits(PROFILE_BITS, |fields| &mut fields.profile_indication)?; // general_profile_idc
  reading.flag(|fields| &mut fields.tier_flag)?; // general_tier_flag
  reading.bits(BYTE_BITS, |fields| &mut fields.level_indication)?; // general_level_idc
  reading.flag(|fields| &mut fields.frame_only_constraint_flag)?; // ptl_frame_only_constraint_flag
  reading.flag(|fields| &mut fields.multilayer_enabled_flag)?; // ptl_multilayer_enabled_flag
  // gci_present_flag
  if reading.flag(|fields| &mut fields.general_constraints_present_flag)? {
    // gci_intra_only_constraint_flag to gci_no_virtual_boundaries_constraint_flag
    reading.rbsp.bits::<u64>(CONSTRAINT_HALF_BITS)?;
    reading
      .rbsp
      .bits::<u64>(CONSTRAINT_BITS.saturating_sub(CONSTRAINT_HALF_BITS))?;
    let additional: u32 = reading.rbsp.bits(ADDITIONAL_COUNT_BITS)?; // gci_num_additional_bits
    for _ in 0..additional {
      // gci_all_rap_pictures_constraint_flag to gci_no_reverse_last_sig_coeff_constraint_flag, gci_reserved_bit[ i ]
      reading.rbsp.flag()?;
    }
  }
  align(reading.rbsp)?; // gci_alignment_zero_bit
  if sublayers > 0 {
    let mut levels = 0_u8;
    for layer in (0..sublayers).rev() {
      // ptl_sublayer_level_present_flag[ i ]
      if reading.rbsp.flag()? {
        levels |= 1_u8.wrapping_shl(u32::from(layer));
      }
    }
    reading.fields.sublayer_level_present_flags = Some(levels);
    reading.room()?;
    // ptl_reserved_zero_bit, which decoders ignore
    let reserved = reading.rbsp.unaligned();
    reading.rbsp.bits::<u8>(reserved)?;
    for _ in 0..levels.count_ones() {
      reading.rbsp.bits::<u8>(BYTE_BITS)?; // sublayer_level_idc[ i ]
    }
  }
  // ptl_num_sub_profiles
  let profiles = reading.bits::<u8>(BYTE_BITS, |fields| &mut fields.number_of_sub_profiles)?;
  for _ in 0..profiles {
    reading.rbsp.bits::<u32>(SUB_PROFILE_BITS)?; // general_sub_profile_idc[ i ]
  }
  Ok(())
}

/// The size of the pictures, their conformance window and their subpictures, of coding tree units of 2 to the `tree`
/// luma samples.
fn pictures(reading: &mut SequenceReading<'_, '_>, tree: u32) -> Result<(), Halt> {
  // sps_pic_width_max_in_luma_samples, then sps_pic_height_max_in_luma_samples
  let width = reading.unsigned(|fields| &mut fields.maximum_picture_width_in_luma_samples)?;
  let height = reading.unsigned(|fields| &mut fields.maximum_picture_height_in_luma_samples)?;
  // sps_conformance_window_flag
  if reading.flag(|fields| &mut fields.conformance_window_flag)? {
    reading.unsigned(|fields| &mut fields.conformance_window_left_offset)?; // sps_conf_win_left_offset
    reading.unsigned(|fields| &mut fields.conformance_window_right_offset)?; // sps_conf_win_right_offset
    reading.unsigned(|fields| &mut fields.conformance_window_top_offset)?; // sps_conf_win_top_offset
    reading.unsigned(|fields| &mut fields.conformance_window_bottom_offset)?; // sps_conf_win_bottom_offset
  }
  // sps_subpic_info_present_flag
  if reading.flag(|fields| &mut fields.subpicture_information_present_flag)? {
    let count = reading.unsigned(|fields| &mut fields.number_of_subpictures_minus_one)?; // sps_num_subpics_minus1
    subpictures(reading.rbsp, count, [place_bits(width, tree), place_bits(height, tree)])?;
  }
  Ok(())
}

/// The bits of a place of a subpicture along an axis of `size` luma samples, `Ceil( Log2( tmpWidthVal ) )`, of coding
/// tree units of 2 to the `tree` luma samples; none where one unit covers the axis, whose places are not read
/// (section 7.4.3.4).
fn place_bits(size: u32, tree: u32) -> u32 {
  let samples = 1_u32.checked_shl(tree).unwrap_or(u32::MAX);
  let units = size.div_ceil(samples);
  units.checked_next_power_of_two().map_or(u32::BITS, u32::trailing_zeros)
}

/// Reads past the places and the identifiers of `count` + 1 subpictures, whose places take `places` bits along each
/// axis. A subpicture that takes no bit ends the loop, since none after it takes any.
fn subpictures(rbsp: &mut Rbsp<'_>, count: u32, places: [u32; PICTURE_AXES]) -> Result<(), Halt> {
  if count > 0 {
    let independent = rbsp.flag()?; // sps_independent_subpics_flag
    let same = rbsp.flag()?; // sps_subpic_same_size_flag
    let flags = if independent { 0 } else { SUBPICTURE_FLAGS };
    let stated = places.iter().any(|&bits| bits > 0);
    for index in 0..=count {
      if index == 0 || !same {
        // sps_subpic_ctu_top_left_x[ i ] and _y[ i ], then sps_subpic_width_minus1[ i ] and _height_minus1[ i ]
        let corner = if index > 0 { &places[..] } else { &[] };
        let extent = if index < count { &places[..] } else { &[] };
        for &bits in corner.iter().chain(extent) {
          rbsp.bits::<u32>(bits)?;
        }
      } else if independent {
        break;
      }
      // sps_subpic_treated_as_pic_flag[ i ], then sps_loop_filter_across_subpic_enabled_flag[ i ]
      rbsp.bits::<u8>(flags)?;
      if independent && !stated {
        break;
      }
    }
  }
  let width = within(rbsp.unsigned()?, LARGEST_SUBPICTURE_IDENTIFIER_BITS_MINUS_ONE)?; // sps_subpic_id_len_minus1
  // sps_subpic_id_mapping_explicitly_signalled_flag, then sps_subpic_id_mapping_present_flag
  if rbsp.flag()? && rbsp.flag()? {
    for _ in 0..=count {
      rbsp.bits::<u32>(width.saturating_add(1))?; // sps_subpic_id[ i ]
    }
  }
  Ok(())
}

/// The flags of the extensions, then the range extension, whose flag of the residual coding stands beside the transform
/// skip `skipped` alone (section 7.3.2.22), and the end of the set where no extension that is not read follows.
fn extensions(reading: &mut SequenceReading<'_, '_>, skipped: bool) -> Result<(), Halt> {
  // sps_extension_flag
  if !reading.flag(|fields| &mut fields.extension_flag)? {
    return reading.rbsp.trailing();
  }
  let range = reading.flag(|fields| &mut fields.range_extension_flag)?; // sps_range_extension_flag
  // sps_extension_7bits
  let reserved = reading.bits(EXTENSION_RESERVED_BITS, |fields| &mut fields.extension_reserved_bits)?;
  if range {
    // sps_extended_precision_flag to sps_reverse_last_sig_coeff_enabled_flag
    for _ in 0..RANGE_EXTENSION_FLAGS.saturating_add(u32::from(skipped)) {
      reading.rbsp.flag()?;
    }
  }
  if reserved != 0 {
    reading.rbsp.deferred()
  } else {
    reading.rbsp.trailing()
  }
}
