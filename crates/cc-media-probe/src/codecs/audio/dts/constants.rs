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

//! The constants of the DTS header, each with the section of ETSI TS 102 114 V1.6.1 that defines it.

use crate::codecs::CodecFinding;
use crate::details::dts::constants::MIXING_FIELD_BITS;
use crate::model::Speaker::{
  self, BackCenter, BackLeft, BackRight, FrontCenter, FrontLeft, FrontLeftOfCenter, FrontRight, FrontRightOfCenter,
  LowFrequency, LowFrequency2, SideLeft, SideRight, TopBackCenter, TopBackLeft, TopBackRight, TopCenter,
  TopFrontCenter, TopFrontLeft, TopFrontRight, TopSideLeft, TopSideRight, WideLeft, WideRight,
};
use crate::utilities::dts::constants::DTS_SUBSTREAM_INDEX_BITS;

/// The header's fields in the fixed continuation (plan section 7.4): the details' values, the presentations and
/// assets, and the frame's place.
pub(super) const CHARGE: usize = 768;
/// The bytes to which an extension substream's `SYNCEXTSSH` is aligned from the frame's start, which null bytes after
/// the core substream reach (section 7.5.1).
pub(super) const ALIGNMENT: usize = 4;
/// The bits of a synchronization word after its first byte.
pub(super) const SYNCHRONIZATION_REST_BITS: u32 = 24;
/// The highest `nExtSSIndex`, the largest value of its bits (section 7.5.2, table 7-2).
pub(super) const HIGHEST_SUBSTREAM_INDEX: u8 = (1 << DTS_SUBSTREAM_INDEX_BITS) - 1;
/// The bytes of a box's `size` and `type` (`iso-iec-14496-12.md`, section 2; `iso-iec-14496-12-2015`, section 4.2),
/// which start the `ReservedBox` that a set `ReservedBoxPresent` declares (annex E, section E.2.2.3.3).
pub(super) const BOX_HEADER_BYTES: u64 = 8;
/// The `size` of a box whose `largesize` follows its `type` (`iso-iec-14496-12.md`, section 2).
pub(super) const LARGE_BOX_SIZE: u64 = 1;
/// The bits of `largesize` (`iso-iec-14496-12.md`, section 2).
pub(super) const LARGE_BOX_SIZE_BITS: u32 = 64;
/// The bytes of a box's header with `largesize` (`iso-iec-14496-12.md`, section 2).
pub(super) const LARGE_BOX_HEADER_BYTES: u64 = 16;
/// The most configurations of mixer outputs, `nuNumMixOutConfigs` (section 7.5.2).
pub(super) const MIXING_CONFIGURATIONS: usize = 4;
/// The most loudspeaker remapping sets, `nuNumSpkrRemapSets` (section 7.5.3.2).
pub(super) const REMAPPING_SETS: usize = 7;
/// The bits of `nuInfoTextByteSize`, one less than the bytes of the text.
pub(super) const INFORMATION_TEXT_SIZE_BITS: u32 = 10;
/// What a set `bInfoTextPresent` makes due at least: `nuInfoTextByteSize` and a text of one byte (table 7-5).
pub(super) const INFORMATION_TEXT_LEAST_BITS: u32 = INFORMATION_TEXT_SIZE_BITS + u8::BITS;
/// The bits of `nuNumDecCh4Remap`, one less than the channels of a remapping, and of a remapping code.
pub(super) const REMAPPING_FIELD_BITS: u32 = 5;
/// The bits of `nuDRCCode`, `nuDRC2ChDmixCode` and `nuCustomDRCCode` (section 7.5.3.3, table 7-6).
pub(super) const DYNAMIC_RANGE_BITS: u32 = 8;
/// The bits of `nuDialNormCode`.
pub(super) const DIALOG_CODE_BITS: u32 = 5;
/// The bits of `nuPostMixGainAdjCode`, of `nuMainAudioScaleCode` and of `nuMixCoeffs`.
pub(super) const MIXING_CODE_BITS: u32 = 6;
/// The bits of `nuLimit4EmbeddedDRC`.
pub(super) const DYNAMIC_RANGE_LIMIT_BITS: u32 = 3;
/// The mixing metadata that a set `bMixMetadataPresent` makes due at least: `bExternalMixFlag`,
/// `nuPostMixGainAdjCode`, `nuControlMixerDRC`, `nuLimit4EmbeddedDRC`, which has fewer bits than `nuCustomDRCCode`,
/// and `bEnblPerChMainAudioScale` (table 7-6).
pub(super) const MIXING_METADATA_BITS: u32 = 1 + MIXING_CODE_BITS + MIXING_FIELD_BITS + DYNAMIC_RANGE_LIMIT_BITS + 1;
/// The `nuControlMixerDRC` that gives `nuCustomDRCCode` in place of `nuLimit4EmbeddedDRC`.
pub(super) const CUSTOM_DYNAMIC_RANGE: u8 = 3;
/// The channels of the embedded downmix that `bEmbeddedSixChFlag` states.
pub(super) const SIX_CHANNEL_DOWNMIX: u32 = 6;
/// The channels of the embedded downmix that `bEmbeddedStereoFlag` states.
pub(super) const STEREO_DOWNMIX: u32 = 2;
/// The bits of the code of a sync distance, `nuExSSCoreSyncDistInFrames` and `nuExSSLBRSyncDistInFrames`.
pub(super) const SYNCHRONIZATION_DISTANCE_BITS: u32 = 2;
/// The bits of `nuPeakBRCntrlBuffSzkB`.
pub(super) const BUFFER_SIZE_BITS: u32 = 4;
/// The bits of `nuBitsInitDecDly`, one less than the bits of `nuInitLLDecDlyFrames`.
pub(super) const DELAY_SIZE_BITS: u32 = 5;
/// What a set `bExSSXLLSyncPresent` makes due at least before `nuExSSXLLSyncOffset`: `nuPeakBRCntrlBuffSzkB`,
/// `nuBitsInitDecDly` and `nuInitLLDecDlyFrames` of the one bit that the fewest delay bits give (table 7-7).
pub(super) const LOSSLESS_SYNCHRONIZATION_BITS: u32 = BUFFER_SIZE_BITS + DELAY_SIZE_BITS + 1;
/// The bytes of a coding component's synchronization word, which a component whose synchronization word is present
/// holds, the lossless one at `nuExSSXLLSyncOffset` (section 7.4.1, table 7-1).
pub(super) const SYNCHRONIZATION_WORD_BYTES: u64 = 4;
/// The bits of `nuExSSAuxSyncDistInFrames`.
pub(super) const AUXILIARY_DISTANCE_BITS: u32 = 3;

