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

//! ETSI TS 102 114 V1.6.1, sections 7.4 and 7.5.2: the extension substream header after `SYNCEXTSSH`. Its fields end
//! where `nuExtSSHeaderSize` places `nCRC16ExtSSHeader`, which is passed over unverified, and the substream holds its
//! header; the first extension substream of a frame is read through its presentations and asset descriptors, a later
//! one through `nuExtSSFsize` (the maintainer's choices at plan Phase 4, task 5, part 5c). A substream holds at least
//! one asset of at least one byte after its header, so a size that does not exceed the header's, a count of assets
//! that the bytes after the header cannot hold, and an asset's size that leaves a later asset no byte are malformed
//! where they are read. The header's size holds the least of its fields, every substream's from
//! `nuExtSSHeaderSize`, so each field that makes more bits due than it holds is malformed where it is read (the
//! reviews of part 5c).

use super::super::bits::Bits;
use super::super::due::Due;
use super::super::record::Stop;
use super::asset::{self, Context, speakers};
use super::extent::Extent;
use super::parser::Kept;
use crate::details::dts::DtsValues;
use crate::details::dts::constants::{
  ACTIVE_ASSET_MASK_BITS, CHECK_BYTES, CORE_ASSET_INDEX_BITS, CORE_INDICES_BITS, CORE_SUBSTREAM_INDEX_BITS, COUNT_BITS,
  FRAME_DURATION_BITS, MASK_SIZE_STEP, MIXING_FIELD_BITS, REFERENCE_CLOCK_BITS, TIME_STAMP_BITS,
};
use crate::details::dts::least::{
  assets_least, header_least, mask_width, mixing_least, presentations_least, static_least, substreams,
};
use crate::utilities::dts::constants::{
  DTS_SUBSTREAM_INDEX_BITS, DTS_USER_BITS, LARGE_HEADER_BITS, LARGE_SIZE_BITS, SMALL_HEADER_BITS, SMALL_SIZE_BITS,
};

/// What the fields through `nuExtSSFsize` give.
struct Head {
  /// `nExtSSIndex`.
  index: u8,
  /// `nuExtSSHeaderSize`, in bytes.
  header: usize,
  /// `nuExtSSFsize`, in bytes.
  size: usize,
  /// `nuBits4ExSSFsize`.
  size_bits: u32,
  /// The least end of the header's fields.
  due: Due,
}

/// The fields through `nuExtSSFsize`, after `SYNCEXTSSH` at `start` bytes from the bits' first byte, set in `values`;
/// an index that does not exceed `previous`, a later substream's, is malformed at once.
/// The fields end two bytes before the header's end, where the check is (`nuExtSSHeaderSize`), so a header size that
/// cannot hold the least of the fields after it is malformed, and so is one past them; a substream no larger than its
/// header is malformed, and so is one that does not fit its packet, which `extent` shows from the bits' first byte.
/// `extent` takes the substream's least bytes once the header's size states them, its header's and an asset's byte,
/// and its bytes once `nuExtSSFsize` states them, each of which must fit the packet's known length; the substream of
/// the highest index must reach its end, and the bytes that it holds (the third, fourth and fifth reviews of plan
/// Phase 4, task 5, part 5c).
fn head(
  bits: &mut Bits<'_>,
  values: &mut DtsValues,
  start: usize,
  extent: &mut Extent,
  previous: Option<u8>,
) -> Result<Head, Stop> {
  bits.skip(DTS_USER_BITS)?; // UserDefinedBits
  let index: u8 = bits.read(DTS_SUBSTREAM_INDEX_BITS)?; // nExtSSIndex
  values.extension_substream_index = Some(index);
  if previous.is_some_and(|previous| index <= previous) {
    return Err(Stop::Malformed);
  }
  let long = bits.flag()?; // bHeaderSizeType
  values.long_header_size = Some(long);
  let (header_bits, size_bits) = if long {
    (LARGE_HEADER_BITS, LARGE_SIZE_BITS)
  } else {
    (SMALL_HEADER_BITS, SMALL_SIZE_BITS)
  };
  let header: u16 = bits.read(header_bits)?; // nuExtSSHeaderSize
  values.extension_header_size_minus_one = Some(header);
  let header = usize::from(header).saturating_add(1);
  extent.size = Some(header.saturating_add(1));
  if !extent.fits(start) {
    return Err(Stop::Malformed);
  }
  let checked = usize::try_from(CHECK_BYTES).map_err(|_| Stop::Malformed)?;
  let fields = start
    .saturating_add(header)
    .checked_sub(checked)
    .ok_or(Stop::Malformed)?;
  bits.bound(fields)?;
  let limit = u64::try_from(fields)
    .unwrap_or(u64::MAX)
    .saturating_mul(u64::from(u8::BITS));
  let due = Due::new(bits.position(), header_least(size_bits), limit)?;
  let stored: u32 = bits.read(size_bits)?; // nuExtSSFsize
  values.extension_substream_size_minus_one = Some(stored);
  let bytes = usize::try_from(stored).map_err(|_| Stop::Malformed)?.saturating_add(1);
  if bytes <= header {
    return Err(Stop::Malformed);
  }
  extent.substream(index, bytes);
  if !extent.fits(start) {
    return Err(Stop::Malformed);
  }
  Ok(Head {
    index,
    header,
    size: bytes,
    size_bits,
    due,
  })
}

