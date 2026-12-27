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
//! ETSI TS 102 114 V1.6.1, sections 7.5.2 and 7.5.3, tables 7-2 and 7-5 to 7-7: the least bits of an extension
//! substream's header and of its audio asset descriptors. A field that makes more bits due makes them due where it is
//! read, and a header or descriptor whose size cannot hold them with those already due is malformed there: the reader
//! holds each size to them as it reads, and the details' check finds the kept field at which the reader stops (the
//! reviews of plan Phase 4, task 5, part 5c).

use super::DtsAssetValues;
use super::constants::{
  AUXILIARY_LEAST_BITS, COMPONENT_MODE, COMPONENT_SIZE_BITS, DESCRIPTOR_LEAST_BITS, EMBEDDED_SIX_CHANNELS_ABOVE,
  EMBEDDED_STEREO_ABOVE, EXTENSION_MASK_BITS, LANGUAGE_BITS, LOSSLESS_COMPONENT, LOSSLESS_MODE, LOW_BIT_RATE_MODE,
  MAPPED_BITS, MASK_SIZE_CODE_BITS, MASK_SIZE_STEP, MIXING_LEAST_BITS, REPRESENTATION_TYPE_BITS,
  RESERVED_COMPONENT_BITS, RESERVED_FIRST, RESERVED_SECOND, STATIC_HEAD_BITS, STATIC_LEAST_BITS,
  STREAM_IDENTIFIER_BITS, SUBSTREAM_BIT_RATE, SUBSTREAM_CHANNELS, SUBSTREAM_COMPONENTS, SUBSTREAM_CORE,
  SUBSTREAM_LOW_BIT_RATE, SUBSTREAM_X96, SYNCHRONIZED_COMPONENT_BITS, TYPE_DESCRIPTOR_BITS, X96_SIZE_BITS,
};

/// The bits that every asset descriptor of a header takes: those of `DESCRIPTOR_LEAST_BITS`, with the least per stream
/// static metadata where `statics`, `bStaticFieldsPresent`, and `bMixMetadataPresent` where `mixing`,
/// `bMixMetadataEnbl`, too (table 7-6).
pub(crate) fn descriptor_least(statics: bool, mixing: bool) -> u32 {
  let static_bits = if statics {
    STATIC_LEAST_BITS.saturating_add(u32::from(mixing))
  } else {
    0
  };
  DESCRIPTOR_LEAST_BITS.saturating_add(static_bits)
}

/// The least bits of an asset descriptor in whole bytes, as `nuAssetDescriptFsize` states its size.
pub(crate) fn descriptor_bytes(statics: bool, mixing: bool) -> u32 {
  descriptor_least(statics, mixing).next_multiple_of(u8::BITS)
}

/// The least bits of an extension substream header's fields after `nuExtSSHeaderSize` and before `ByteAlign`, of
/// `nuBits4ExSSFsize` `size_bits`: `nuExtSSFsize`, `bStaticFieldsPresent`, and, without the static fields, one asset's
/// size and descriptor and one presentation's `bBcCorePresent` (table 7-2).
pub(crate) fn header_least(size_bits: u32) -> u32 {
  size_bits
    .saturating_add(1)
    .saturating_add(size_bits)
    .saturating_add(descriptor_bytes(false, false))
    .saturating_add(1)
}

/// The bits of a `nuActiveExSSMask` in the substream of `nExtSSIndex` `index`: one for each substream through it.
pub(crate) fn substreams(index: u8) -> u32 {
  u32::from(index).saturating_add(1)
}

/// The bits that a set `bStaticFieldsPresent` adds to those of `header_least` in the substream of `nExtSSIndex`
/// `index`: the static fields through the counts with a clear time stamp flag, the presentation's `nuActiveExSSMask`,
/// `bMixMetadataEnbl`, and the per stream static metadata of the asset's descriptor.
pub(crate) fn static_least(index: u8) -> u32 {
  STATIC_HEAD_BITS
    .saturating_add(substreams(index))
    .saturating_add(1)
    .saturating_add(descriptor_bytes(true, false).saturating_sub(descriptor_bytes(false, false)))
}

/// The bits that `nuNumAudioPresnt` of `count` presentations makes due beyond the first's, in the substream of
/// `nExtSSIndex` `index`: each one's `nuActiveExSSMask` and `bBcCorePresent`.
pub(crate) fn presentations_least(count: usize, index: u8) -> u32 {
  more(count).saturating_mul(substreams(index).saturating_add(1))
}

/// The bits that `nuNumAssets` of `count` assets makes due beyond the first's, of `nuBits4ExSSFsize` `size_bits`:
/// each one's `nuAssetFsize` and descriptor with static fields.
pub(crate) fn assets_least(count: usize, size_bits: u32) -> u32 {
  more(count).saturating_mul(size_bits.saturating_add(descriptor_bytes(true, false)))
}