/// The components of `nuCoreExtensionMask` by bit (table 7-15), with the name that the profile gives each, in bit
/// order: the core substream's core, XXCH, X96 and XCH, then the extension substream's core, XBR, XXCH, X96, LBR and
/// XLL.
pub(super) const COMPONENTS: [(u16, &str); 10] = [
  (0x001, CORE_NAME),
  (0x002, "XXCH"),
  (0x004, X96_NAME),
  (0x008, "XCH"),
  (0x010, CORE_NAME),
  (0x020, "XBR"),
  (0x040, "XXCH"),
  (0x080, X96_NAME),
  (0x100, LOW_BIT_RATE_NAME),
  (0x200, LOSSLESS_NAME),
];
/// The name of a core component.
pub(super) const CORE_NAME: &str = "Core";
/// The name of the X96 extension.
pub(super) const X96_NAME: &str = "X96";
/// The name of the low bit-rate component, which coding mode 2 gives alone (table 7-14).
pub(super) const LOW_BIT_RATE_NAME: &str = "LBR";
/// The name of the lossless extension, which coding mode 1 gives alone (table 7-14).
pub(super) const LOSSLESS_NAME: &str = "XLL";
/// What joins the names of a profile's components.
pub(super) const COMPONENT_SEPARATOR: &str = "+";
/// `DTS_CORESUB_STREAM_CORE`, the core in the core substream (table 7-15).
pub(super) const CORE_SUBSTREAM_CORE: u16 = 0x001;
/// `DTS_BCCORE_XXCH`, XXCH in the core substream.
pub(super) const CORE_SUBSTREAM_CHANNELS: u16 = 0x002;
/// `DTS_BCCORE_X96`, X96 in the core substream.
pub(super) const CORE_SUBSTREAM_X96: u16 = 0x004;
/// `DTS_BCCORE_XCH`, XCH in the core substream.
pub(super) const CORE_SUBSTREAM_CENTER_SURROUND: u16 = 0x008;
/// Both reserved components.
pub(super) const RESERVED_COMPONENTS: u16 = 0xC00;
/// The components that keep the core's sampling frequency, X96 doubling it: the core substream's core with its
/// extensions, and XBR, XXCH and X96 in the extension substream (section 6.1).
pub(super) const RATE_KEEPING_COMPONENTS: u16 = 0x0EF;

