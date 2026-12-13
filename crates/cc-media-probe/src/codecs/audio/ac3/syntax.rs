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

//! ETSI TS 102 366 sections 4.3.1 and 4.3.2 and annex D section D.1.2: a syncframe's synchronization, the bits before
//! `bsid` that it gives the syntax of, and AC-3's bit stream information. Each field is kept as it completes; the
//! fields that the details do not keep are passed over (the maintainer's choice at plan Phase 4, task 5).

use super::super::bits::Bits;
use super::super::record::Stop;
use super::constants::{ADDITIONAL_LENGTH_BITS, BYTE_FIELD_BITS, MIDDLE_BYTES, PRODUCTION_BITS, TIMECODE_BITS};
use crate::details::ac3::constants::{AUDIO_CODING_MODE_BITS, BIT_STREAM_MODE_BITS, DIALOGUE_NORMALIZATION_BITS};
use crate::details::ac3::mix_level_bits;
use crate::details::enhanced_ac3::EnhancedAc3SubstreamValues;
use crate::details::enhanced_ac3::constants::BLOCK_COUNT_CODE_BITS;
use crate::utilities::ac3::constants::{
  AC3_BSID_BITS, AC3_CODE_BITS, AC3_RATE_BITS, AC3_SYNCHRONIZATION, AC3_SYNCHRONIZATION_BITS, CRC_BITS,
  ENHANCED_SIZE_BITS, LARGEST_AC3_BSID, LARGEST_ENHANCED_BSID, STREAM_TYPE_BITS, SUBSTREAM_BITS,
};
use crate::utilities::{BitReader, MostSignificantFirst};

/// The syntax that `bsid` gives a syncframe (sections 4.4.2.1 and E.1.3.1.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Syntax {
  /// AC-3, `bsid` 0 to 10.
  Ac3,
  /// E-AC-3, `bsid` 11 to 16.
  Enhanced,
  /// A version that this version does not read, `bsid` above 16.
  Future,
}

/// The `syncword`, then the three bytes before `bsid`, which are AC-3's `crc1`, `fscod` and `frmsizecod` or E-AC-3's
/// `strmtyp` to `lfeon`, kept only once `bsid` shows which (sections 4.3.1 and E.1.2.2).
pub(super) fn start(bits: &mut Bits<'_>, substream: &mut EnhancedAc3SubstreamValues) -> Result<Syntax, Stop> {
  bits.expect(AC3_SYNCHRONIZATION_BITS, AC3_SYNCHRONIZATION)?; // syncword
  let mut middle = [0_u8; MIDDLE_BYTES];
  for byte in &mut middle {
    *byte = bits.read(u8::BITS)?;
  }
  let bsid: u8 = bits.read(AC3_BSID_BITS)?; // bsid
  let mut fields = BitReader::most_significant_first(&middle);
  substream.bit_stream_identification = Some(bsid);
  let syntax = match u32::from(bsid) {
    identification if identification <= LARGEST_AC3_BSID => Syntax::Ac3,
    identification if identification <= LARGEST_ENHANCED_BSID => Syntax::Enhanced,
    _ => Syntax::Future,
  };
  match syntax {
    Syntax::Ac3 => {
      field::<u16>(&mut fields, CRC_BITS)?; // crc1
      substream.sample_rate_code = Some(field(&mut fields, AC3_RATE_BITS)?); // fscod
      substream.frame_size_code = Some(field(&mut fields, AC3_CODE_BITS)?); // frmsizecod
    }
    Syntax::Enhanced => {
      substream.stream_type = Some(field(&mut fields, STREAM_TYPE_BITS)?); // strmtyp
      substream.substream_identifier = Some(field(&mut fields, SUBSTREAM_BITS)?); // substreamid
      substream.frame_size = Some(field(&mut fields, ENHANCED_SIZE_BITS)?); // frmsiz
      substream.sample_rate_code = Some(field(&mut fields, AC3_RATE_BITS)?); // fscod
      substream.block_count_code = Some(field(&mut fields, BLOCK_COUNT_CODE_BITS)?); // numblkscod
      substream.audio_coding_mode = Some(field(&mut fields, AUDIO_CODING_MODE_BITS)?); // acmod
      substream.low_frequency_effects = Some(field::<u8>(&mut fields, 1)? == 1); // lfeon
    }
    Syntax::Future => {}
  }
  Ok(syntax)
}

/// A field of the three bytes before `bsid`, which hold it whole.
fn field<Value: TryFrom<u64>>(fields: &mut BitReader<'_, MostSignificantFirst>, width: u32) -> Result<Value, Stop> {
  let value = fields.bits(width).map_err(|_| Stop::Malformed)?;
  Value::try_from(value).map_err(|_| Stop::Malformed)
}

/// AC-3's `bsmod` (section 4.3.2), which ends the byte of `bsid`.
pub(super) fn service(bits: &mut Bits<'_>, substream: &mut EnhancedAc3SubstreamValues) -> Result<(), Stop> {
  substream.bit_stream_mode = Some(bits.read(BIT_STREAM_MODE_BITS)?); // bsmod
  Ok(())
}

/// AC-3's bit stream information after `bsmod` (section 4.3.2), whose 14-bit fields hold Annex D's in the same places
/// where `bsid` is 6 (annex D section D.1.2).
pub(super) fn information(bits: &mut Bits<'_>, substream: &mut EnhancedAc3SubstreamValues) -> Result<(), Stop> {
  let mode: u8 = bits.read(AUDIO_CODING_MODE_BITS)?; // acmod
  substream.audio_coding_mode = Some(mode);
  bits.skip(mix_level_bits(mode))?; // cmixlev, surmixlev, dsurmod
  substream.low_frequency_effects = Some(bits.flag()?); // lfeon
  substream.dialogue_normalization = Some(bits.read(DIALOGUE_NORMALIZATION_BITS)?); // dialnorm
  program(bits)?; // compre, langcode, audprodie
  if mode == 0 {
    substream.second_dialogue_normalization = Some(bits.read(DIALOGUE_NORMALIZATION_BITS)?); // dialnorm2
    program(bits)?; // compr2e, langcod2e, audprodi2e
  }
  bits.skip(1)?; // copyrightb
  bits.skip(1)?; // origbs
  bits.optional(TIMECODE_BITS)?; // timecod1e, or xbsi1e
  bits.optional(TIMECODE_BITS)?; // timecod2e, or xbsi2e
  additional(bits)
}

/// The compression, language and production fields of one program (section 4.3.2).
fn program(bits: &mut Bits<'_>) -> Result<(), Stop> {
  bits.optional(BYTE_FIELD_BITS)?; // compre, compr
  bits.optional(BYTE_FIELD_BITS)?; // langcode, langcod
  bits.optional(PRODUCTION_BITS) // audprodie, mixlevel, roomtyp
}

/// `addbsie`, then `addbsil` and its `addbsil` + 1 bytes (sections 4.3.2 and E.1.2.2).
pub(super) fn additional(bits: &mut Bits<'_>) -> Result<(), Stop> {
  if bits.flag()? {
    let length: u32 = bits.read(ADDITIONAL_LENGTH_BITS)?; // addbsil
    bits.skip(length.saturating_add(1).saturating_mul(u8::BITS))?; // addbsi
  }
  Ok(())
}
