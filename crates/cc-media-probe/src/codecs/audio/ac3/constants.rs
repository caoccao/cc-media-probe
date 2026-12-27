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

//! The constants of the AC-3 and E-AC-3 headers, each with the section of ETSI TS 102 366 that defines it.

use crate::codecs::CodecFinding;
use crate::model::Speaker::{
  BackCenter, BackLeft, BackRight, FrontCenter, FrontLeft, FrontLeftOfCenter, FrontRight, FrontRightOfCenter,
  LowFrequency, LowFrequency2, SideLeft, SideRight, SurroundDirectLeft, SurroundDirectRight, TopCenter,
  VerticalHeightFrontCenter, VerticalHeightFrontLeft, VerticalHeightFrontRight, VerticalHeightSurroundLeft,
  VerticalHeightSurroundRight, WideLeft, WideRight,
};

/// The header's fields in the fixed continuation (plan section 7.4): program 0's substreams and the walk's place.
pub(super) const CHARGE: usize = 448;
/// The bytes from `crc1` or `strmtyp` to `bsid`, whose syntax `bsid` gives (sections 4.3 and E.1.2.2).
pub(super) const MIDDLE_BYTES: usize = 3;
/// The bits of `compr` and `compr2`, and of `langcod` and `langcod2` (sections 4.4.2.10 and 4.4.2.12).
pub(super) const BYTE_FIELD_BITS: u32 = 8;
/// The bits of `mixlevel` and `roomtyp` together (sections 4.4.2.14 and 4.4.2.15).
pub(super) const PRODUCTION_BITS: u32 = 7;
/// The bits of `mixlevel`, `roomtyp` and `adconvtyp` together in E-AC-3's informational metadata (section E.1.2.2).
pub(super) const ENHANCED_PRODUCTION_BITS: u32 = 8;
/// The bits of `timecod1` and `timecod2`, and of Annex D's `xbsi1` and `xbsi2` fields in their place (section 4.3.2,
/// annex D section D.1.2).
pub(super) const TIMECODE_BITS: u32 = 14;
/// The bits of `addbsil` (section 4.4.2.30).
pub(super) const ADDITIONAL_LENGTH_BITS: u32 = 6;
/// The bits of each of `ltrtcmixlev`, `lorocmixlev`, `ltrtsurmixlev` and `lorosurmixlev` (section E.1.2.2).
pub(super) const MIX_LEVEL_CODE_BITS: u32 = 3;
/// The bits of `lfemixlevcod` (section E.1.3.1.11).
pub(super) const LOW_FREQUENCY_MIX_BITS: u32 = 5;
/// The bits of `pgmscl`, `pgmscl2` and `extpgmscl` (sections E.1.3.1.13 to E.1.3.1.17).
pub(super) const PROGRAM_SCALE_BITS: u32 = 6;
/// The bits of mixing option 2: `premixcmpsel`, `drcsrc` and `premixcmpscl` (section E.1.2.2).
pub(super) const SECOND_MIXING_BITS: u32 = 5;
/// The `mixdef` of mixing option 3 (section E.1.2.2).
pub(super) const THIRD_MIXING_OPTION: u8 = 2;
/// The bits of mixing option 3's `mixdata` (section E.1.2.2).
pub(super) const THIRD_MIXING_BITS: u32 = 12;
/// The bits of `mixdeflen` (section E.1.3.1.22).
pub(super) const MIXING_LENGTH_BITS: u32 = 5;
/// The bytes that `mixdeflen` adds to its mixing data: 0 to 31 give 2 to 33 bytes (section E.1.3.1.22).
pub(super) const MIXING_LENGTH_OFFSET: u32 = 2;
/// The bits of `panmean` and `paninfo` together (section E.1.2.2).
pub(super) const PAN_BITS: u32 = 14;
/// The bits of `blkmixcfginfo` (section E.1.2.2).
pub(super) const BLOCK_MIXING_BITS: u32 = 5;
/// The audio blocks of each `numblkscod` (table E.1.3).
pub(super) const BLOCKS: [u32; 4] = [1, 2, 3, 6];
/// The bits per second of a kilobit, the unit of `bit_rate_code` (section F.4.2.7).
pub(super) const KILOBIT: u64 = 1000;

