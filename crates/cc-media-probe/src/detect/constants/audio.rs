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

//! The constants of the audio rules, each with the section of its source.

/// The units of a full run of audio frames, a choice of the proposal.
pub(crate) const FRAME_RUN: usize = 3;
/// The bytes of a 16-bit word.
pub(crate) const WORD_LENGTH: usize = 2;

/// The magic of an ADIF header (`iso-iec-13818-7.md`, section 3).
pub(crate) const ADIF_MAGIC: &[u8] = b"ADIF";
/// The bits after the magic up to the number of program configuration elements, without the copyright identifier:
/// its flag, `original_copy`, `home`, `bitstream_type`, `bitrate` and the number (Library of Congress, ADIF).
pub(crate) const ADIF_FIXED_BITS: u32 = 31;
/// The bits of the copyright identifier, where its flag is set.
pub(crate) const COPYRIGHT_IDENTIFIER_BITS: u32 = 72;

/// The bytes up to and with the `bsid`, in both syntaxes.
pub(crate) const AC3_HEADER_LENGTH: usize = 6;
/// The bits between `frmsiz` and `bsid`: `fscod`, `numblkscod`, `acmod` and `lfeon` (section E.1.2.2).
pub(crate) const ENHANCED_SKIPPED_BITS: u32 = 8;

/// The bytes of an MLP sync before `major_sync_info()` or the substream directory: `check_nibble`,
/// `access_unit_length` and `input_timing` (Dolby TrueHD description, sections 3.3 and 4.1).
pub(crate) const TRUEHD_UNIT_HEADER_LENGTH: usize = 4;
/// Where `format_sync` is, 32 bits from the access unit's start (section 3.1).
pub(crate) const TRUEHD_SYNCHRONIZATION_OFFSET: usize = 4;
/// The length of `major_sync_info()` without an extra channel meaning: 144 bits up to `substream_info`, 64 of
/// `channel_meaning()` and the 16 of `major_sync_info_CRC` (sections 3.3 and 4.3).
pub(crate) const MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH: usize = 28;
/// Where `substreams` is in `major_sync_info()`, the high nibble of its byte (section 4.2.7).
pub(crate) const SUBSTREAMS_AT: usize = 16;
/// Where `extra_channel_meaning_present` is in `major_sync_info()`, the last bit of `channel_meaning()`.
pub(crate) const CHANNEL_MEANING_EXTRA_FLAG_AT: usize = 25;
/// Its bit.
pub(crate) const CHANNEL_MEANING_EXTRA_FLAG: u8 = 0x01;
/// Where `extra_channel_meaning_length` is, the high nibble of its byte (section 4.3.10).
pub(crate) const CHANNEL_MEANING_EXTRA_LENGTH_AT: usize = 26;
/// The length of an entry of the substream directory: the three flags, a reserved bit and `substream_end_ptr`
/// (section 4.5).
pub(crate) const DIRECTORY_ENTRY_LENGTH: usize = 2;
/// `extra_substream_word`, the first bit of an entry, which adds a word to it.
pub(crate) const EXTRA_SUBSTREAM_WORD: u8 = 0x80;

/// The bytes of the core header up to `FSIZE` in 16-bit words: 60 bits.
pub(crate) const DTS_HEADER_LENGTH: usize = 8;
/// The same in 14-bit words stored least significant byte first: five words of 14 bits hold the 60 (V1.2.1, section
/// 5.3), the last four in the fifth word's second byte.
pub(crate) const DTS_FOURTEEN_HEADER_LENGTH: usize = 10;
/// The same in 14-bit words stored most significant byte first, whose fifth word's first byte holds its six most
/// significant bits, the last four of the 60 among them.
pub(crate) const DTS_FOURTEEN_BIG_HEADER_LENGTH: usize = 9;
/// The most bytes of bitstream that a header's stored bytes hold: the ten of the longest, in 16-bit words.
pub(crate) const DTS_LONGEST_BITSTREAM: usize = 10;
/// The bits of the bitstream that a 14-bit word holds, its least significant (V1.2.1, section 5.3).
pub(crate) const FOURTEEN_BITS: u32 = 14;
/// Those bits of a 16-bit word.
pub(crate) const FOURTEEN_MASK: u16 = 0x3FFF;
/// The bits of `FTYPE` and `SHORT`.
pub(crate) const DTS_FRAME_TYPE_BITS: u32 = 6;
/// `FTYPE` and `SHORT` of a normal frame, "0x7ffe8001 + 0x3f for normal frame" (V1.2.1, section 5.3).
pub(crate) const DTS_NORMAL_FRAME: u32 = 0x3F;
/// The bits of `CPF` and `NBLKS`.
pub(crate) const DTS_CORE_FIELDS_BITS: u32 = 8;
/// The bytes of the substream header up to `nuExtSSFsize` where `bHeaderSizeType` is 1: 75 bits.
pub(crate) const DTS_SUBSTREAM_HEADER_LENGTH: usize = 10;
/// The same where `bHeaderSizeType` is 0: 67 bits.
pub(crate) const DTS_SMALL_SUBSTREAM_HEADER_LENGTH: usize = 9;
