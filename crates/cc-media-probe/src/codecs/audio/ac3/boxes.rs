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

//! ETSI TS 102 366 annex F sections F.4 and F.6: the AC-3 and E-AC-3 specific boxes after their headers, which the
//! Matroska codec mapping stores as a track's private data (`ietf-draft-cellar-codec` sections 3.4.11 and 3.4.19).

use super::super::bits::Bits;
use super::super::record::Stop;
use crate::details::ac3::constants::{
  AUDIO_CODING_MODE_BITS, BIT_RATE_CODE_BITS, BIT_STREAM_MODE_BITS, BOX_RESERVED_BITS,
};
use crate::details::enhanced_ac3::constants::{
  CHANNEL_LOCATIONS_BITS, DATA_RATE_BITS, DEPENDENT_RESERVED_BITS, DEPENDENT_SUBSTREAMS_BITS, ENTRY_RESERVED_BITS,
  INDEPENDENT_SUBSTREAMS_BITS,
};
use crate::details::enhanced_ac3::{EnhancedAc3SubstreamValues, EnhancedAc3Values};
use crate::utilities::ac3::constants::{AC3_BSID_BITS, AC3_RATE_BITS, LARGEST_AC3_BSID, LARGEST_ENHANCED_BSID};

/// The AC-3 specific box (section F.4.1). A `bsid` above 10 names a bit stream that this version does not read. The
/// reserved bits that end it are kept, since they must be 0 (section F.4.2.8).
pub(super) fn ac3(
  bits: &mut Bits<'_>,
  substream: &mut EnhancedAc3SubstreamValues,
  rate: &mut Option<u8>,
  reserved: &mut Option<u8>,
) -> Result<(), Stop> {
  substream.sample_rate_code = Some(bits.read(AC3_RATE_BITS)?); // fscod
  let bsid: u8 = bits.read(AC3_BSID_BITS)?; // bsid
  substream.bit_stream_identification = Some(bsid);
  if u32::from(bsid) > LARGEST_AC3_BSID {
    return Err(Stop::Version);
  }
  substream.bit_stream_mode = Some(bits.read(BIT_STREAM_MODE_BITS)?); // bsmod
  substream.audio_coding_mode = Some(bits.read(AUDIO_CODING_MODE_BITS)?); // acmod
  substream.low_frequency_effects = Some(bits.flag()?); // lfeon
  *rate = Some(bits.read(BIT_RATE_CODE_BITS)?); // bit_rate_code
  *reserved = Some(bits.read(BOX_RESERVED_BITS)?); // reserved
  Ok(())
}

/// The E-AC-3 specific box (section F.6.1): an entry for each independent substream, whose reserved bits that must be 0
/// are kept (sections F.6.2.6 and F.6.2.11), while the reserved bit in place of `chan_loc`, of which the annex states
/// no value, and the reserved bytes that may end the box (section F.6.2.14) are passed over. A first entry of a `bsid`
/// above 16 names a version that this version does not read.
pub(super) fn enhanced(
  bits: &mut Bits<'_>,
  values: &mut EnhancedAc3Values,
  entries: &mut [EnhancedAc3SubstreamValues],
) -> Result<(), Stop> {
  values.data_rate = Some(bits.read(DATA_RATE_BITS)?); // data_rate
  let last: u8 = bits.read(INDEPENDENT_SUBSTREAMS_BITS)?; // num_ind_sub
  values.independent_substreams = Some(last);
  for (index, entry) in entries.iter_mut().take(usize::from(last).saturating_add(1)).enumerate() {
    entry.sample_rate_code = Some(bits.read(AC3_RATE_BITS)?); // fscod
    let bsid: u8 = bits.read(AC3_BSID_BITS)?; // bsid
    entry.bit_stream_identification = Some(bsid);
    if index == 0 && u32::from(bsid) > LARGEST_ENHANCED_BSID {
      return Err(Stop::Version);
    }
    entry.first_reserved = Some(bits.read(ENTRY_RESERVED_BITS)?); // reserved
    entry.associated_service = Some(bits.flag()?); // asvc
    entry.bit_stream_mode = Some(bits.read(BIT_STREAM_MODE_BITS)?); // bsmod
    entry.audio_coding_mode = Some(bits.read(AUDIO_CODING_MODE_BITS)?); // acmod
    entry.low_frequency_effects = Some(bits.flag()?); // lfeon
    entry.second_reserved = Some(bits.read(DEPENDENT_RESERVED_BITS)?); // reserved
    let dependents: u8 = bits.read(DEPENDENT_SUBSTREAMS_BITS)?; // num_dep_sub
    entry.dependent_substreams = Some(dependents);
    if dependents > 0 {
      entry.channel_locations = Some(bits.read(CHANNEL_LOCATIONS_BITS)?); // chan_loc
    } else {
      bits.skip(1)?; // reserved
    }
  }
  Ok(())
}
