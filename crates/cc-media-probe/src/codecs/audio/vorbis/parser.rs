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

//! Vorbis I sections 4.2.1, 4.2.2 and 4.3.9. The record starts at the first field of the codec header.

use super::constants::{CONTINUATION_SIZE, EXPONENT_BITS, SIGNATURE};
use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::vorbis::VorbisValues;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct VorbisHeader {
  pub(super) values: VorbisValues,
}

impl Fields for VorbisHeader {
  type Format = ();
  const CHARGE: usize = CONTINUATION_SIZE;

  fn read(&mut self, (): (), record: &mut Record<'_>) -> Result<(), Stop> {
    record.require(SIGNATURE)?; // packet_type and vorbis
    let reader = &mut record.reader;
    let values = &mut self.values;
    let version = reader.little_endian()?;
    values.version = Some(version); // vorbis_version
    if version != 0 {
      return Err(Stop::Version);
    }
    values.audio_channels = Some(reader.byte()?); // audio_channels
    values.audio_sample_rate = Some(reader.little_endian()?); // audio_sample_rate
    values.bit_rate_maximum = Some(reader.little_endian()?); // bitrate_maximum
    values.bit_rate_nominal = Some(reader.little_endian()?); // bitrate_nominal
    values.bit_rate_minimum = Some(reader.little_endian()?); // bitrate_minimum
    let sizes = reader.byte()?;
    values.block_size_zero = Some(sizes & crate::details::vorbis::constants::NIBBLE); // blocksize_0
    values.block_size_one = Some(sizes >> EXPONENT_BITS); // blocksize_1
    values.framing_flag = Some(reader.byte()? & 1 != 0); // framing_flag
    Ok(())
  }
}
