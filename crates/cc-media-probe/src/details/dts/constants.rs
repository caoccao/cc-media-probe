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

//! The widths and codes of the DTS core frame header, the extension substream header with its audio asset
//! descriptors, and `ddts`, which the header parser and the details' reading share (ETSI TS 102 114 V1.6.1, sections
//! 5.4.2, 7.5.2 and 7.5.3, annex E section E.2.2.3).

/// The bits of `FTYPE` (section 5.4.2, table 5-1).
pub(crate) const FRAME_TYPE_BITS: u32 = 1;
/// The bits of `SHORT`.
pub(crate) const DEFICIT_SAMPLE_COUNT_BITS: u32 = 5;
/// The bits of `NBLKS`.
pub(crate) const SAMPLE_BLOCKS_BITS: u32 = 7;
/// The place of `FSIZE` among the core frame header's fields after `SYNC`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FRAME_SIZE_FIELD: usize = 4;
/// The bits of `AMODE`.
pub(crate) const CHANNEL_ARRANGEMENT_BITS: u32 = 6;
/// The bits of `SFREQ`.
pub(crate) const SAMPLE_FREQUENCY_BITS: u32 = 4;
/// The bits of `RATE`.
pub(crate) const TRANSMISSION_RATE_BITS: u32 = 5;
/// The bits of `EXT_AUDIO_ID`.
pub(crate) const EXTENSION_AUDIO_DESCRIPTOR_BITS: u32 = 3;
/// The bits of `LFF`.
pub(crate) const LOW_FREQUENCY_EFFECTS_BITS: u32 = 2;
/// The bits of `HCRC`, present where `CPF` is 1.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const HEADER_CRC_BITS: u32 = 16;
/// The bits of `VERNUM`.
pub(crate) const REVISION_BITS: u32 = 4;
/// The latest `VERNUM` that the present document describes: 0 to 7 are compatible with it, 8 to 15 not (table 5-16).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LATEST_REVISION: u8 = 7;
/// The fields after `VERNUM`: `CHIST`, `PCMR`, `SUMF`, `SUMS` and `DIALNORM`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FIELDS_AFTER_REVISION: usize = 5;
/// The bits of `CHIST`.
pub(crate) const COPY_HISTORY_BITS: u32 = 2;
/// The bits of `PCMR`.
pub(crate) const SOURCE_RESOLUTION_BITS: u32 = 3;
/// The bits of `DIALNORM` or `UNSPEC`.
pub(crate) const DIALOG_NORMALIZATION_BITS: u32 = 4;

/// The bytes of `nCRC16ExtSSHeader`, which end the extension substream's header (section 7.5.2, table 7-2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CHECK_BYTES: u32 = 2;
/// The place of `nuExtSSHeaderSize` among the extension substream header's fields of fixed places after
/// `SYNCEXTSSH`, from `nExtSSIndex` (table 7-2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const HEADER_SIZE_FIELD: usize = 2;
/// The place of `nuExtSSFsize` among them.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAM_SIZE_FIELD: usize = 3;
/// The place of `bStaticFieldsPresent` among them.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STATIC_FLAG_FIELD: usize = 4;
/// The place of `nuNumAssets` among the fields after the frame duration, after `nuNumAudioPresnt`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const ASSET_COUNT_PLACE: usize = 1;
/// The bits of `nuRefClockCode` (section 7.5.2, table 7-2).
pub(crate) const REFERENCE_CLOCK_BITS: u32 = 2;
/// The bits of the code of `nuExSSFrameDurationCode`.
pub(crate) const FRAME_DURATION_BITS: u32 = 3;
/// The bits of `nuTimeStamp` and `nLSB`, present where `bTimeStampFlag` is 1.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const TIME_STAMP_BITS: u32 = 36;
/// The bits of `nuNumAudioPresnt` and of `nuNumAssets`, each one less than its count.
pub(crate) const COUNT_BITS: u32 = 3;
/// The most audio presentations and the most audio assets of an extension substream (section 7.5.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_ENTRIES: usize = 8;
/// The bits of an `nuActiveAssetMask`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const ACTIVE_ASSET_MASK_BITS: u32 = 8;
/// The bits of `nuMixMetadataAdjLevel`, of the code of `nuBits4MixOutMask` and of `nuNumMixOutConfigs`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MIXING_FIELD_BITS: u32 = 2;
/// The static fields of the header through its counts where `bTimeStampFlag` is clear: `nuRefClockCode`,
/// `nuExSSFrameDurationCode`, the flag, `nuNumAudioPresnt` and `nuNumAssets`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STATIC_HEAD_BITS: u32 = REFERENCE_CLOCK_BITS + FRAME_DURATION_BITS + 1 + COUNT_BITS + COUNT_BITS;
/// The mixing configurations' fields at least where `bMixMetadataEnbl` is set: `nuMixMetadataAdjLevel`,
/// `nuBits4MixOutMask`, `nuNumMixOutConfigs` and one `nuMixOutChMask` of the fewest bits.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MIXING_LEAST_BITS: u32 = MIXING_FIELD_BITS + MIXING_FIELD_BITS + MIXING_FIELD_BITS + MASK_SIZE_STEP;
/// The bits of `nuBcCoreExtSSIndex`.
pub(crate) const CORE_SUBSTREAM_INDEX_BITS: u32 = 2;
/// The bits of `nuBcCoreAssetIndex`.
pub(crate) const CORE_ASSET_INDEX_BITS: u32 = 3;
/// The indices of a backward-compatible core, which a set `bBcCorePresent` makes due.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CORE_INDICES_BITS: u32 = CORE_SUBSTREAM_INDEX_BITS + CORE_ASSET_INDEX_BITS;