/// A later extension substream's fields through `nuExtSSFsize`, which the details do not keep, whose index must exceed
/// `previous`, the last one's, since a frame's extension substreams are concatenated in their order (section 7.5.2,
/// `nExtSSIndex`). Gives its index.
pub(super) fn later(bits: &mut Bits<'_>, start: usize, extent: &mut Extent, previous: u8) -> Result<u8, Stop> {
  head(bits, &mut DtsValues::default(), start, extent, Some(previous)).map(|head| head.index)
}

/// The frame's first extension substream: its fields through `nuExtSSFsize`, its static fields, the sizes of its
/// assets, which the substream holds after its header, their descriptors, and each presentation's backward-compatible
/// core, set in `kept` as they complete. The reserved field, the alignment and the check are passed over by the
/// header's size. Each field that makes more of the header's fields due, among them a descriptor's size and a set
/// `bBcCorePresent`, must leave the header room for them. Gives its index.
pub(super) fn header(bits: &mut Bits<'_>, kept: &mut Kept, start: usize, extent: &mut Extent) -> Result<u8, Stop> {
  let mut head = head(bits, &mut kept.values, start, extent, None)?;
  let statics = bits.flag()?; // bStaticFieldsPresent
  kept.values.static_fields_present = Some(statics);
  if statics {
    head.due.promise(static_least(head.index))?;
  }
  let mut context = Context {
    statics,
    size_bits: head.size_bits,
    ..Context::default()
  };
  // The bytes after the header, which the assets share, each of at least one.
  let mut payload = head.size.saturating_sub(head.header);
  let (presentations, assets) = if statics {
    static_fields(bits, kept, &mut head, &mut context, payload)?
  } else {
    (1, 1)
  };
  for (place, asset) in kept.assets.iter_mut().take(assets).enumerate() {
    let stored: u32 = bits.read(head.size_bits)?; // nuAssetFsize
    asset.data_size_minus_one = Some(stored);
    let bytes = usize::try_from(stored).map_err(|_| Stop::Malformed)?.saturating_add(1);
    let after = assets.saturating_sub(place).saturating_sub(1);
    payload = payload
      .checked_sub(bytes)
      .filter(|&left| left >= after)
      .ok_or(Stop::Malformed)?;
  }
  for asset in kept.assets.iter_mut().take(assets) {
    asset::descriptor(bits, &mut head.due, asset, &context)?; // AssetDescriptor
  }
  for presentation in kept.presentations.iter_mut().take(presentations) {
    let core = bits.flag()?; // bBcCorePresent
    presentation.backward_compatible_core = Some(core);
    if core {
      head.due.promise(CORE_INDICES_BITS)?;
    }
  }
  for presentation in kept.presentations.iter_mut().take(presentations) {
    if presentation.backward_compatible_core == Some(true) {
      presentation.core_substream_index = Some(bits.read(CORE_SUBSTREAM_INDEX_BITS)?); // nuBcCoreExtSSIndex
      presentation.core_asset_index = Some(bits.read(CORE_ASSET_INDEX_BITS)?); // nuBcCoreAssetIndex
    }
  }
  Ok(head.index)
}