/// The speakers of each `acmod`, in the order of its channel array (table 4.3): its surround pair `Ls` and `Rs` at the
/// sides, as the TrueHD description equates `Ls` with ITU-R BS.2051's `SiL` (`dolby-truehd-bitstream` 1.4), and its
/// single surround channel `S` at the back center, `Cs` of annex I; the 1+1 mode, two independent programs, has none
/// (the maintainer's choice at plan Phase 4, task 5).
pub(super) const MODE_SPEAKERS: [&[crate::model::Speaker]; 8] = [
  &[],
  &[FrontCenter],
  &[FrontLeft, FrontRight],
  &[FrontLeft, FrontCenter, FrontRight],
  &[FrontLeft, FrontRight, BackCenter],
  &[FrontLeft, FrontCenter, FrontRight, BackCenter],
  &[FrontLeft, FrontRight, SideLeft, SideRight],
  &[FrontLeft, FrontCenter, FrontRight, SideLeft, SideRight],
];
/// The channels of the 1+1 mode, `Ch1` and `Ch2` (table 4.3).
pub(super) const DUAL_MONO_CHANNELS: usize = 2;
/// The low frequency effects channel that `lfeon` adds after the channels of `acmod` (section 4.4.2.7).
pub(super) const LOW_FREQUENCY_SPEAKER: &[crate::model::Speaker] = &[LowFrequency];
/// The speakers of each bit of `chanmap`, from bit 0, the most significant (table E.1.4): `Lrs/Rrs` and `Cs` at the
/// back, and the locations that no WAVE flag names as speakers of their own.
pub(super) const CHANNEL_MAP_SPEAKERS: [&[crate::model::Speaker]; 16] = [
  &[FrontLeft],
  &[FrontCenter],
  &[FrontRight],
  &[SideLeft],
  &[SideRight],
  &[FrontLeftOfCenter, FrontRightOfCenter],
  &[BackLeft, BackRight],
  &[BackCenter],
  &[TopCenter],
  &[SurroundDirectLeft, SurroundDirectRight],
  &[WideLeft, WideRight],
  &[VerticalHeightFrontLeft, VerticalHeightFrontRight],
  &[VerticalHeightFrontCenter],
  &[VerticalHeightSurroundLeft, VerticalHeightSurroundRight],
  &[LowFrequency2],
  &[LowFrequency],
];
/// The speakers of each bit of `chan_loc`, from bit 0 (table F.6.1), which names the locations of table E.1.4.
pub(super) const CHANNEL_LOCATION_SPEAKERS: [&[crate::model::Speaker]; 9] = [
  &[FrontLeftOfCenter, FrontRightOfCenter],
  &[BackLeft, BackRight],
  &[BackCenter],
  &[TopCenter],
  &[SurroundDirectLeft, SurroundDirectRight],
  &[WideLeft, WideRight],
  &[VerticalHeightFrontLeft, VerticalHeightFrontRight],
  &[VerticalHeightFrontCenter],
  &[LowFrequency2],
];

/// A reserved `fscod` gives no sample rate (tables 4.1 and E.1.2).
pub(super) const AC3_RATE: CodecFinding =
  CodecFinding::Warning("ac3.sample_rate_code", "the AC-3 sample rate code is reserved");
/// A `frmsizecod` past table 4.13 gives no frame length.
pub(super) const AC3_SIZE: CodecFinding =
  CodecFinding::Warning("ac3.frame_size_code", "the AC-3 frame size code is not defined");
/// A `bit_rate_code` past table F.4.1 gives no nominal rate.
pub(super) const AC3_BIT_RATE: CodecFinding =
  CodecFinding::Warning("ac3.bit_rate_code", "the AC-3 bit rate code is not defined");
/// A reserved `fscod` of an E-AC-3 stream gives no sample rate (tables 4.1 and E.1.2).
pub(super) const ENHANCED_RATE: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.sample_rate_code",
  "the E-AC-3 sample rate code is reserved",
);
/// An E-AC-3 stream's AC-3 syncframe of `bsid` 9 or 10, which its decoders do not decode (section E.1.3.1.6).
pub(super) const ENHANCED_IDENTIFICATION: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.bit_stream_identification",
  "an AC-3 syncframe in an E-AC-3 stream has a bsid of 9 or 10",
);
/// A channel map whose locations do not number the dependent substream's coded channels (section E.1.3.1.8).
pub(super) const ENHANCED_CHANNEL_MAP: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.channel_map",
  "the channel map does not match the coded channels of its substream",
);
/// A `frmsizecod` past table 4.13 of an AC-3 syncframe in an E-AC-3 stream gives no frame length.
pub(super) const ENHANCED_SIZE: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.frame_size_code",
  "the frame size code of an AC-3 syncframe in an E-AC-3 stream is not defined",
);
/// A dependent substream whose `fscod` differs from its independent substream's (section E.1.3.1.2).
pub(super) const DEPENDENT_RATE: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.dependent_sample_rate_code",
  "a dependent substream has another sample rate than its independent substream",
);
/// A dependent substream whose number of audio blocks differs from its independent substream's, six for an AC-3
/// syncframe (sections 4.1 and E.1.3.1.2).
pub(super) const DEPENDENT_BLOCKS: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.dependent_block_count_code",
  "a dependent substream has another number of blocks than its independent substream",
);
/// An independent substream whose `fscod` differs from independent substream 0's (section E.1.3.1.2).
pub(super) const INDEPENDENT_RATE: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.independent_sample_rate_code",
  "an independent substream has another sample rate than independent substream 0",
);
/// The most dependent substreams that one independent substream has (section E.1.3.1.2).
pub(super) const PROGRAM_DEPENDENTS: u8 = 8;
/// An entry of the E-AC-3 specific box with more dependent substreams than an independent substream has (sections
/// E.1.3.1.2 and F.6.2.12).
pub(super) const ENHANCED_DEPENDENTS: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.dependent_substreams",
  "an independent substream has more than the 8 dependent substreams that it may have",
);
/// The most channels that one program renders (section E.2.8.2).
pub(super) const PROGRAM_CHANNELS: u64 = 16;
/// Program 0 with more channels than one program renders (section E.2.8.2).
pub(super) const ENHANCED_CHANNELS: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.channel_count",
  "program 0 has more than the 16 channels that one program renders",
);
/// Reserved bits of the AC-3 specific box that are not 0 (section F.4.2.8).
pub(super) const AC3_RESERVED: CodecFinding =
  CodecFinding::Warning("ac3.reserved", "the reserved bits of the AC-3 specific box must be 0");
/// Reserved bits of an entry of the E-AC-3 specific box that are not 0 (sections F.6.2.6 and F.6.2.11).
pub(super) const ENHANCED_RESERVED: CodecFinding = CodecFinding::Warning(
  "enhanced_ac3.reserved",
  "the reserved bits of an E-AC-3 specific box entry must be 0",
);