/// The coding components that each `StreamConstruction` of `ddts` names, as bits of table 7-15 (annex E, table E-2),
/// from 1.
pub(super) const STREAM_CONSTRUCTIONS: [u16; 21] = [
  0x001, 0x009, 0x003, 0x005, 0x041, 0x021, 0x029, 0x023, 0x061, 0x081, 0x089, 0x083, 0x0C1, 0x201, 0x209, 0x205,
  0x200, 0x100, 0x010, 0x050, 0x210,
];

/// The `EXT_AUDIO_ID` of the XCH extension, a center surround channel (section 5.4.2, table 5-11).
pub(super) const CENTER_SURROUND_EXTENSION: u8 = 0;
/// The `EXT_AUDIO_ID` of the X96 extension.
pub(super) const X96_EXTENSION: u8 = 2;
/// The `EXT_AUDIO_ID` of the XXCH extension, channels beyond 5.1.
pub(super) const CHANNELS_EXTENSION: u8 = 6;
/// The factor by which X96 raises the core's sampling frequency, to 88.2 or 96 kHz (section 6.1).
pub(super) const X96_FACTOR: u32 = 2;
/// The core sampling frequencies that X96 doubles, 44.1 and 48 kHz.
pub(super) const X96_RATES: [u32; 2] = [44_100, 48_000];
/// The source sampling frequency of each valid `SFREQ` (table 5-5), in hertz.
pub(super) const SAMPLE_FREQUENCIES: [(u8, u32); 9] = [
  (1, 8_000),
  (2, 16_000),
  (3, 32_000),
  (6, 11_025),
  (7, 22_050),
  (8, 44_100),
  (11, 12_000),
  (12, 24_000),
  (13, 48_000),
];
/// The valid `RATE` codes: 0 to 24, and 29 for the open mode (table 5-7).
pub(super) const LARGEST_RATE: u8 = 24;
/// The `RATE` of the open mode.
pub(super) const OPEN_RATE: u8 = 29;
/// The smallest valid `NBLKS`: 0 to 4 are invalid (section 5.4.2).
pub(super) const SMALLEST_SAMPLE_BLOCKS: u8 = 5;
/// The `NBLKS` of a normal frame, whose window of 32 × (`NBLKS` + 1) samples per channel is 4,096, 2,048, 1,024, 512
/// or 256 samples, while a termination frame's may take any valid value (section 5.4.2).
pub(super) const NORMAL_SAMPLE_BLOCKS: [u8; 5] = [7, 15, 31, 63, 127];
/// The `SHORT` of a normal frame (table 5-3).
pub(super) const NORMAL_DEFICIT: u8 = 31;
/// The `FTYPE` of a normal frame (table 5-2).
pub(super) const NORMAL_FRAME: u8 = 1;
/// The `LFF` that table 5-14 calls invalid.
pub(super) const INVALID_LOW_FREQUENCY_EFFECTS: u8 = 3;
/// The valid `PCMR` codes (table 5-17).
pub(super) const SOURCE_RESOLUTIONS: [u8; 6] = [0, 1, 2, 3, 5, 6];
/// The `nuRepresentationType` codes that table 7-11 reserves, from 5.
pub(super) const RESERVED_REPRESENTATION: u8 = 5;
/// The box's `RepresentationType` codes that table E-4 defines.
pub(super) const BOX_REPRESENTATIONS: [u8; 3] = [0, 2, 3];
/// The representation types of two channels, Lt/Rt and headphone audio (tables 7-11 and E-4).
pub(super) const TWO_CHANNEL_REPRESENTATIONS: [u8; 2] = [2, 3];
/// The channels of those representations.
pub(super) const TWO_CHANNELS: u64 = 2;
/// The box's `pcmSampleDepth` values, "16 or 24 bits" (annex E section E.2.2.3.1).
pub(super) const SAMPLE_DEPTHS: [u8; 2] = [16, 24];

