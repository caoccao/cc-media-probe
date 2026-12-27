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

//! ISO/IEC 11172-3 description section 2. Only the first 32 bits belong to the header.
//! Detection separately checks runs of complete frames, including their spacing.

use crate::codecs::reading::{Fields, Record, Stop};
use crate::details::mpeg_audio::MpegAudioValues;
use crate::utilities::mpeg_audio::constants::{
  LAYER_BITS, MODE_BITS, MPEG_AUDIO_SYNCHRONIZATION_BITS, RATE_BITS, SAMPLE_RATE_BITS, VERSION_BITS,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MpegAudioHeader {
  pub(super) values: MpegAudioValues,
}

impl Fields for MpegAudioHeader {
  type Format = ();
  const CHARGE: usize = super::constants::CHARGE;

  fn read(&mut self, (): (), record: &mut Record<'_>) -> Result<(), Stop> {
    let values = &mut self.values;
    let result = record.bits(crate::utilities::BitRemainder::default(), |bits| {
      bits.synchronize(MPEG_AUDIO_SYNCHRONIZATION_BITS)?; // Frame sync
      values.version = Some(bits.read(VERSION_BITS)?); // Version
      values.layer = Some(bits.read(LAYER_BITS)?); // Layer
      values.protection_absent = Some(bits.flag()?); // Protection bit
      values.bit_rate_index = Some(bits.read(RATE_BITS)?); // Bit rate index
      values.sampling_rate_index = Some(bits.read(SAMPLE_RATE_BITS)?); // Sampling rate index
      values.padding = Some(bits.flag()?); // Padding bit
      values.private_bit = Some(bits.flag()?); // Private bit
      values.channel_mode = Some(bits.read(MODE_BITS)?); // Channel mode
      values.mode_extension = Some(bits.read(MODE_BITS)?); // Mode extension
      values.copyright = Some(bits.flag()?); // Copyright
      values.original = Some(bits.flag()?); // Original
      values.emphasis = Some(bits.read(MODE_BITS)?); // Emphasis
      Ok(())
    });
    values.frame_bit_rate = values.rate();
    values.samples_per_frame = values.samples();
    values.frame_length = values.length();
    result
  }
}
