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

//! ITU-T H.266, sections 7.3.2.4 and 7.3.2.21, and ITU-T H.274, section 7.2: the VUI of a sequence parameter set, each
//! field kept as it is read, within the payload whose size the set states before it: one shorter than its fields is
//! malformed at the first that shows it, whether or not the unit's end is known (`details::h266::usability`). A payload
//! longer than its fields holds an extension after them, which is not read, and ends with
//! `vui_payload_bit_equal_to_one` in its last byte, so that one whose last byte ends in bits of 0 alone after the fields
//! is malformed.

use super::sequence::{SequenceReading, align};
use super::tools::within;
use crate::codecs::video::parameter_sets::rbsp::{Halt, Rbsp};
use crate::details::h266::constants::LARGEST_USABILITY_BYTES_MINUS_ONE;
use crate::details::parameter_sets::constants::{BYTE_BITS, EXTENDED_SAMPLE_ASPECT_RATIO, SAMPLE_ASPECT_RATIO_BITS};

/// Reads the VUI behind `sps_vui_parameters_present_flag`.
pub(super) fn usability(reading: &mut SequenceReading<'_, '_>) -> Result<(), Halt> {
  // sps_vui_payload_size_minus1
  let size = reading.unsigned(|fields| &mut fields.video_usability_information_payload_size_minus_one)?;
  let size = within(size, LARGEST_USABILITY_BYTES_MINUS_ONE)?.saturating_add(1);
  align(reading.rbsp)?; // sps_vui_alignment_zero_bit
  let end = reading
    .rbsp
    .position()
    .saturating_add(u64::from(size).saturating_mul(u64::from(u8::BITS)));
  parameters(reading)?;
  extension(reading.rbsp, end)
}

/// Reads `vui_parameters( payloadSize )` (ITU-T H.274, section 7.2).
fn parameters(reading: &mut SequenceReading<'_, '_>) -> Result<(), Halt> {
  let progressive = reading.flag(|fields| &mut fields.progressive_source_flag)?; // vui_progressive_source_flag
  let interlaced = reading.flag(|fields| &mut fields.interlaced_source_flag)?; // vui_interlaced_source_flag
  reading.flag(|fields| &mut fields.non_packed_constraint_flag)?; // vui_non_packed_constraint_flag
  reading.flag(|fields| &mut fields.non_projected_constraint_flag)?; // vui_non_projected_constraint_flag
  // vui_aspect_ratio_info_present_flag
  if reading.flag(|fields| &mut fields.aspect_ratio_information_present_flag)? {
    reading.flag(|fields| &mut fields.aspect_ratio_constant_flag)?; // vui_aspect_ratio_constant_flag
    // vui_aspect_ratio_idc
    if reading.bits(BYTE_BITS, |fields| &mut fields.aspect_ratio_indication)? == EXTENDED_SAMPLE_ASPECT_RATIO {
      reading.bits(SAMPLE_ASPECT_RATIO_BITS, |fields| &mut fields.sample_aspect_ratio_width)?; // vui_sar_width
      reading.bits(SAMPLE_ASPECT_RATIO_BITS, |fields| {
        &mut fields.sample_aspect_ratio_height
      })?; // vui_sar_height
    }
  }
  // vui_overscan_info_present_flag, then vui_overscan_appropriate_flag
  if reading.flag(|fields| &mut fields.overscan_information_present_flag)? {
    reading.flag(|fields| &mut fields.overscan_appropriate_flag)?;
  }
  // vui_colour_description_present_flag
  if reading.flag(|fields| &mut fields.color_description_present_flag)? {
    reading.bits(BYTE_BITS, |fields| &mut fields.color_primaries)?; // vui_colour_primaries
    reading.bits(BYTE_BITS, |fields| &mut fields.transfer_characteristics)?; // vui_transfer_characteristics
    reading.bits(BYTE_BITS, |fields| &mut fields.matrix_coefficients)?; // vui_matrix_coeffs
    reading.flag(|fields| &mut fields.video_full_range_flag)?; // vui_full_range_flag
  }
  // vui_chroma_loc_info_present_flag
  if reading.flag(|fields| &mut fields.chroma_location_information_present_flag)? {
    if progressive && !interlaced {
      reading.unsigned(|fields| &mut fields.chroma_sample_location_type_frame)?; // vui_chroma_sample_loc_type_frame
    } else {
      // vui_chroma_sample_loc_type_top_field, then vui_chroma_sample_loc_type_bottom_field
      reading.unsigned(|fields| &mut fields.chroma_sample_location_type_top_field)?;
      reading.unsigned(|fields| &mut fields.chroma_sample_location_type_bottom_field)?;
    }
  }
  Ok(())
}

/// Reads past the rest of a payload that ends at the bit `end`, which its fields do not pass: none where they fill it,
/// and otherwise `vui_reserved_payload_extension_data`, `vui_payload_bit_equal_to_one` and the zero bits of its byte.
fn extension(rbsp: &mut Rbsp<'_>, end: u64) -> Result<(), Halt> {
  if rbsp.position() >= end {
    return Ok(());
  }
  // The bits to the end of the byte, then whole bytes, of which the last holds the bit of 1.
  let mut last = rbsp.bits::<u8>(rbsp.unaligned())?;
  while rbsp.position() < end {
    last = rbsp.bits(BYTE_BITS)?;
  }
  if last == 0 { Err(Halt::Malformed) } else { Ok(()) }
}