/// The entries of `count` after the first.
fn more(count: usize) -> u32 {
  u32::try_from(count.saturating_sub(1)).unwrap_or(u32::MAX)
}

/// The bits that a set `bMixMetadataEnbl` makes due in a header of `count` assets: the mixing configurations' fewest,
/// and the byte that each descriptor's `bMixMetadataPresent` may add.
pub(crate) fn mixing_least(count: usize) -> u32 {
  let byte = descriptor_bytes(true, true).saturating_sub(descriptor_bytes(true, false));
  MIXING_LEAST_BITS.saturating_add(u32::try_from(count).unwrap_or(u32::MAX).saturating_mul(byte))
}

/// The bits of `nuSpkrActivityMask` by the code of `nuNumBits4SAMask`, (code + 1) × 4.
pub(crate) fn mask_width(code: u8) -> u32 {
  u32::from(code).saturating_add(1).saturating_mul(MASK_SIZE_STEP)
}

/// The bits that a set `bOne2OneMapChannels2Speakers` makes due beyond `nuRepresentationType`'s, in an asset of
/// `channels` channels: `bSpkrMaskEnabled`, `nuNumSpkrRemapSets` and the flags of the embedded downmixes, and where
/// `mixing`, `bMixMetadataEnbl`, a bit more, since a clear `bMixMetadataPresent` makes `bOnetoOneMixingFlag` due and a
/// set one the mixing metadata (tables 7-6 and 7-7; the third review of plan Phase 4, task 5, part 5c).
pub(crate) fn mapped_bits(channels: u32, mixing: bool) -> u32 {
  MAPPED_BITS
    .saturating_sub(REPRESENTATION_TYPE_BITS)
    .saturating_add(u32::from(channels > u32::from(EMBEDDED_STEREO_ABOVE)))
    .saturating_add(u32::from(channels > u32::from(EMBEDDED_SIX_CHANNELS_ABOVE)))
    .saturating_add(u32::from(mixing))
}

/// The bits of the lossless component's fields: `nuExSSXLLFsize` of `size_bits`, `nuBits4ExSSFsize`, and
/// `bExSSXLLSyncPresent`, without `nuDTSHDStreamID`.
fn lossless_bits(size_bits: u32) -> u32 {
  size_bits.saturating_add(1)
}

/// The bits after `nuCodingMode` that coding mode `mode` takes at least: mode 0's `nuCoreExtensionMask`, the lossless
/// component's fields with `nuDTSHDStreamID`, the low bit-rate component's size and flag, or the auxiliary fields
/// (table 7-7).
pub(crate) fn navigation_bits(mode: u8, size_bits: u32) -> u32 {
  match mode {
    COMPONENT_MODE => EXTENSION_MASK_BITS,
    LOSSLESS_MODE => lossless_bits(size_bits).saturating_add(STREAM_IDENTIFIER_BITS),
    LOW_BIT_RATE_MODE => SYNCHRONIZED_COMPONENT_BITS,
    _ => AUXILIARY_LEAST_BITS,
  }
}

/// The bits that mode 0's coding components of `mask` take at least after `nuCoreExtensionMask`: each one's size, with
/// the synchronization flags of the core, the low bit-rate and the lossless components, 16 bits for each reserved one,
/// and `nuDTSHDStreamID` with a lossless component (table 7-7).
pub(crate) fn component_bits(mask: u16, size_bits: u32) -> u32 {
  [
    (SUBSTREAM_CORE, SYNCHRONIZED_COMPONENT_BITS),
    (SUBSTREAM_BIT_RATE, COMPONENT_SIZE_BITS),
    (SUBSTREAM_CHANNELS, COMPONENT_SIZE_BITS),
    (SUBSTREAM_X96, X96_SIZE_BITS),
    (SUBSTREAM_LOW_BIT_RATE, SYNCHRONIZED_COMPONENT_BITS),
    (
      LOSSLESS_COMPONENT,
      lossless_bits(size_bits).saturating_add(STREAM_IDENTIFIER_BITS),
    ),
    (RESERVED_FIRST, RESERVED_COMPONENT_BITS),
    (RESERVED_SECOND, RESERVED_COMPONENT_BITS),
  ]
  .iter()
  .filter(|&&(component, _)| mask & component != 0)
  .fold(0, |bits, &(_, width)| bits.saturating_add(width))
}

/// The coding components of `mask` whose sizes mode 0 states, each of at least a byte of the asset's data.
pub(crate) fn component_count(mask: u16) -> u64 {
  u64::from((mask & SUBSTREAM_COMPONENTS).count_ones())
}

