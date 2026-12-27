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

//! The constants of AC-3 and E-AC-3 syncframes, each with the section of ETSI TS 102 366 that defines it.

/// The `syncword` of AC-3 and E-AC-3, 0x0B77 (section 4.4.1.1).
pub(crate) const AC3_SYNCHRONIZATION: u32 = 0x0B77;
/// The bits of the `syncword`.
pub(crate) const AC3_SYNCHRONIZATION_BITS: u32 = 16;
/// The bits of `crc1`, which follows the `syncword` in an AC-3 syncframe (section 4.3.1).
pub(crate) const CRC_BITS: u32 = 16;
/// The bits of `bsid`, at the same position in both syntaxes (sections 4.3.2 and E.1.2.2).
pub(crate) const AC3_BSID_BITS: u32 = 5;
/// The largest `bsid` of AC-3: 8 in section 4.4.2.1, and 9 and 10 for the sample rates that the Matroska codec mapping
/// halves and quarters (`ietf-draft-cellar-codec` sections 3.4.12 and 3.4.13), which the maintainer chose to read in
/// every carriage at the second review of plan Phase 4, task 2.
pub(crate) const LARGEST_AC3_BSID: u32 = 10;
/// The largest `bsid` of an AC-3 syncframe in an E-AC-3 stream, whose decoders do not decode 9 or 10 (annex E,
/// section E.1.3.1.6).
pub(crate) const LARGEST_ENHANCED_STREAM_AC3_BSID: u32 = 8;
/// The smallest `bsid` of E-AC-3 (annex E, section E.1.3.1.6).
pub(crate) const SMALLEST_ENHANCED_BSID: u32 = 11;
/// The largest `bsid` of E-AC-3 that a decoder of this version decodes.
pub(crate) const LARGEST_ENHANCED_BSID: u32 = 16;
/// The bits of `fscod` (sections 4.4.1.3 and E.1.3.1.4).
pub(crate) const AC3_RATE_BITS: u32 = 2;
/// The reserved `fscod`.
pub(crate) const AC3_RESERVED_RATE: u32 = 3;
/// The `fscod` of 44.1 kHz, whose odd codes add a word.
pub(crate) const AC3_ODD_RATE: u32 = 1;
/// The bits of `frmsizecod` (section 4.4.1.4).
pub(crate) const AC3_CODE_BITS: u32 = 6;
/// The bits of `strmtyp` (section E.1.3.1.1).
pub(crate) const STREAM_TYPE_BITS: u32 = 2;
/// The reserved `strmtyp`.
pub(crate) const RESERVED_STREAM_TYPE: u32 = 3;
/// The bits of `substreamid` (section E.1.3.1.2).
pub(crate) const SUBSTREAM_BITS: u32 = 3;
/// The bits of `frmsiz` (section E.1.3.1.3).
pub(crate) const ENHANCED_SIZE_BITS: u32 = 11;
/// The bytes of a 16-bit word, the unit of every syncframe size (sections 4.4.1.4 and E.1.3.1.3).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const WORD_BYTES: usize = 2;

/// The 16-bit words of an AC-3 syncframe of an even `frmsizecod`, by half that code, at the sample rates of `fscod`
/// 0, 1 and 2, 48, 44.1 and 32 kHz; an odd code adds one word at 44.1 kHz (table 4.13).
pub(crate) const AC3_FRAME_WORDS: [[u32; 3]; 19] = [
  [64, 69, 96],
  [80, 87, 120],
  [96, 104, 144],
  [112, 121, 168],
  [128, 139, 192],
  [160, 174, 240],
  [192, 208, 288],
  [224, 243, 336],
  [256, 278, 384],
  [320, 348, 480],
  [384, 417, 576],
  [448, 487, 672],
  [512, 557, 768],
  [640, 696, 960],
  [768, 835, 1152],
  [896, 975, 1344],
  [1024, 1114, 1536],
  [1152, 1253, 1728],
  [1280, 1393, 1920],
];

/// The nominal bit rate in kilobits per second of each row of table 4.13, by half the `frmsizecod`, which is also the
/// `bit_rate_code` of the AC-3 specific box (annex F, table F.4.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const NOMINAL_KILOBITS: [u32; 19] = [
  32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 448, 512, 576, 640,
];

/// The sample rates in hertz of `fscod` 0, 1 and 2 (tables 4.1 and E.1.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SAMPLE_RATES: [u32; 3] = [48_000, 44_100, 32_000];
/// The `bsid` that the Matroska codec mapping gives half the `fscod` rate (`ietf-draft-cellar-codec` section 3.4.12).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const HALF_RATE_BSID: u32 = 9;
/// The divisor of each `bsid` above 8 up to 10, by `bsid` - 9 (`ietf-draft-cellar-codec` sections 3.4.12 and 3.4.13).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RATE_DIVISORS: [u32; 2] = [2, 4];
