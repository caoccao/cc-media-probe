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

//! The committed description of ISO/IEC 14496-15, section 3: the `HEVCDecoderConfigurationRecord`, its fixed fields,
//! then its arrays, each a header of three bytes and its NAL units, each behind its 16-bit length and of the type that
//! its array states (ITU-T H.265, sections 7.3.1.2 and 7.4.2.2), which `parameter_sets::record` reads as it reads an
//! AVC record's. A `configurationVersion` other than 1 stops the reader at once. The record's end is known, so a length
//! or a field that runs past it is malformed where it is read, and so is a count or a length that leaves fewer bytes
//! than what must come after it takes at its fewest, as soon as a byte of it shows so. A unit takes its header alone at
//! its fewest until its header shows its layer, since a multilayer set follows a shorter syntax (section F.7.3.2.2.1)
//! and nothing after a `nuh_layer_id` of 63 is known; a parameter set of the base layer then takes the fewest bytes of
//! its syntax (the review of revision 247 of plan Phase 4, task 9), and a shorter one, once the record holds it and
//! what comes after it at its fewest, is malformed with its header's warning, as in H.264's samples, so that the
//! deliveries change neither (the review of revision 251). While the record's end is not known, the walk waits at an
//! array's header, at each byte of its count of units and at each unit for the bytes that the rest of the record takes
//! at its fewest; where a limit, or another end, comes before them, the last call reads on over the bytes held, so that
//! none of these waits hides a fault that they show (the reviews of revisions 252 and 253). The reserved bit of an
//! array warns once the array's first byte is read, whether or not its count of units stands (the review of revision
//! 252). The base layer's parameter sets are read whole, and a malformed one ends the walk with its fields kept; every
//! other unit is held whole and not read, a SEI NAL unit among them, which the mapping reads for its two messages, and
//! which the header does not need. The bytes after the last array are passed over and counted.

use super::constants::{ARRAY_BYTES, RECORD_FIXED_BYTES, UNIT_HEADER_BYTES, WORD_BYTES};
use super::parser::{H265Header, Stage};
use super::unit::{Kind, UnitHeader, header, unit_type};
use super::{picture, sequence, video};
use crate::codecs::reading::{Record, Stop};
use crate::codecs::video::parameter_sets::constants::RECORD_LENGTH_BYTES;
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp};
use crate::codecs::video::parameter_sets::record::{UnitWalk, claim, field, integer, low, remainder, version};
use crate::details::h265::H265ConfigurationArrayValues;
use crate::details::h265::constants::{
  CONSTRAINT_BITS, PAIR_BITS, PROFILE_BITS, RECORD_VERSION, SEGMENTATION_BITS, TRIPLE_BITS, UNIT_TYPE_BITS,
};

/// The `width` bits of `value` above its lowest `below` bits.
fn bits_above(value: u8, below: u32, width: u32) -> u8 {
  low(value.checked_shr(below).unwrap_or_default(), width)
}

/// The reserved bit of an array whose first byte is `first`, which is 0.
fn array_reserved(first: u8) -> bool {
  bits_above(first, UNIT_TYPE_BITS, 1) != 0
}

/// The header of an array of `bytes`, its three.
pub(super) fn array_header(bytes: u64) -> H265ConfigurationArrayValues {
  let [.., first, high, second] = bytes.to_be_bytes();
  H265ConfigurationArrayValues {
    array_completeness: bits_above(first, UNIT_TYPE_BITS.saturating_add(1), 1) != 0,
    reserved_zero_bit: array_reserved(first),
    network_abstraction_layer_unit_type: low(first, UNIT_TYPE_BITS),
    number_of_units: u16::from_be_bytes([high, second]),
  }
}

/// The fewest bytes of a NAL unit of `kind`: its header, then, of a parameter set of the base layer, the fewest bits
/// that its syntax takes with the stop bit.
fn fewest_unit(kind: Kind) -> usize {
  let bits = match kind {
    Kind::Video => video::fewest(&video::Video::default()),
    Kind::Sequence => sequence::fewest(&sequence::Sequence::default()),
    Kind::Picture => picture::fewest(&picture::Picture::default()),
    Kind::Supplemental | Kind::Other => return UNIT_HEADER_BYTES,
  };
  let payload = bits.saturating_add(1).div_ceil(u64::from(u8::BITS));
  usize::try_from(payload)
    .unwrap_or(usize::MAX)
    .saturating_add(UNIT_HEADER_BYTES)
}

/// The fewest bytes of `units` units, each a header behind its length, whatever its type and its layer, then of
/// `arrays` arrays without a unit.
fn fewest_after(units: usize, arrays: u8) -> usize {
  units
    .saturating_mul(UNIT_HEADER_BYTES.saturating_add(RECORD_LENGTH_BYTES))
    .saturating_add(usize::from(arrays).saturating_mul(ARRAY_BYTES))
}

