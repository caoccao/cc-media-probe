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

//! ETSI TS 102 114 V1.6.1, annex E section E.2.2.3: the DTS specific box `ddts` after its header, whose fields all
//! have fixed places; where `ReservedBoxPresent` declares it, a `ReservedBox` follows them, a box of
//! `iso-iec-14496-12.md` section 2, whose header the reader reads for the size that ends the `ddts` box's bytes,
//! passing its type and contents over (the maintainer's choice at the third review of plan Phase 4, task 5, part 5c).
//! A size that its header or what a packet shows of its end contradicts is malformed where it is read (the fourth and
//! fifth reviews of that part).

use super::super::bits::Bits;
use super::super::record::Stop;
use super::constants::{BOX_HEADER_BYTES, LARGE_BOX_HEADER_BYTES, LARGE_BOX_SIZE, LARGE_BOX_SIZE_BITS};
use super::extent::Extent;
use crate::details::dts::DtsValues;
use crate::details::dts::constants::{
  BOX_FRAME_DURATION_BITS, BOX_REPRESENTATION_TYPE_BITS, BOX_RESERVED_BITS, BOX_WORD_BITS, CHANNEL_LAYOUT_BITS,
  CORE_LAYOUT_BITS, CORE_SIZE_BITS, SAMPLE_DEPTH_BITS, STREAM_CONSTRUCTION_BITS,
};

/// The fields of `ddts` after its header (section E.2.2.3.1), each set as it completes.
pub(super) fn configuration(bits: &mut Bits<'_>, values: &mut DtsValues) -> Result<(), Stop> {
  values.sampling_frequency = Some(bits.read(BOX_WORD_BITS)?); // DTSSamplingFrequency
  values.maximum_bit_rate = Some(bits.read(BOX_WORD_BITS)?); // maxBitrate
  values.average_bit_rate = Some(bits.read(BOX_WORD_BITS)?); // avgBitrate
  values.pcm_sample_depth = Some(bits.read(SAMPLE_DEPTH_BITS)?); // pcmSampleDepth
  values.frame_duration = Some(bits.read(BOX_FRAME_DURATION_BITS)?); // FrameDuration
  values.stream_construction = Some(bits.read(STREAM_CONSTRUCTION_BITS)?); // StreamConstruction
  values.core_low_frequency_effects = Some(bits.flag()?); // CoreLFEPresent
  values.core_layout = Some(bits.read(CORE_LAYOUT_BITS)?); // CoreLayout
  values.core_size = Some(bits.read(CORE_SIZE_BITS)?); // CoreSize
  values.stereo_downmix = Some(bits.flag()?); // StereoDownmix
  values.representation_type = Some(bits.read(BOX_REPRESENTATION_TYPE_BITS)?); // RepresentationType
  values.channel_layout = Some(bits.read(CHANNEL_LAYOUT_BITS)?); // ChannelLayout
  values.multiple_assets = Some(bits.flag()?); // MultiAssetFlag
  values.low_bit_rate_duration_modifier = Some(bits.flag()?); // LBRDurationMod
  values.reserved_box_present = Some(bits.flag()?); // ReservedBoxPresent
  values.reserved = Some(bits.read(BOX_RESERVED_BITS)?); // Reserved
  Ok(())
}

/// The header of the `ReservedBox` after the fields (section E.2.2.3.3): its `size`, or its `largesize` where the size
/// is 1, counts the whole box (`iso-iec-14496-12.md` section 2), so one smaller than the header is malformed, among
/// them 0, which only a file's last box states (`iso-iec-14496-12-2015` section 4.2), and so is one whose box does not
/// end the packet that `extent` shows from the bits' first byte, running past its known end or short of the bytes that
/// it holds, each where it is read: a size of 1 makes the header of `largesize` due, which must fit the packet's known
/// end. `extent` takes the box's bytes, or their least where the size is 1, once the size is read. Gives the bytes of
/// the box after its header, its contents.
pub(super) fn reserved(bits: &mut Bits<'_>, extent: &mut Extent) -> Result<u64, Stop> {
  let start = bits.loaded();
  let size: u64 = bits.read(BOX_WORD_BITS)?; // size
  let large = size == LARGE_BOX_SIZE;
  let header = if large {
    LARGE_BOX_HEADER_BYTES
  } else {
    BOX_HEADER_BYTES
  };
  holds(extent, start, if large { header } else { size }, header, !large)?;
  bits.skip(BOX_WORD_BITS)?; // type
  let bytes = if large {
    let bytes = bits.read(LARGE_BOX_SIZE_BITS)?; // largesize
    holds(extent, start, bytes, header, true)?;
    bytes
  } else {
    size
  };
  Ok(bytes.saturating_sub(header))
}

/// Whether a box of `bytes` after `start` bytes holds its header of `header` bytes and fits the packet that `extent`
/// shows, which it ends where `last`, its size read rather than its least. `extent` takes the bytes.
fn holds(extent: &mut Extent, start: usize, bytes: u64, header: u64, last: bool) -> Result<(), Stop> {
  extent.size = Some(usize::try_from(bytes).unwrap_or(usize::MAX));
  extent.last = last;
  if bytes < header || !extent.fits(start) {
    Err(Stop::Malformed)
  } else {
    Ok(())
  }
}