/// The loudspeakers of each bit of `nuSpkrActivityMask`, `nuStndrSpkrLayoutMask`, `nuMixOutChMask` and the box's
/// `ChannelLayout`, in bit order (tables 7-10 and E-5): C, L/R, Ls/Rs at the sides, LFE1, Cs, Lh/Rh, Lsr/Rsr, Ch, Oh,
/// Lc/Rc, Lw/Rw, Lss/Rss at the sides, LFE2, Lhs/Rhs, Chr and Lhr/Rhr (the maintainer's choice at plan Phase 4, task
/// 5, part 5c).
pub(super) const MASK_SPEAKERS: [&[Speaker]; 16] = [
  &[FrontCenter],
  &[FrontLeft, FrontRight],
  &[SideLeft, SideRight],
  &[LowFrequency],
  &[BackCenter],
  &[TopFrontLeft, TopFrontRight],
  &[BackLeft, BackRight],
  &[TopFrontCenter],
  &[TopCenter],
  &[FrontLeftOfCenter, FrontRightOfCenter],
  &[WideLeft, WideRight],
  &[SideLeft, SideRight],
  &[LowFrequency2],
  &[TopSideLeft, TopSideRight],
  &[TopBackCenter],
  &[TopBackLeft, TopBackRight],
];
/// The two bits of a mask that both name the side pair, Ls/Rs and Lss/Rss.
pub(super) const SIDE_PAIRS: u16 = 0x0804;
/// The speakers of each `AMODE` that table 5-4 places, in its order; the dual mono, sum-difference and four-surround
/// arrangements give the channels without positions.
pub(super) const ARRANGEMENTS: [(u8, &[Speaker]); 13] = [
  (0, &[FrontCenter]),
  (2, &[FrontLeft, FrontRight]),
  (4, &[FrontLeft, FrontRight]),
  (5, &[FrontCenter, FrontLeft, FrontRight]),
  (6, &[FrontLeft, FrontRight, BackCenter]),
  (7, &[FrontCenter, FrontLeft, FrontRight, BackCenter]),
  (8, &[FrontLeft, FrontRight, SideLeft, SideRight]),
  (9, &[FrontCenter, FrontLeft, FrontRight, SideLeft, SideRight]),
  (
    10,
    &[
      FrontLeftOfCenter,
      FrontRightOfCenter,
      FrontLeft,
      FrontRight,
      SideLeft,
      SideRight,
    ],
  ),
  (
    11,
    &[FrontCenter, FrontLeft, FrontRight, BackLeft, BackRight, TopCenter],
  ),
  (
    12,
    &[FrontCenter, BackCenter, FrontLeft, FrontRight, BackLeft, BackRight],
  ),
  (
    13,
    &[
      FrontLeftOfCenter,
      FrontCenter,
      FrontRightOfCenter,
      FrontLeft,
      FrontRight,
      SideLeft,
      SideRight,
    ],
  ),
  (
    15,
    &[
      FrontLeftOfCenter,
      FrontCenter,
      FrontRightOfCenter,
      FrontLeft,
      FrontRight,
      SideLeft,
      BackCenter,
      SideRight,
    ],
  ),
];
/// The arrangements that give their channels without positions: A + B, the sum-difference pair, and the two left and
/// two right surrounds of `AMODE` 14 (table 5-4).
pub(super) const UNPLACED_ARRANGEMENTS: [(u8, u64); 3] = [(1, 2), (3, 2), (14, 8)];
/// The low frequency effects channel that an `LFF` of 1 or 2 adds (table 5-14).
pub(super) const LOW_FREQUENCY_SPEAKER: &[Speaker] = &[LowFrequency];
/// The center surround channel that XCH adds (section 6.1).
pub(super) const CENTER_SURROUND_SPEAKER: &[Speaker] = &[BackCenter];
/// The channels of each bit of a loudspeaker mask, two for a pair (table 7-10, "Number of Channels").
pub(super) const MASK_CHANNELS: [u64; 16] = [1, 2, 2, 1, 1, 2, 2, 1, 1, 2, 2, 2, 1, 2, 1, 2];