/// The bits of `nuAssetDescriptFsize` (section 7.5.3, table 7-5).
pub(crate) const DESCRIPTOR_SIZE_BITS: u32 = 9;
/// The bits of `nuAssetIndex`.
pub(crate) const ASSET_INDEX_BITS: u32 = 3;
/// The bits of `nuAssetTypeDescriptor`.
pub(crate) const TYPE_DESCRIPTOR_BITS: u32 = 4;
/// The bits of `LanguageDescriptor`.
pub(crate) const LANGUAGE_BITS: u32 = 24;
/// The bits of `nuBitResolution`, one less than the resolution.
pub(crate) const BIT_RESOLUTION_BITS: u32 = 5;
/// The bits of `nuMaxSampleRate`.
pub(crate) const MAXIMUM_SAMPLE_RATE_BITS: u32 = 4;
/// The bits of `nuTotalNumChs`, one less than the channels.
pub(crate) const CHANNELS_BITS: u32 = 8;
/// The channels above which an asset of one-to-one channels states `bEmbeddedStereoFlag`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EMBEDDED_STEREO_ABOVE: u8 = 2;
/// The channels above which it states `bEmbeddedSixChFlag`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EMBEDDED_SIX_CHANNELS_ABOVE: u8 = 6;
/// The bits of the code of `nuNumBits4SAMask`, whose width is (code + 1) × 4.
pub(crate) const MASK_SIZE_CODE_BITS: u32 = 2;
/// The bits that each step of the code of `nuNumBits4SAMask` and of `nuBits4MixOutMask` adds: a mask takes
/// (code + 1) × 4 bits.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MASK_SIZE_STEP: u32 = 4;
/// The bits of `nuRepresentationType`.
pub(crate) const REPRESENTATION_TYPE_BITS: u32 = 3;
/// The bits of `nuNumSpkrRemapSets`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const REMAPPING_SETS_BITS: u32 = 3;
/// The flags of the per stream static metadata before `nuBitResolution`: `bAssetTypeDescrPresent`,
/// `bLanguageDescrPresent` and `bInfoTextPresent`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STATIC_FLAG_BITS: u32 = 3;
/// The bits that a set `bOne2OneMapChannels2Speakers` makes due at least, `bSpkrMaskEnabled` and
/// `nuNumSpkrRemapSets`, against `nuRepresentationType` where it is clear.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MAPPED_BITS: u32 = 1 + REMAPPING_SETS_BITS;
/// The per stream static metadata that every descriptor whose header states it has at least: its flags, the bit
/// resolution, the maximum sample rate, the channels, `bOne2OneMapChannels2Speakers`, and `nuRepresentationType`,
/// which takes fewer bits than the branch of a set flag.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STATIC_LEAST_BITS: u32 =
  STATIC_FLAG_BITS + BIT_RESOLUTION_BITS + MAXIMUM_SAMPLE_RATE_BITS + CHANNELS_BITS + 1 + REPRESENTATION_TYPE_BITS;
