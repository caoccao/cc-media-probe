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

//! The widths and codes of the bit stream information that the AC-3 and E-AC-3 headers share (ETSI TS 102 366,
//! sections 4.3.2 and 4.4.2, annex E section E.1.2.2, annex F sections F.4 and F.6).

/// The bits of `bsmod` (section 4.4.2.2).
pub(crate) const BIT_STREAM_MODE_BITS: u32 = 3;
/// The bits of `acmod` (section 4.4.2.3).
pub(crate) const AUDIO_CODING_MODE_BITS: u32 = 3;
/// The bits of `dialnorm` and `dialnorm2` (sections 4.4.2.8 and 4.4.2.17).
pub(crate) const DIALOGUE_NORMALIZATION_BITS: u32 = 5;
/// The bits of `cmixlev`, `surmixlev` and `dsurmod` (sections 4.4.2.4 to 4.4.2.6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MIX_LEVEL_BITS: u32 = 2;
/// The bits of `bit_rate_code` (section F.4.2.7).
pub(crate) const BIT_RATE_CODE_BITS: u32 = 5;
/// The reserved bits that end the AC-3 specific box (section F.4.2.8).
pub(crate) const BOX_RESERVED_BITS: u32 = 5;
/// The `acmod` of the 2/0 mode, which alone carries `dsurmod` (table 4.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STEREO_MODE: u8 = 2;
/// The `acmod` from which both surround channels exist (section E.1.2.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const BOTH_SURROUNDS: u8 = 6;
/// The bits of `dmixmod`, `dsurmod`, `dheadphonmod`, `dsurexmod` and `mixdef` (section E.1.2.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MODE_BITS: u32 = 2;
/// Two fields of the same width that the syntax reads one after the other (section E.1.2.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FIELD_PAIR: u32 = 2;
/// The `numblkscod` of six blocks (table E.1.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SIX_BLOCKS: u8 = 3;
/// The `strmtyp` of an independent substream converted from AC-3 (table E.1.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CONVERTED: u8 = 2;
/// The bit of `acmod` that marks a surround channel (section 4.4.2.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SURROUND_FLAG: u8 = 4;
/// The bits of an AC-3 syncframe from `crc1` through `bsid`, which the details keep only together: `crc1`, `fscod`,
/// `frmsizecod` and `bsid` (section 4.3).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SYNCHRONIZED_BITS: u32 = 29;
/// The bits of an E-AC-3 syncframe from `strmtyp` through `bsid`, kept together: `strmtyp`, `substreamid`, `frmsiz`,
/// `fscod`, `numblkscod`, `acmod`, `lfeon` and `bsid` (section E.1.2.2), as many as AC-3's.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const ENHANCED_SYNCHRONIZED_BITS: u32 = 29;
/// The bytes of the AC-3 specific box after its header (section F.4.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const BOX_LENGTH: usize = 3;