/// A reserved `SFREQ`, which gives no sample rate (table 5-5).
pub(super) const SAMPLE_FREQUENCY: CodecFinding = CodecFinding::Warning(
  "dts.sample_frequency",
  "the DTS core sampling frequency code is invalid",
);
/// A `RATE` that table 5-7 calls invalid.
pub(super) const TRANSMISSION_RATE: CodecFinding = CodecFinding::Warning(
  "dts.transmission_rate",
  "the DTS core transmission rate code is invalid",
);
/// An `NBLKS` of 0 to 4, which section 5.4.2 calls invalid, or a normal frame's of another value than its window
/// sizes allow.
pub(super) const SAMPLE_BLOCKS: CodecFinding = CodecFinding::Warning(
  "dts.sample_blocks",
  "the DTS core frame's number of sample blocks is invalid for its frame type",
);
/// A `SHORT` that does not fit `FTYPE`: 31 is a normal frame's, 0 to 30 a termination frame's (table 5-3).
pub(super) const DEFICIT_SAMPLE_COUNT: CodecFinding = CodecFinding::Warning(
  "dts.deficit_sample_count",
  "the DTS core deficit sample count does not fit the frame type",
);
/// Reserved bits whose value TS 102 114 states hold another: the core's `FixedBit` and the box's `Reserved`, 0.
pub(super) const RESERVED: CodecFinding = CodecFinding::Warning(
  "dts.reserved",
  "reserved bits of the DTS header do not hold their stated values",
);
/// An `LFF` of 3, which table 5-14 calls invalid: the channels are withheld.
pub(super) const LOW_FREQUENCY_EFFECTS: CodecFinding = CodecFinding::Warning(
  "dts.low_frequency_effects",
  "the DTS core low frequency effects flag is invalid",
);
/// A `PCMR` that table 5-17 calls invalid.
pub(super) const SOURCE_RESOLUTION: CodecFinding = CodecFinding::Warning(
  "dts.source_resolution",
  "the DTS core source PCM resolution code is invalid",
);
/// Extension audio of an `EXT_AUDIO_ID` that table 5-11 reserves: the channels and the rate are withheld.
pub(super) const EXTENSION_AUDIO: CodecFinding = CodecFinding::Warning(
  "dts.extension_audio",
  "the DTS core carries extension audio of a reserved type",
);
/// A loudspeaker mask that sets both side pairs, Ls/Rs and Lss/Rss: the layout is withheld (the maintainer's choice at
/// plan Phase 4, task 5, part 5c).
pub(super) const SPEAKER_MASK: CodecFinding = CodecFinding::Warning(
  "dts.speaker_mask",
  "the DTS loudspeaker mask places two pairs of channels at the sides",
);
/// An asset whose loudspeaker mask names other channels than `nuTotalNumChs` states: the layout is withheld.
pub(super) const CHANNEL_COUNT: CodecFinding = CodecFinding::Warning(
  "dts.channel_count",
  "the channels of the DTS loudspeaker mask differ from the asset's channel count",
);
/// An asset whose `nuCoreExtensionMask` sets a bit that table 7-15 reserves, whose components a decoder ignores.
pub(super) const CODING_COMPONENTS: CodecFinding = CodecFinding::Warning(
  "dts.coding_components",
  "the DTS asset's coding components include a reserved component",
);
/// A representation type that table 7-11 or E-4 reserves.
pub(super) const REPRESENTATION_TYPE: CodecFinding =
  CodecFinding::Warning("dts.representation_type", "the DTS representation type is reserved");
/// A `StreamConstruction` that table E-2 does not list.
pub(super) const STREAM_CONSTRUCTION: CodecFinding = CodecFinding::Warning(
  "dts.stream_construction",
  "the DTS stream construction is not one that table E-2 lists",
);
/// A `pcmSampleDepth` other than 16 or 24: no bit depth is given.
pub(super) const SAMPLE_DEPTH: CodecFinding = CodecFinding::Warning(
  "dts.pcm_sample_depth",
  "the DTS PCM sample depth is neither 16 nor 24 bits",
);
