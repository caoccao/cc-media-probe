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
//! ETSI TS 102 114 V1.6.1, section 7.5.3: an audio asset descriptor, read within the bytes that its
//! `nuAssetDescriptFsize` states, through `nuDTSHDStreamID`; the fields after it are passed over by that size. The
//! information text, the remapping coefficients, the dynamic range and the mixing metadata are read for their syntax
//! alone (the maintainer's choice at plan Phase 4, task 5, part 5c). The size is malformed where it cannot hold what
//! every descriptor of its header has, or where the header cannot hold it with what the header reads after it; inside
//! it, each field that makes more bits due is malformed where the size cannot hold them with those already due, a flag
//! that chooses between two branches making the fewer bits of the two due before it is read, each coding component
//! where the asset's data cannot hold it with a byte for each component after it, and each synchronization word that
//! its component cannot hold where it is stated (the reviews of part 5c).

use super::super::bits::Bits;
use super::super::due::Due;
use super::super::layout::mask_channels;
use super::super::record::Stop;
use super::constants::{
  AUXILIARY_DISTANCE_BITS, BUFFER_SIZE_BITS, CUSTOM_DYNAMIC_RANGE, DELAY_SIZE_BITS, DIALOG_CODE_BITS,
  DYNAMIC_RANGE_BITS, DYNAMIC_RANGE_LIMIT_BITS, INFORMATION_TEXT_LEAST_BITS, INFORMATION_TEXT_SIZE_BITS,
  LOSSLESS_SYNCHRONIZATION_BITS, MASK_CHANNELS, MIXING_CODE_BITS, MIXING_CONFIGURATIONS, MIXING_METADATA_BITS,
  REMAPPING_FIELD_BITS, REMAPPING_SETS, SIX_CHANNEL_DOWNMIX, STEREO_DOWNMIX, SYNCHRONIZATION_DISTANCE_BITS,
  SYNCHRONIZATION_WORD_BYTES,
};
use crate::details::dts::DtsAssetValues;
use crate::details::dts::constants::{
  ASSET_INDEX_BITS, AUXILIARY_CODEC_BITS, BIT_RESOLUTION_BITS, CHANNELS_BITS, CODING_MODE_BITS, COMPONENT_MODE,
  COMPONENT_SIZE_BITS, DESCRIPTOR_SIZE_BITS, EMBEDDED_SIX_CHANNELS_ABOVE, EMBEDDED_STEREO_ABOVE, EXTENSION_MASK_BITS,
  LANGUAGE_BITS, LOSSLESS_COMPONENT, LOSSLESS_MODE, LOW_BIT_RATE_MODE, MASK_SIZE_CODE_BITS, MASK_SIZE_STEP,
  MAXIMUM_SAMPLE_RATE_BITS, MIXING_FIELD_BITS, REMAPPING_SETS_BITS, REPRESENTATION_TYPE_BITS, RESERVED_COMPONENT_BITS,
  RESERVED_FIRST, RESERVED_SECOND, STREAM_IDENTIFIER_BITS, SUBSTREAM_BIT_RATE, SUBSTREAM_CHANNELS, SUBSTREAM_CORE,
  SUBSTREAM_LOW_BIT_RATE, SUBSTREAM_X96, TYPE_DESCRIPTOR_BITS, X96_SIZE_BITS,
};
use crate::details::dts::least::{
  component_bits, component_count, descriptor_bytes, descriptor_least, mapped_bits, mask_width, navigation_bits,
};

/// What the extension substream's header gives its asset descriptors (table 7-2).
#[derive(Clone, Copy, Default)]
pub(super) struct Context {
  /// `bStaticFieldsPresent`.
  pub(super) statics: bool,
  /// `bMixMetadataEnbl`.
  pub(super) mixing: bool,
  /// `nuNumMixOutConfigs`.
  pub(super) configurations: usize,
  /// `nNumMixOutCh` of each configuration: the channels of its `nuMixOutChMask`.
  pub(super) outputs: [u32; MIXING_CONFIGURATIONS],
  /// `nuBits4ExSSFsize`.
  pub(super) size_bits: u32,
}