/// The static fields of the header (table 7-2): the reference clock, the frame duration, the time stamp, which is
/// passed over, the counts, each presentation's masks and the mixing configurations, whose channels the asset
/// descriptors read by; more assets than `payload`, the bytes after the header, can hold are malformed, and so is
/// each field that makes more bits due than the header of `head` holds. Gives the numbers of presentations and
/// assets.
fn static_fields(
  bits: &mut Bits<'_>,
  kept: &mut Kept,
  head: &mut Head,
  context: &mut Context,
  payload: usize,
) -> Result<(usize, usize), Stop> {
  let Kept {
    values, presentations, ..
  } = kept;
  values.reference_clock_code = Some(bits.read(REFERENCE_CLOCK_BITS)?); // nuRefClockCode
  values.frame_duration_code = Some(bits.read(FRAME_DURATION_BITS)?); // nuExSSFrameDurationCode
  if bits.flag()? {
    // bTimeStampFlag
    head.due.promise(TIME_STAMP_BITS)?;
    bits.skip(TIME_STAMP_BITS)?; // nuTimeStamp, nLSB
  }
  let presentation_count: u8 = bits.read(COUNT_BITS)?; // nuNumAudioPresnt
  values.presentation_count_minus_one = Some(presentation_count);
  let presentation_count = usize::from(presentation_count).saturating_add(1);
  head.due.promise(presentations_least(presentation_count, head.index))?;
  let asset_count: u8 = bits.read(COUNT_BITS)?; // nuNumAssets
  values.asset_count_minus_one = Some(asset_count);
  let assets = usize::from(asset_count).saturating_add(1);
  if assets > payload {
    return Err(Stop::Malformed);
  }
  head.due.promise(assets_least(assets, head.size_bits))?;
  let substreams = substreams(head.index);
  for presentation in presentations.iter_mut().take(presentation_count) {
    let mask: u8 = bits.read(substreams)?; // nuActiveExSSMask
    presentation.active_substream_mask = Some(mask);
    head
      .due
      .promise(mask.count_ones().saturating_mul(ACTIVE_ASSET_MASK_BITS))?;
  }
  for presentation in presentations.iter_mut().take(presentation_count) {
    let active = presentation.active_substream_mask.unwrap_or_default();
    let mut masks = 0_u32;
    for substream in 0..substreams {
      if active.checked_shr(substream).unwrap_or_default() & 1 == 1 {
        let mask: u32 = bits.read(ACTIVE_ASSET_MASK_BITS)?; // nuActiveAssetMask
        masks |= mask
          .checked_shl(substream.saturating_mul(ACTIVE_ASSET_MASK_BITS))
          .unwrap_or_default();
      }
    }
    presentation.active_asset_masks = Some(masks);
  }
  let mixing = bits.flag()?; // bMixMetadataEnbl
  values.mixing_metadata_enabled = Some(mixing);
  if mixing {
    head.due.promise(mixing_least(assets))?;
    bits.skip(MIXING_FIELD_BITS)?; // nuMixMetadataAdjLevel
    let width = mask_width(bits.read(MIXING_FIELD_BITS)?); // nuBits4MixOutMask
    head.due.promise(width.saturating_sub(MASK_SIZE_STEP))?;
    let stored: u8 = bits.read(MIXING_FIELD_BITS)?; // nuNumMixOutConfigs
    head.due.promise(width.saturating_mul(u32::from(stored)))?;
    let configurations = usize::from(stored).saturating_add(1);
    context.mixing = true;
    context.configurations = configurations;
    for output in context.outputs.iter_mut().take(configurations) {
      *output = speakers(bits.read(width)?); // nuMixOutChMask
    }
  }
  Ok((presentation_count, assets))
}
