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

//! ETSI TS 102 114 V1.6.1, section 5.4.2: the core frame header, read through `DIALNORM`. Each field is set as it
//! completes. `HCRC` is kept unverified, since "The CRC value test shall not be applied"; a `VERNUM` above 7 names an
//! incompatible revision (table 5-16), at which the header stops (the maintainer's choice at plan Phase 4, task 5,
//! part 5c).

use super::super::bits::Bits;
use super::super::record::Stop;
use super::extent::Extent;
use crate::details::dts::DtsValues;
use crate::details::dts::constants::{
  CHANNEL_ARRANGEMENT_BITS, COPY_HISTORY_BITS, DEFICIT_SAMPLE_COUNT_BITS, DIALOG_NORMALIZATION_BITS,
  EXTENSION_AUDIO_DESCRIPTOR_BITS, FRAME_TYPE_BITS, HEADER_CRC_BITS, LATEST_REVISION, LOW_FREQUENCY_EFFECTS_BITS,
  REVISION_BITS, SAMPLE_BLOCKS_BITS, SAMPLE_FREQUENCY_BITS, SOURCE_RESOLUTION_BITS, TRANSMISSION_RATE_BITS,
};
use crate::utilities::dts::constants::{DTS_SIZE_BITS, DTS_SMALLEST_SIZE};

/// The core frame header after `SYNC`, which the caller compared (table 5-1). An `FSIZE` below 95 is malformed, and
/// so is a frame of `FSIZE` + 1 bytes that does not fit its packet, which `extent` shows from the frame's start.
/// `extent` takes the frame's bytes once they are known.
pub(super) fn header(bits: &mut Bits<'_>, values: &mut DtsValues, extent: &mut Extent) -> Result<(), Stop> {
  values.frame_type = Some(bits.read(FRAME_TYPE_BITS)?); // FTYPE
  values.deficit_sample_count = Some(bits.read(DEFICIT_SAMPLE_COUNT_BITS)?); // SHORT
  let crc = bits.flag()?; // CPF
  values.crc_present = Some(crc);
  values.sample_blocks = Some(bits.read(SAMPLE_BLOCKS_BITS)?); // NBLKS
  let stored: u16 = bits.read(DTS_SIZE_BITS)?; // FSIZE
  values.frame_size = Some(stored);
  if u32::from(stored) < DTS_SMALLEST_SIZE {
    return Err(Stop::Malformed);
  }
  let bytes = usize::from(stored).saturating_add(1);
  extent.size = Some(bytes);
  if !extent.fits(0) {
    return Err(Stop::Malformed);
  }
  values.channel_arrangement = Some(bits.read(CHANNEL_ARRANGEMENT_BITS)?); // AMODE
  values.sample_frequency = Some(bits.read(SAMPLE_FREQUENCY_BITS)?); // SFREQ
  values.transmission_rate = Some(bits.read(TRANSMISSION_RATE_BITS)?); // RATE
  values.fixed_bit = Some(bits.read(1)?); // FixedBit
  values.dynamic_range = Some(bits.flag()?); // DYNF
  values.time_stamp = Some(bits.flag()?); // TIMEF
  values.auxiliary_data = Some(bits.flag()?); // AUXF
  values.high_definition_compatible_digital = Some(bits.flag()?); // HDCD
  values.extension_audio_descriptor = Some(bits.read(EXTENSION_AUDIO_DESCRIPTOR_BITS)?); // EXT_AUDIO_ID
  values.extended_coding = Some(bits.flag()?); // EXT_AUDIO
  values.audio_synchronization_word_insertion = Some(bits.flag()?); // ASPF
  values.low_frequency_effects = Some(bits.read(LOW_FREQUENCY_EFFECTS_BITS)?); // LFF
  values.predictor_history = Some(bits.flag()?); // HFLAG
  if crc {
    values.header_crc = Some(bits.read(HEADER_CRC_BITS)?); // HCRC
  }
  values.multirate_interpolator = Some(bits.flag()?); // FILTS
  let revision: u8 = bits.read(REVISION_BITS)?; // VERNUM
  values.encoder_software_revision = Some(revision);
  if revision > LATEST_REVISION {
    return Err(Stop::Version);
  }
  values.copy_history = Some(bits.read(COPY_HISTORY_BITS)?); // CHIST
  values.source_pcm_resolution = Some(bits.read(SOURCE_RESOLUTION_BITS)?); // PCMR
  values.front_sum_difference = Some(bits.flag()?); // SUMF
  values.surround_sum_difference = Some(bits.flag()?); // SUMS
  values.dialog_normalization = Some(bits.read(DIALOG_NORMALIZATION_BITS)?); // DIALNORM or UNSPEC
  Ok(())
}