/// The least end of a structure's fields that the kept fields walked show, against the end that its size states, in
/// bits from its start.
pub(super) struct Least {
  end: u64,
  limit: u64,
}

impl Least {
  /// The fields of a structure from `end` bits, whose size ends them at `limit`.
  pub(super) fn new(end: u64, limit: u64) -> Least {
    Least { end, limit }
  }

  /// Makes `width` bits more due where the reader reads the kept field at `place`: that place, where the size does not
  /// hold them with those already due.
  pub(super) fn promise(&mut self, width: u32, place: usize) -> Result<(), usize> {
    self.end = self.end.saturating_add(u64::from(width));
    (self.end <= self.limit).then_some(()).ok_or(place)
  }
}

/// A walk over the places of an asset descriptor's kept fields, those of `alone::asset_descriptor`, in their order.
struct Walk {
  least: Least,
  /// The place of the field walked last.
  place: usize,
}

impl Walk {
  fn promise(&mut self, width: u32) -> Result<(), usize> {
    self.least.promise(width, self.place)
  }

  /// Walks past the next field.
  fn next(&mut self) {
    self.place = self.place.saturating_add(1);
  }
}

/// The place among the kept fields of `asset`'s descriptor, those of `alone::asset_descriptor`, of the one walked last
/// where the reader stops the descriptor as malformed, in a header where `statics`, `mixing` and `size_bits` are as in
/// `descriptor_least` and `navigation_bits`; none where the kept fields show no stop. The fields that the details do
/// not keep count for their fewest bits, as where their flags are clear.
pub(crate) fn descriptor_stop(asset: &DtsAssetValues, statics: bool, mixing: bool, size_bits: u32) -> Option<usize> {
  let stored = asset.descriptor_size_minus_one?;
  let limit = u64::from(stored).saturating_add(1).saturating_mul(u64::from(u8::BITS));
  let mut walk = Walk {
    least: Least::new(0, limit),
    place: 0,
  };
  descriptor_walk(&mut walk, asset, statics, mixing, size_bits).err()
}

/// The walk of `descriptor_stop` from `nuAssetDescriptFsize` (tables 7-5 to 7-7).
fn descriptor_walk(
  walk: &mut Walk,
  asset: &DtsAssetValues,
  statics: bool,
  mixing: bool,
  size_bits: u32,
) -> Result<(), usize> {
  walk.promise(descriptor_least(statics, mixing))?;
  walk.next(); // nuAssetIndex
  static_walk(walk, asset, mixing)?;
  walk.next(); // nuCodingMode
  if let Some(mode) = asset.coding_mode {
    walk.promise(navigation_bits(mode, size_bits).saturating_sub(EXTENSION_MASK_BITS))?;
  }
  walk.next(); // nuCoreExtensionMask
  if let (Some(COMPONENT_MODE), Some(mask)) = (asset.coding_mode, asset.core_extension_mask) {
    walk.promise(component_bits(mask, size_bits))?;
    if asset
      .data_size_minus_one
      .is_some_and(|data| component_count(mask) > u64::from(data).saturating_add(1))
    {
      return Err(walk.place);
    }
  }
  Ok(())
}

/// The places of the per stream static metadata, from `nuAssetTypeDescriptor` to `nuRepresentationType` (table 7-5),
/// which hold no field without the static fields, in a header where `mixing` is as in `mapped_bits`.
fn static_walk(walk: &mut Walk, asset: &DtsAssetValues, mixing: bool) -> Result<(), usize> {
  if asset.type_descriptor.is_some() {
    walk.promise(TYPE_DESCRIPTOR_BITS)?;
  }
  walk.next(); // nuAssetTypeDescriptor
  if asset.language.is_some() {
    walk.promise(LANGUAGE_BITS)?;
  }
  walk.next(); // LanguageDescriptor
  walk.next(); // nuBitResolution
  walk.next(); // nuMaxSampleRate
  walk.next(); // nuTotalNumChs
  walk.next(); // bOne2OneMapChannels2Speakers
  if asset.one_to_one == Some(true) {
    let channels = asset
      .channel_count_minus_one
      .map_or(1, |count| u32::from(count).saturating_add(1));
    walk.promise(mapped_bits(channels, mixing))?;
  }
  walk.next(); // bEmbeddedStereoFlag
  walk.next(); // bEmbeddedSixChFlag
  if asset.speaker_mask_size_code.is_some() {
    walk.promise(MASK_SIZE_CODE_BITS.saturating_add(MASK_SIZE_STEP))?;
  }
  walk.next(); // nuNumBits4SAMask
  if let Some(code) = asset.speaker_mask_size_code {
    walk.promise(mask_width(code).saturating_sub(MASK_SIZE_STEP))?;
  }
  walk.next(); // nuSpkrActivityMask
  walk.next(); // nuRepresentationType
  Ok(())
}