/// The flags of the dynamic metadata that every descriptor has, `bDRCCoefPresent` and `bDialNormPresent` (section
/// 7.5.3.3, table 7-6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const DYNAMIC_FLAG_BITS: u32 = 2;
/// The bits of `nuCodingMode` (section 7.5.3.4, table 7-7).
pub(crate) const CODING_MODE_BITS: u32 = 2;
/// The coding mode that may hold several coding components, with `nuCoreExtensionMask` (table 7-14).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const COMPONENT_MODE: u8 = 0;
/// The lossless coding mode without a constant-rate component (table 7-14).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LOSSLESS_MODE: u8 = 1;
/// The low bit-rate coding mode (table 7-14).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LOW_BIT_RATE_MODE: u8 = 2;
/// The bits of `nuCoreExtensionMask`.
pub(crate) const EXTENSION_MASK_BITS: u32 = 12;
/// `DTS_EXSUB_STREAM_XLL`, the lossless extension in the extension substream (table 7-15).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LOSSLESS_COMPONENT: u16 = 0x200;
/// The bits of `nuDTSHDStreamID`.
pub(crate) const STREAM_IDENTIFIER_BITS: u32 = 3;
/// The flags that every asset descriptor has after its navigation data, `bDecodeAssetInSecondaryDecoder` and
/// `bDRCMetadataRev2Present` (table 7-7).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const DECODER_FLAG_BITS: u32 = 2;
/// The bits that every asset descriptor has: `nuAssetDescriptFsize`, `nuAssetIndex`, the dynamic metadata's flags,
/// `nuCodingMode` and mode 0's `nuCoreExtensionMask`, the fewest bits of a mode's navigation data, and the flags
/// after them (tables 7-5 to 7-7).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const DESCRIPTOR_LEAST_BITS: u32 = DESCRIPTOR_SIZE_BITS
  + ASSET_INDEX_BITS
  + DYNAMIC_FLAG_BITS
  + CODING_MODE_BITS
  + EXTENSION_MASK_BITS
  + DECODER_FLAG_BITS;
/// `DTS_EXSUB_STREAM_CORE`, the core in the extension substream (table 7-15).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAM_CORE: u16 = 0x010;
/// `DTS_EXSUB_STREAM_XBR`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAM_BIT_RATE: u16 = 0x020;
/// `DTS_EXSUB_STREAM_XXCH`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAM_CHANNELS: u16 = 0x040;
/// `DTS_EXSUB_STREAM_X96`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAM_X96: u16 = 0x080;
/// `DTS_EXSUB_STREAM_LBR`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAM_LOW_BIT_RATE: u16 = 0x100;
/// The coding components of `nuCoreExtensionMask` in the extension substream, whose sizes it states, each of at least
/// a byte of the asset's data: the core, XBR, XXCH, X96, LBR and XLL.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSTREAM_COMPONENTS: u16 = 0x3F0;
/// `RESERVED_1`, which adds 16 bits and makes a decoder ignore the asset's components.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RESERVED_FIRST: u16 = 0x400;
/// `RESERVED_2`, likewise.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RESERVED_SECOND: u16 = 0x800;
/// The bits of the size of a coding component other than X96 and XLL in the extension substream, one less than its
/// bytes (table 7-7).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const COMPONENT_SIZE_BITS: u32 = 14;
/// The size of the core or the low bit-rate component with its synchronization flag.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SYNCHRONIZED_COMPONENT_BITS: u32 = COMPONENT_SIZE_BITS + 1;
/// The bits of `nuExSSX96Fsize`, one less than its bytes.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const X96_SIZE_BITS: u32 = 12;
/// The bits that each reserved component of `nuCoreExtensionMask` adds.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RESERVED_COMPONENT_BITS: u32 = 16;
/// The bits of `nuAuxCodecID`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const AUXILIARY_CODEC_BITS: u32 = 8;
/// The fields of coding mode 3: `nuExSSAuxFsize`, `nuAuxCodecID` and `bExSSAuxSyncPresent`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const AUXILIARY_LEAST_BITS: u32 = COMPONENT_SIZE_BITS + AUXILIARY_CODEC_BITS + 1;

/// The bits of `DTSSamplingFrequency`, `maxBitrate` and `avgBitrate` (annex E section E.2.2.3.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const BOX_WORD_BITS: u32 = 32;
/// The bits of `pcmSampleDepth`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SAMPLE_DEPTH_BITS: u32 = 8;
/// The bits of `FrameDuration`.
pub(crate) const BOX_FRAME_DURATION_BITS: u32 = 2;
/// The bits of `StreamConstruction`.
pub(crate) const STREAM_CONSTRUCTION_BITS: u32 = 5;
/// The bits of `CoreLayout`.
pub(crate) const CORE_LAYOUT_BITS: u32 = 6;
/// The bits of `CoreSize`.
pub(crate) const CORE_SIZE_BITS: u32 = 14;
/// The bits of the box's `RepresentationType`.
pub(crate) const BOX_REPRESENTATION_TYPE_BITS: u32 = 3;
/// The bits of `ChannelLayout`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CHANNEL_LAYOUT_BITS: u32 = 16;
/// The bits of the box's `Reserved`, which are set to 0.
pub(crate) const BOX_RESERVED_BITS: u32 = 5;
/// The message of a presentation or asset record with a field wider than its syntax element (`json-output.md` section
/// 8.6).
#[cfg(feature = "serde")]
pub(crate) const RECORD_MESSAGE: &str =
  "a field of a DTS presentation or asset record exceeds the bits of its syntax element";
