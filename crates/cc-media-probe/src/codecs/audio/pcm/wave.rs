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

//! WAVEFORMATEX and WAVEFORMATEXTENSIBLE, Members. The common fields precede the subformat
//! decision, so an enclosing reader can also use them for compressed formats.

use super::PcmHeader;
use super::constants::INTEGER;
use crate::codecs::reading::{Record, Stop};
use crate::details::pcm::constants::{EXTENSIBLE, EXTENSION};

pub(super) fn read(header: &mut PcmHeader, record: &mut Record<'_>) -> Result<(), Stop> {
  let values = &mut header.values;
  let reader = &mut record.reader;
  let tag = reader.little_endian()?; // wFormatTag
  values.format_tag = Some(tag);
  values.channels = Some(reader.little_endian()?); // nChannels
  values.samples_per_second = Some(reader.little_endian()?); // nSamplesPerSec
  values.average_bytes_per_second = Some(reader.little_endian()?); // nAvgBytesPerSec
  values.block_alignment = Some(reader.little_endian()?); // nBlockAlign
  values.bits_per_sample = Some(reader.little_endian()?); // wBitsPerSample
  // The original PCM format ends here. WAVEFORMATEX ignores cbSize for this tag alone.
  if tag == INTEGER {
    return Ok(());
  }
  let length = record.reader.little_endian()?; // cbSize
  values.extra_size = Some(length);
  let start = record.reader.position();
  if tag == EXTENSIBLE {
    if length < EXTENSION {
      return Err(Stop::Malformed);
    }
    values.samples = Some(record.reader.little_endian()?); // Samples
    values.channel_mask = Some(record.reader.little_endian()?); // dwChannelMask
    values.subformat = Some(record.reader.array()?); // SubFormat
  }
  header.span = record.span_from(start, usize::from(length))?;
  Ok(())
}

/// WAVEFORMATEX, Remarks. A PCM format may omit cbSize or store an ignored value.
pub(super) fn integer_suffix(header: &mut PcmHeader, record: &mut Record<'_>) -> Result<(), Stop> {
  if record.has_more()? {
    header.values.extra_size = Some(record.reader.little_endian()?); // cbSize
  }
  Ok(())
}