/// The reading of a parameter set of `kind` from `payload`, whose fields the mapping reads again: malformed or not;
/// none for a unit of another kind.
fn read_set(kind: Kind, payload: &[u8]) -> Result<(), Halt> {
  let mut rbsp = Rbsp::new(payload, Ending::Whole);
  match kind {
    Kind::Video => video::video(&mut rbsp, &mut video::Video::default()),
    Kind::Sequence => sequence::sequence(&mut rbsp, &mut sequence::Sequence::default()),
    Kind::Picture => picture::picture(&mut rbsp, &mut picture::Picture::default()),
    Kind::Supplemental | Kind::Other => Ok(()),
  }
}

impl H265Header {
  /// The record's `configurationVersion`, which must be 1.
  pub(super) fn version(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    version(record, &mut self.record.configuration_version, RECORD_VERSION)
  }

  /// The record's fields, its arrays and its end.
  pub(super) fn record_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    loop {
      match self.stage {
        Stage::Fixed => self.fixed(record)?,
        Stage::Array => self.array(record)?,
        Stage::Count => self.count(record)?,
        Stage::Unit => self.unit(record)?,
        Stage::Remainder => {
          let (count, result) = remainder(record, &mut self.resume);
          let count = u64::try_from(count).unwrap_or(u64::MAX);
          self.unread_bytes = self.unread_bytes.saturating_add(count);
          result?;
          self.end(Stage::Done);
        }
        Stage::Start | Stage::Done | Stage::Stopped => return Ok(()),
      }
    }
  }

  /// The record's fixed fields after its version, `general_profile_space` to `numOfArrays`, those of one byte kept
  /// together as they are read. A known end before the last of them is malformed after the version, and while the end
  /// is not known the record waits for them there, so that no field after it is read that the end would show malformed.
  fn fixed(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let (fields, resume) = (&mut self.record, &mut self.resume);
    if fields.profile_space.is_none() {
      let rest = RECORD_FIXED_BYTES.saturating_sub(1);
      let (after, total) = (record.reader.clone(), record.position().saturating_add(rest));
      claim(record, after, 0, total)?;
      let profile = field(record, resume)?; // general_profile_space, general_tier_flag, general_profile_idc
      fields.profile_space = Some(bits_above(profile, PROFILE_BITS.saturating_add(1), PAIR_BITS));
      fields.tier_flag = Some(bits_above(profile, PROFILE_BITS, 1) != 0);
      fields.profile_indication = Some(low(profile, PROFILE_BITS));
    }
    if fields.profile_compatibility_flags.is_none() {
      let flags = integer(record, resume, size_of::<u32>())?; // general_profile_compatibility_flags
      fields.profile_compatibility_flags = u32::try_from(flags).ok();
    }
    if fields.constraint_indicator_flags.is_none() {
      let width = usize::try_from(CONSTRAINT_BITS.div_ceil(u8::BITS)).unwrap_or_default();
      fields.constraint_indicator_flags = Some(integer(record, resume, width)?); // general_constraint_indicator_flags
    }
    if fields.level_indication.is_none() {
      fields.level_indication = Some(field(record, resume)?); // general_level_idc
    }
    if fields.minimum_spatial_segmentation_indication.is_none() {
      let word = integer(record, resume, WORD_BYTES)?; // reserved, then min_spatial_segmentation_idc
      let [.., high, _] = word.to_be_bytes();
      let kept = SEGMENTATION_BITS.saturating_sub(u8::BITS);
      fields.reserved_before_minimum_spatial_segmentation = Some(high.checked_shr(kept).unwrap_or_default());
      let mask = 1_u64.wrapping_shl(SEGMENTATION_BITS).wrapping_sub(1);
      fields.minimum_spatial_segmentation_indication = u16::try_from(word & mask).ok();
    }
    if fields.parallelism_type.is_none() {
      let parallelism = field(record, resume)?; // reserved, then parallelismType
      fields.reserved_before_parallelism_type = Some(parallelism.wrapping_shr(PAIR_BITS));
      fields.parallelism_type = Some(low(parallelism, PAIR_BITS));
    }
    if fields.chroma_format.is_none() {
      let chroma = field(record, resume)?; // reserved, then chromaFormat
      fields.reserved_before_chroma_format = Some(chroma.wrapping_shr(PAIR_BITS));
      fields.chroma_format = Some(low(chroma, PAIR_BITS));
    }
    if fields.bit_depth_luma_minus_eight.is_none() {
      let luma = field(record, resume)?; // reserved, then bitDepthLumaMinus8
      fields.reserved_before_bit_depth_luma = Some(luma.wrapping_shr(TRIPLE_BITS));
      fields.bit_depth_luma_minus_eight = Some(low(luma, TRIPLE_BITS));
    }
    if fields.bit_depth_chroma_minus_eight.is_none() {
      let depth = field(record, resume)?; // reserved, then bitDepthChromaMinus8
      fields.reserved_before_bit_depth_chroma = Some(depth.wrapping_shr(TRIPLE_BITS));
      fields.bit_depth_chroma_minus_eight = Some(low(depth, TRIPLE_BITS));
    }
    if fields.average_frame_rate.is_none() {
      let rate = integer(record, resume, WORD_BYTES)?; // avgFrameRate
      fields.average_frame_rate = u16::try_from(rate).ok();
    }
    if fields.length_size_minus_one.is_none() {
      // constantFrameRate, numTemporalLayers, temporalIdNested, lengthSizeMinusOne
      let rates = field(record, resume)?;
      let nested = PAIR_BITS;
      let layers = nested.saturating_add(1);
      fields.constant_frame_rate = Some(bits_above(rates, layers.saturating_add(TRIPLE_BITS), PAIR_BITS));
      fields.number_of_temporal_layers = Some(bits_above(rates, layers, TRIPLE_BITS));
      fields.temporal_identifier_nested = Some(bits_above(rates, nested, 1) != 0);
      fields.length_size_minus_one = Some(low(rates, PAIR_BITS));
    }
    fields.number_of_arrays = Some(field(record, resume)?); // numOfArrays
    (self.stage, self.resume) = (Stage::Array, record.resume_offset());
    Ok(())
  }

  /// The arrays whose headers were not read whole.
  fn arrays_left(&self) -> u8 {
    self.record.number_of_arrays.unwrap_or(0).saturating_sub(self.arrays)
  }

  /// The header of the next array to its type, once the record holds it and the arrays after it at their fewest, or the
  /// end of the arrays.
  fn array(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    self.resume = record.resume_offset();
    let left = self.arrays_left();
    if left == 0 {
      self.stage = Stage::Remainder;
      return Ok(());
    }
    let (start, total) = (
      record.reader.clone(),
      record.position().saturating_add(fewest_after(0, left)),
    );
    claim(record, start, 0, total)?;
    let first = field(record, &mut self.resume)?; // array_completeness, reserved, NAL_unit_type
    self.array = (low(first, UNIT_TYPE_BITS), 0);
    self.reserved_array |= array_reserved(first);
    (self.stage, self.resume) = (Stage::Count, record.resume_offset());
    Ok(())
  }

  /// The array's count of units, which ends its header: each byte is read once the record holds the fewest bytes of the
  /// least count that the bytes before it allow, with the arrays after it, so that an array whose first byte of the
  /// count the end shows malformed is kept by no delivery.
  fn count(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let after = self.arrays_left().saturating_sub(1);
    // numNalus
    let units = self
      .begun
      .integer(record, &mut self.resume, WORD_BYTES, |record, end, units| {
        let place = record.reader.clone();
        claim(record, place, 0, end.saturating_add(fewest_after(units, after)))
      })?;
    self.array.1 = u16::try_from(units).unwrap_or(u16::MAX);
    self.arrays = self.arrays.saturating_add(1);
    (self.stage, self.resume) = (Stage::Unit, record.resume_offset());
    Ok(())
  }

  /// The next NAL unit of the array, behind its length and of the array's type, which its first byte shows, held whole
  /// once the record holds what comes after it at its fewest, and read where it is a parameter set of the base layer,
  /// of which one too short for its syntax keeps its header alone; or the end of the array.
  fn unit(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let (array_type, units) = self.array;
    if units == 0 {
      self.stage = Stage::Array;
      return Ok(());
    }
    let after = units.saturating_sub(1);
    let rest = fewest_after(usize::from(after), self.arrays_left());
    let judge = |bytes: &[u8]| -> Result<Option<UnitHeader>, Stop> {
      if bytes.first().is_none_or(|&first| unit_type(first) == array_type) {
        header(bytes).map_err(|_| Stop::Malformed)
      } else {
        Err(Stop::Malformed)
      }
    };
    let unit = self.unit_entry(record, (UNIT_HEADER_BYTES, rest), judge)?;
    let kind = unit.header.kind();
    if unit.length < fewest_unit(kind) {
      // What comes after the header decides its warning alone, which stands where nothing more comes.
      self.claim_unit(record, &unit, rest)?;
      self.short = Some(unit.header);
      return Err(Stop::Malformed);
    }
    let payload = self.held_payload(record, unit, rest)?;
    if read_set(kind, payload).is_err() {
      self.failed = true;
      return Err(Stop::Malformed);
    }
    self.units = self.units.saturating_add(1);
    (self.array, self.resume) = ((array_type, after), record.resume_offset());
    Ok(())
  }
}
