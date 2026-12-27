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

//! The streaminfo metadata block of RFC 9639 section 8.2, table 3, read field by field in its order, most significant
//! bit first, so that a block cut short keeps the fields before the cut, and states the bytes that its next field
//! needs, so that a call is due at each field's end and every delivery of the same bytes keeps the same fields, as
//! the review of plan Phase 4, task 1, asked.

use super::constants::{
  BITS_PER_SAMPLE_BITS, BLOCK_SIZE_BITS, CHANNELS_BITS, CHECKSUM_BITS, CHECKSUM_HALF_BITS, FRAME_SIZE_BITS,
  SAMPLE_RATE_BITS, STREAMINFO_LENGTH, TOTAL_SAMPLES_BITS,
};
use crate::details::{FlacValues, MD5_CHECKSUM_LENGTH};
use crate::utilities::{BitReader, MostSignificantFirst, ReadError};

/// Reads the streaminfo's fields from `body`, the block after its header, into `values`, each as far as the bytes
/// reach: a field that runs past them stops the reading, and the fields before it stay read. Gives the bytes of
/// `body` that the next field needs, the whole block's once every field is read.
pub(super) fn read_stream_information(body: &[u8], values: &mut FlacValues) -> usize {
  let mut reader = BitReader::most_significant_first(body);
  match read_fields(&mut reader, values) {
    Err(ReadError::Short { needed }) => needed,
    Ok(()) | Err(ReadError::Invalid) => STREAMINFO_LENGTH,
  }
}

/// Reads each field in its order until one runs past the bytes.
fn read_fields(reader: &mut BitReader<'_, MostSignificantFirst>, values: &mut FlacValues) -> Result<(), ReadError> {
  // minimum block size, u(16) (RFC 9639 section 8.2, table 3)
  values.minimum_block_size = u16::try_from(reader.bits(BLOCK_SIZE_BITS)?).ok();
  // maximum block size, u(16)
  values.maximum_block_size = u16::try_from(reader.bits(BLOCK_SIZE_BITS)?).ok();
  // minimum frame size, u(24)
  values.minimum_frame_size = u32::try_from(reader.bits(FRAME_SIZE_BITS)?).ok();
  // maximum frame size, u(24)
  values.maximum_frame_size = u32::try_from(reader.bits(FRAME_SIZE_BITS)?).ok();
  // sample rate, u(20)
  values.sample_rate = u32::try_from(reader.bits(SAMPLE_RATE_BITS)?).ok();
  // (number of channels)-1, u(3)
  values.number_of_channels_minus_one = u8::try_from(reader.bits(CHANNELS_BITS)?).ok();
  // (bits per sample)-1, u(5)
  values.bits_per_sample_minus_one = u8::try_from(reader.bits(BITS_PER_SAMPLE_BITS)?).ok();
  // total number of interchannel samples, u(36)
  values.total_interchannel_samples = Some(reader.bits(TOTAL_SAMPLES_BITS)?);
  // MD5 checksum of the unencoded audio data, u(128): one field, read in two halves of 64 bits once both are there
  reader.clone().skip(CHECKSUM_BITS)?;
  let first = reader.bits(CHECKSUM_HALF_BITS)?.to_be_bytes();
  let second = reader.bits(CHECKSUM_HALF_BITS)?.to_be_bytes();
  let mut checksum = [0; MD5_CHECKSUM_LENGTH];
  for (slot, byte) in checksum.iter_mut().zip(first.into_iter().chain(second)) {
    *slot = byte;
  }
  values.md5_checksum = Some(checksum);
  Ok(())
}
