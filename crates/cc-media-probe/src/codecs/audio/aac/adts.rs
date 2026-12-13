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

//! ISO/IEC 13818-7 description section 2 and US 7,039,850 B2 columns 4 and 5.
//! The last field is the CRC before the first block. The container owns the frame payload.

use super::super::{bits::Bits, record::Stop};
use super::constants::{LENGTH_HEAD_BITS, LENGTH_TAIL_BITS};
use crate::details::aac::AacValues;
use crate::utilities::mpeg_audio::constants::{
  ADTS_BLOCKS_BITS, ADTS_CHANNEL_BITS, ADTS_FULLNESS_BITS, ADTS_LAYER_BITS, ADTS_LENGTH_BITS, ADTS_PROFILE_BITS,
  ADTS_RATE_BITS, ADTS_SYNCHRONIZATION_BITS,
};
use crate::utilities::mpeg_audio::least_adts_length;

pub(super) fn read(values: &mut AacValues, bits: &mut Bits<'_>) -> Result<(), Stop> {
  bits.synchronize(ADTS_SYNCHRONIZATION_BITS)?; // syncword
  values.mpeg_version = Some(bits.read(1)?); // ID
  values.layer = Some(bits.read(ADTS_LAYER_BITS)?); // layer
  let unprotected = bits.flag()?; // protection_absent
  values.protection_absent = Some(unprotected);
  values.profile_object_type = Some(bits.read(ADTS_PROFILE_BITS)?); // profile_ObjectType
  values.sampling_frequency_index = Some(bits.read(ADTS_RATE_BITS)?); // sampling_frequency_index
  values.private_bit = Some(bits.flag()?); // private_bit
  values.channel_configuration = Some(bits.read(ADTS_CHANNEL_BITS)?); // channel_configuration
  values.original_copy = Some(bits.flag()?); // original_copy
  values.home = Some(bits.flag()?); // home
  values.copyright_identification_bit = Some(bits.flag()?); // copyright_identification_bit
  values.copyright_identification_start = Some(bits.flag()?); // copyright_identification_start
  let minimum = least_adts_length(u32::from(unprotected), 0);
  // The first two bits are already in byte four. Only a protected frame with
  // both bits clear can be too short on the evidence of byte five alone.
  let high: u16 = bits.read(LENGTH_HEAD_BITS)?; // frame_length
  let length = if !unprotected && high == 0 {
    let middle: u16 = bits.read(u8::BITS)?; // frame_length
    if middle == 0 {
      return Err(Stop::Malformed);
    }
    let tail: u16 = bits.read(LENGTH_TAIL_BITS)?; // frame_length
    (middle << LENGTH_TAIL_BITS) | tail
  } else {
    let remaining = ADTS_LENGTH_BITS - LENGTH_HEAD_BITS;
    let low: u16 = bits.read(remaining)?; // frame_length
    (high << remaining) | low
  };
  values.frame_length = Some(length);
  if usize::from(length) < minimum {
    return Err(Stop::Malformed);
  }
  values.buffer_fullness = Some(bits.read(ADTS_FULLNESS_BITS)?); // adts_buffer_fullness
  let blocks: u8 = bits.read(ADTS_BLOCKS_BITS)?; // number_of_raw_data_blocks_in_frame
  values.raw_data_blocks_minus_one = Some(blocks);
  if unprotected {
    return Ok(());
  }
  if usize::from(length) < least_adts_length(0, u32::from(blocks)) {
    return Err(Stop::Malformed);
  }
  // adts_header_error_check(). The first block has no position word.
  for position in [
    &mut values.second_block_position,
    &mut values.third_block_position,
    &mut values.fourth_block_position,
  ]
  .into_iter()
  .take(usize::from(blocks))
  {
    *position = Some(bits.read(u16::BITS)?); // raw_data_block_position(i)
  }
  values.crc_check = Some(bits.read(u16::BITS)?); // crc_check
  Ok(())
}

#[cfg(test)]
mod tests {
  use crate::Limits;
  use crate::codecs::audio::aac::{AacHeader, Format::Adts};
  use crate::codecs::audio::record::Fields;
  use crate::codecs::audio::tests::{assemble, fixture, read};
  use crate::codecs::{Assembled, AudioHeader, Framing};
  use crate::details::CodecDetails;

  #[test]
  fn unprotected_length_waits_for_byte_six() {
    let bytes = fixture("aac/adts");
    let (prefix, tail) = bytes.split_at(4);
    let limits = Limits::new().with_work_units(11);
    for mode in [Framing::Packet, Framing::Stream] {
      let expected = assemble::<AacHeader>(Adts, mode, &bytes, &[prefix, tail], &limits);
      assert!(matches!(expected.0, Assembled::PartiallyParsedByDesign(())));
      let pieces = [prefix, &tail[..1], &tail[1..]];
      assert_eq!(assemble::<AacHeader>(Adts, mode, &bytes, &pieces, &limits), expected);
    }
  }

  #[test]
  fn large_protected_lengths_skip_the_byte_five_check() {
    for high in 1..=3 {
      let bytes = [0xff, 0xf0, 0x50, 0x80 | high, 0, 0x1f, 0xfc, 0, 0];
      let parts = [&bytes[..4], &bytes[4..5], &bytes[5..]];
      let limits = Limits::new().with_work_units(13);
      for mode in [Framing::Packet, Framing::Stream] {
        let expected = assemble::<AacHeader>(Adts, mode, &bytes, &[parts[0], &bytes[4..]], &limits);
        assert!(matches!(expected.0, Assembled::PartiallyParsedByDesign(())));
        assert_eq!(expected.1.values.frame_length, Some(u16::from(high) << 11));
        assert_eq!(assemble::<AacHeader>(Adts, mode, &bytes, &parts, &limits), expected);
      }
    }
  }

  #[test]
  fn impossible_protected_lengths_stop_after_five_bytes() {
    let bytes = [0xff, 0xf0, 0x50, 0x80, 0x00, 0xff, 0xfc];
    for end in 5..=bytes.len() {
      let input = &bytes[..end];
      let (ending, mapped) = read::<AacHeader>(Adts, input);
      assert_eq!(ending, Assembled::Malformed);
      assert_eq!(mapped.audio, AudioHeader::default());
      let CodecDetails::Aac(fields) = mapped.details else {
        panic!()
      };
      assert_eq!(fields.copyright_identification_start(), Some(false));
      assert_eq!(fields.frame_length(), None);
      for mode in [Framing::Stream, Framing::Packet] {
        let limits = Limits::new().with_header_bytes_per_stream(u64::try_from(AacHeader::CHARGE + 5).unwrap());
        for split in 0..=end {
          let pieces = [&input[..split], &input[split..]];
          let (actual, header) = assemble::<AacHeader>(Adts, mode, input, &pieces, &limits);
          assert_eq!(actual, ending);
          assert_eq!(header.values.frame_length, None);
        }
        let tight = limits.with_work_units(5);
        assert_eq!(assemble::<AacHeader>(Adts, mode, input, &[input], &tight).0, ending);
      }
    }
    let mut possible = bytes;
    possible[1] = 0xf1;
    assert!(matches!(
      read::<AacHeader>(Adts, &possible[..5]).0,
      Assembled::Ended { .. }
    ));
    assert!(matches!(
      read::<AacHeader>(Adts, &possible).0,
      Assembled::PartiallyParsedByDesign(())
    ));
  }
}