/// The channels of a loudspeaker mask, `NumSpkrTableLookUp`: one for each bit of a single loudspeaker, two for a pair
/// (table 7-10).
pub(super) fn speakers(mask: u32) -> u32 {
  u32::try_from(mask_channels(mask, &MASK_CHANNELS)).unwrap_or(u32::MAX)
}

/// The fields of a descriptor, whose least end its size holds as the fields read make more bits due (section 7.5.3.2,
/// `nuAssetDescriptFsize`), and the bytes of the asset's data that bound its coding components (section 7.5.2,
/// `nuAssetFsize`).
struct Descriptor<'bits, 'bytes> {
  bits: &'bits mut Bits<'bytes>,
  due: Due,
  /// The bytes of the asset's data that the coding components read leave.
  data: u64,
  /// The coding components whose sizes are still to be read.
  pending: u64,
}

impl Descriptor<'_, '_> {
  fn promise(&mut self, width: u32) -> Result<(), Stop> {
    self.due.promise(width)
  }

  fn read<Value: TryFrom<u64>>(&mut self, width: u32) -> Result<Value, Stop> {
    self.bits.read(width)
  }

  fn flag(&mut self) -> Result<bool, Stop> {
    self.bits.flag()
  }

  fn skip(&mut self, width: u32) -> Result<(), Stop> {
    self.bits.skip(width)
  }

  /// A field of `width` bits that becomes due only now, read.
  fn extra<Value: TryFrom<u64>>(&mut self, width: u32) -> Result<Value, Stop> {
    self.promise(width)?;
    self.read(width)
  }

  /// A field of `width` bits that becomes due only now, passed over.
  fn pass(&mut self, width: u32) -> Result<(), Stop> {
    self.promise(width)?;
    self.skip(width)
  }

  /// A field of `width` bits that a set flag of one bit, which is due, makes due, passed over.
  fn optional(&mut self, width: u32) -> Result<(), Stop> {
    if self.flag()? { self.pass(width) } else { Ok(()) }
  }

  /// The coding components that a mask states, `count` of them, each of at least a byte of the asset's data.
  fn expect(&mut self, count: u64) -> Result<(), Stop> {
    self.pending = count;
    if count > self.data {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// The size of a coding component, of `width` bits that are due, one less than its bytes, which the asset's data
  /// must hold with a byte for each component after it (section 7.5.3.4). Gives its bytes.
  fn component(&mut self, width: u32) -> Result<u64, Stop> {
    let bytes = self.read::<u64>(width)?.saturating_add(1);
    self.pending = self.pending.saturating_sub(1);
    self.data = self
      .data
      .checked_sub(bytes)
      .filter(|&left| left >= self.pending)
      .ok_or(Stop::Malformed)?;
    Ok(bytes)
  }

  /// The flag that states the synchronization word of a component of `bytes` present: a component that cannot hold
  /// the word is malformed where the flag is read (section 7.4.1, table 7-1). Gives the flag.
  fn synchronization(&mut self, bytes: u64) -> Result<bool, Stop> {
    let present = self.flag()?;
    if present && bytes < SYNCHRONIZATION_WORD_BYTES {
      Err(Stop::Malformed)
    } else {
      Ok(present)
    }
  }

  /// The synchronization flag of a component of `bytes`, and the field of `width` bits that a set one makes due,
  /// passed over.
  fn synchronized(&mut self, bytes: u64, width: u32) -> Result<(), Stop> {
    if self.synchronization(bytes)? {
      self.pass(width)
    } else {
      Ok(())
    }
  }
}

/// An audio asset descriptor (tables 7-5, 7-6 and 7-7), its kept fields set in `asset` as they complete. Its size
/// must hold what every descriptor of the header has, and the header's fields, whose least end `header` holds, must
/// hold it in place of that least.
pub(super) fn descriptor(
  bits: &mut Bits<'_>,
  header: &mut Due,
  asset: &mut DtsAssetValues,
  context: &Context,
) -> Result<(), Stop> {
  let start = bits.position();
  let size: u16 = bits.read(DESCRIPTOR_SIZE_BITS)?; // nuAssetDescriptFsize
  asset.descriptor_size_minus_one = Some(size);
  let declared = u32::from(size).saturating_add(1).saturating_mul(u8::BITS);
  header.promise(declared.saturating_sub(descriptor_bytes(context.statics, context.mixing)))?;
  let least = descriptor_least(context.statics, context.mixing);
  let due = Due::new(start, least, start.saturating_add(u64::from(declared)))?;
  let data = asset
    .data_size_minus_one
    .map_or(0, |data| u64::from(data).saturating_add(1));
  let mut descriptor = Descriptor {
    bits,
    due,
    data,
    pending: 0,
  };
  asset.index = Some(descriptor.read(ASSET_INDEX_BITS)?); // nuAssetIndex
  let mut downmixes = Downmixes::default();
  if context.statics {
    downmixes = statics(&mut descriptor, asset, context.mixing)?;
  }
  dynamic(&mut descriptor, context, downmixes)?;
  navigation(&mut descriptor, asset, context.size_bits)?;
  let rest = descriptor
    .due
    .limit()
    .checked_sub(descriptor.bits.position())
    .ok_or(Stop::Malformed)?;
  descriptor.bits.skip(u32::try_from(rest).map_err(|_| Stop::Malformed)?) // Reserved, ZeroPadForFsize
}

/// The channels that the mixing metadata loops over: the asset's, and its embedded downmixes (table 7-6), with
/// whether its channels map one to one to loudspeakers.
#[derive(Clone, Copy, Default)]
struct Downmixes {
  channels: u32,
  six: bool,
  stereo: bool,
  mapped: bool,
}

/// The per stream static metadata (section 7.5.3.2, table 7-5), in a header where `mixing`, `bMixMetadataEnbl`, is
/// set or not.
fn statics(descriptor: &mut Descriptor<'_, '_>, asset: &mut DtsAssetValues, mixing: bool) -> Result<Downmixes, Stop> {
  if descriptor.flag()? {
    // bAssetTypeDescrPresent
    asset.type_descriptor = Some(descriptor.extra(TYPE_DESCRIPTOR_BITS)?); // nuAssetTypeDescriptor
  }
  if descriptor.flag()? {
    // bLanguageDescrPresent
    asset.language = Some(descriptor.extra(LANGUAGE_BITS)?); // LanguageDescriptor
  }
  if descriptor.flag()? {
    // bInfoTextPresent, which makes the text's size and a byte of text due.
    descriptor.promise(INFORMATION_TEXT_LEAST_BITS)?;
    let text = descriptor
      .read::<u32>(INFORMATION_TEXT_SIZE_BITS)?
      .saturating_add(1)
      .saturating_mul(u8::BITS); // nuInfoTextByteSize
    descriptor.promise(text.saturating_sub(u8::BITS))?;
    descriptor.skip(text)?; // InfoTextString
  }
  asset.bit_resolution_minus_one = Some(descriptor.read(BIT_RESOLUTION_BITS)?); // nuBitResolution
  asset.maximum_sample_rate = Some(descriptor.read(MAXIMUM_SAMPLE_RATE_BITS)?); // nuMaxSampleRate
  let stored: u8 = descriptor.read(CHANNELS_BITS)?; // nuTotalNumChs
  asset.channel_count_minus_one = Some(stored);
  let channels = u32::from(stored).saturating_add(1);
  let one_to_one = descriptor.flag()?; // bOne2OneMapChannels2Speakers
  asset.one_to_one = Some(one_to_one);
  let mut downmixes = Downmixes {
    channels,
    mapped: one_to_one,
    ..Downmixes::default()
  };
  if !one_to_one {
    asset.representation_type = Some(descriptor.read(REPRESENTATION_TYPE_BITS)?); // nuRepresentationType
    return Ok(downmixes);
  }
  // In place of the representation type, the mask's flag and the remapping sets' count are due, with the flags of the
  // embedded downmixes that the channels give, and where the header enables mixing metadata, bOnetoOneMixingFlag or
  // the metadata, a bit at least.
  descriptor.promise(mapped_bits(channels, mixing))?;
  if channels > u32::from(EMBEDDED_STEREO_ABOVE) {
    downmixes.stereo = descriptor.flag()?; // bEmbeddedStereoFlag
    asset.embedded_stereo = Some(downmixes.stereo);
  }
  if channels > u32::from(EMBEDDED_SIX_CHANNELS_ABOVE) {
    downmixes.six = descriptor.flag()?; // bEmbeddedSixChFlag
    asset.embedded_six_channels = Some(downmixes.six);
  }
  let mut width = None;
  if descriptor.flag()? {
    // bSpkrMaskEnabled, which makes the mask's size code and a mask of the fewest bits due.
    descriptor.promise(MASK_SIZE_CODE_BITS.saturating_add(MASK_SIZE_STEP))?;
    let code: u8 = descriptor.read(MASK_SIZE_CODE_BITS)?; // nuNumBits4SAMask
    asset.speaker_mask_size_code = Some(code);
    let bits = mask_width(code);
    width = Some(bits);
    descriptor.promise(bits.saturating_sub(MASK_SIZE_STEP))?;
    asset.speaker_activity_mask = Some(descriptor.read(bits)?); // nuSpkrActivityMask
  }
  remapping(descriptor, width)?;
  Ok(downmixes)
}

/// The loudspeaker remapping sets (table 7-5), whose layout masks take the width of the activity mask: sets without
/// a mask have no width to read them by, so they are malformed. Each loudspeaker of a layout makes a mask of the
/// decoded channels due, of a bit at least.
fn remapping(descriptor: &mut Descriptor<'_, '_>, width: Option<u32>) -> Result<(), Stop> {
  let sets: u8 = descriptor.read(REMAPPING_SETS_BITS)?; // nuNumSpkrRemapSets
  if sets == 0 {
    return Ok(());
  }
  let width = width.ok_or(Stop::Malformed)?;
  // Each set's layout mask and its count of decoded channels.
  descriptor.promise(u32::from(sets).saturating_mul(width.saturating_add(REMAPPING_FIELD_BITS)))?;
  let mut layouts = [0_u32; REMAPPING_SETS];
  for layout in layouts.iter_mut().take(usize::from(sets)) {
    *layout = descriptor.read(width)?; // nuStndrSpkrLayoutMask
    descriptor.promise(speakers(*layout))?;
  }
  for &layout in layouts.iter().take(usize::from(sets)) {
    let decoded = descriptor.read::<u32>(REMAPPING_FIELD_BITS)?.saturating_add(1); // nuNumDecCh4Remap
    let loudspeakers = speakers(layout);
    descriptor.promise(loudspeakers.saturating_mul(decoded.saturating_sub(1)))?;
    for _ in 0..loudspeakers {
      let mask: u64 = descriptor.read(decoded)?; // nuRemapDecChMask
      descriptor.pass(mask.count_ones().saturating_mul(REMAPPING_FIELD_BITS))?; // nuSpkrRemapCodes
    }
  }
  Ok(())
}

/// The dynamic metadata (section 7.5.3.3, table 7-6): the dynamic range, the dialog normalization and the mixing
/// metadata, read for their syntax. Where the header enables mixing metadata that an asset of one-to-one channels
/// leaves out, `bOnetoOneMixingFlag` after the navigation data (table 7-7) holds the bit that
/// `bOne2OneMapChannels2Speakers` made due.
fn dynamic(descriptor: &mut Descriptor<'_, '_>, context: &Context, downmixes: Downmixes) -> Result<(), Stop> {
  let range = descriptor.flag()?; // bDRCCoefPresent
  if range {
    // nuDRCCode, and nuDRC2ChDmixCode where the asset has an embedded stereo downmix.
    let codes = 1_u32.saturating_add(u32::from(downmixes.stereo));
    descriptor.promise(DYNAMIC_RANGE_BITS.saturating_mul(codes))?;
    descriptor.skip(DYNAMIC_RANGE_BITS)?; // nuDRCCode
  }
  descriptor.optional(DIALOG_CODE_BITS)?; // bDialNormPresent, nuDialNormCode
  if range && downmixes.stereo {
    descriptor.skip(DYNAMIC_RANGE_BITS)?; // nuDRC2ChDmixCode
  }
  if !context.mixing {
    return Ok(());
  }
  if descriptor.flag()? {
    // bMixMetadataPresent
    mixing(descriptor, context, downmixes)?;
  }
  Ok(())
}

/// The mixing metadata of a set `bMixMetadataPresent` (table 7-6).
fn mixing(descriptor: &mut Descriptor<'_, '_>, context: &Context, downmixes: Downmixes) -> Result<(), Stop> {
  let outputs = context.outputs.get(..context.configurations).unwrap_or_default();
  let decoded = [
    Some(downmixes.channels),
    downmixes.six.then_some(SIX_CHANNEL_DOWNMIX),
    downmixes.stereo.then_some(STEREO_DOWNMIX),
  ];
  let inputs: u32 = decoded
    .iter()
    .flatten()
    .fold(0, |sum, &count| sum.saturating_add(count));
  // The metadata's fields, less the bit that an asset of one-to-one channels made due already, the fewer scale codes
  // of the two that bEnblPerChMainAudioScale chooses between, one for each configuration or one for each of its
  // channels, and a mask of each configuration's channels for each channel decoded.
  let configurations = u32::try_from(outputs.len()).unwrap_or(u32::MAX);
  let output_channels = outputs.iter().fold(0_u32, |sum, &count| sum.saturating_add(count));
  let fewer = configurations.min(output_channels);
  descriptor.promise(
    MIXING_METADATA_BITS
      .saturating_sub(u32::from(downmixes.mapped))
      .saturating_add(fewer.saturating_mul(MIXING_CODE_BITS))
      .saturating_add(output_channels.saturating_mul(inputs)),
  )?;
  descriptor.skip(1)?; // bExternalMixFlag
  descriptor.skip(MIXING_CODE_BITS)?; // nuPostMixGainAdjCode
  let control: u8 = descriptor.read(MIXING_FIELD_BITS)?; // nuControlMixerDRC
  if control < CUSTOM_DYNAMIC_RANGE {
    descriptor.skip(DYNAMIC_RANGE_LIMIT_BITS)?; // nuLimit4EmbeddedDRC
  } else {
    descriptor.promise(DYNAMIC_RANGE_BITS.saturating_sub(DYNAMIC_RANGE_LIMIT_BITS))?;
    descriptor.skip(DYNAMIC_RANGE_BITS)?; // nuCustomDRCCode
  }
  let per_channel = descriptor.flag()?; // bEnblPerChMainAudioScale
  let codes = if per_channel { output_channels } else { configurations };
  descriptor.promise(codes.saturating_sub(fewer).saturating_mul(MIXING_CODE_BITS))?;
  for &channels in outputs {
    let codes = if per_channel { channels } else { 1 };
    descriptor.skip(codes.saturating_mul(MIXING_CODE_BITS))?; // nuMainAudioScaleCode
  }
  for &channels in outputs {
    for &count in decoded.iter().flatten() {
      for _ in 0..count {
        let mask: u64 = descriptor.read(channels)?; // nuMixMapMask
        descriptor.pass(mask.count_ones().saturating_mul(MIXING_CODE_BITS))?; // nuMixCoeffs
      }
    }
  }
  Ok(())
}

/// The decoder navigation data through `nuDTSHDStreamID` (section 7.5.3.4, table 7-7), of `nuBits4ExSSFsize`
/// `size_bits`: mode 0's `nuCoreExtensionMask` is due with every descriptor, and another mode makes its own fields due
/// in its place.
fn navigation(descriptor: &mut Descriptor<'_, '_>, asset: &mut DtsAssetValues, size_bits: u32) -> Result<(), Stop> {
  let mode: u8 = descriptor.read(CODING_MODE_BITS)?; // nuCodingMode
  asset.coding_mode = Some(mode);
  descriptor.promise(navigation_bits(mode, size_bits).saturating_sub(EXTENSION_MASK_BITS))?;
  let lossless = match mode {
    COMPONENT_MODE => {
      let mask: u16 = descriptor.read(EXTENSION_MASK_BITS)?; // nuCoreExtensionMask
      asset.core_extension_mask = Some(mask);
      descriptor.promise(component_bits(mask, size_bits))?;
      descriptor.expect(component_count(mask))?;
      components(descriptor, mask, size_bits)?;
      mask & LOSSLESS_COMPONENT != 0
    }
    LOSSLESS_MODE => {
      lossless(descriptor, size_bits)?;
      true
    }
    LOW_BIT_RATE_MODE => {
      let bytes = descriptor.component(COMPONENT_SIZE_BITS)?; // nuExSSLBRFsize
      descriptor.synchronized(bytes, SYNCHRONIZATION_DISTANCE_BITS)?; // bExSSLBRSyncPresent, nuExSSLBRSyncDistInFrames
      false
    }
    _ => {
      descriptor.component(COMPONENT_SIZE_BITS)?; // nuExSSAuxFsize
      descriptor.skip(AUXILIARY_CODEC_BITS)?; // nuAuxCodecID
      descriptor.optional(AUXILIARY_DISTANCE_BITS)?; // bExSSAuxSyncPresent, nuExSSAuxSyncDistInFrames
      false
    }
  };
  if lossless {
    asset.stream_identifier = Some(descriptor.read(STREAM_IDENTIFIER_BITS)?); // nuDTSHDStreamID
  }
  Ok(())
}

/// The sizes of the coding components of mode 0 in the extension substream, in the order of their bits (table 7-7).
fn components(descriptor: &mut Descriptor<'_, '_>, mask: u16, size_bits: u32) -> Result<(), Stop> {
  if mask & SUBSTREAM_CORE != 0 {
    let bytes = descriptor.component(COMPONENT_SIZE_BITS)?; // nuExSSCoreFsize
    descriptor.synchronized(bytes, SYNCHRONIZATION_DISTANCE_BITS)?; // bExSSCoreSyncPresent, nuExSSCoreSyncDistInFrames
  }
  for (component, width) in [
    (SUBSTREAM_BIT_RATE, COMPONENT_SIZE_BITS),
    (SUBSTREAM_CHANNELS, COMPONENT_SIZE_BITS),
    (SUBSTREAM_X96, X96_SIZE_BITS),
  ] {
    if mask & component != 0 {
      descriptor.component(width)?; // nuExSSXBRFsize, nuExSSXXCHFsize, nuExSSX96Fsize
    }
  }
  if mask & SUBSTREAM_LOW_BIT_RATE != 0 {
    let bytes = descriptor.component(COMPONENT_SIZE_BITS)?; // nuExSSLBRFsize
    descriptor.synchronized(bytes, SYNCHRONIZATION_DISTANCE_BITS)?; // bExSSLBRSyncPresent, nuExSSLBRSyncDistInFrames
  }
  if mask & LOSSLESS_COMPONENT != 0 {
    lossless(descriptor, size_bits)?;
  }
  for reserved in [RESERVED_FIRST, RESERVED_SECOND] {
    if mask & reserved != 0 {
      descriptor.skip(RESERVED_COMPONENT_BITS)?; // Ignore
    }
  }
  Ok(())
}

/// The size and synchronization of the lossless component (table 7-7): its synchronization word lies in the asset's
/// lossless data, so a component that cannot hold it is malformed at `bExSSXLLSyncPresent`, and an offset that leaves
/// the data no room for it at `nuExSSXLLSyncOffset` (section 7.5.3.4).
fn lossless(descriptor: &mut Descriptor<'_, '_>, size_bits: u32) -> Result<(), Stop> {
  let bytes = descriptor.component(size_bits)?; // nuExSSXLLFsize
  if descriptor.synchronization(bytes)? {
    // bExSSXLLSyncPresent
    descriptor.promise(LOSSLESS_SYNCHRONIZATION_BITS.saturating_add(size_bits))?;
    descriptor.skip(BUFFER_SIZE_BITS)?; // nuPeakBRCntrlBuffSzkB
    let delay = descriptor.read::<u32>(DELAY_SIZE_BITS)?.saturating_add(1); // nuBitsInitDecDly
    descriptor.promise(delay.saturating_sub(1))?;
    descriptor.skip(delay)?; // nuInitLLDecDlyFrames
    let offset: u64 = descriptor.read(size_bits)?; // nuExSSXLLSyncOffset
    if offset.saturating_add(SYNCHRONIZATION_WORD_BYTES) > bytes {
      return Err(Stop::Malformed);
    }
  }
  Ok(())
}
