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

//! The constants of the audio rules, each with the section of its source.

/// The units of a full run of audio frames, a choice of the proposal.
pub(crate) const FRAME_RUN: usize = 3;
/// The bytes of a 16-bit word.
pub(crate) const WORD_LENGTH: usize = 2;

/// The length of an MPEG audio header (`iso-iec-11172-3.md`, section 2).
pub(crate) const MPEG_AUDIO_HEADER_LENGTH: usize = 4;
/// The bits of the frame sync, all ones.
pub(crate) const MPEG_AUDIO_SYNCHRONIZATION_BITS: u32 = 11;
/// The frame sync.
pub(crate) const MPEG_AUDIO_SYNCHRONIZATION: u32 = 0x7FF;
/// The bits of the version.
pub(crate) const VERSION_BITS: u32 = 2;
/// The version of MPEG-1.
pub(crate) const MPEG_ONE: u32 = 3;
/// The version of MPEG-2.
pub(crate) const MPEG_TWO: u32 = 2;
/// The bits of the layer.
pub(crate) const LAYER_BITS: u32 = 2;
/// Layer I.
pub(crate) const LAYER_ONE: u32 = 3;
/// Layer II.
pub(crate) const LAYER_TWO: u32 = 2;
/// Layer III.
pub(crate) const LAYER_THREE: u32 = 1;
/// The reserved layer.
pub(crate) const LAYER_RESERVED: u32 = 0;
/// The bits of the bit rate index.
pub(crate) const RATE_BITS: u32 = 4;
/// The smallest bit rate index of a frame of a fixed bit rate, which gives the shortest frame.
pub(crate) const SMALLEST_RATE_INDEX: u32 = 1;
/// The bit rate index of free format, which gives no length.
pub(crate) const RATE_FREE: u32 = 0;
/// The bit rate index that is not allowed.
pub(crate) const RATE_INVALID: u32 = 15;
/// The bits of the sampling rate index.
pub(crate) const SAMPLE_RATE_BITS: u32 = 2;
/// The reserved sampling rate index.
pub(crate) const SAMPLE_RATE_RESERVED: u32 = 3;
/// The bits of the channel mode, and of the emphasis.
pub(crate) const MODE_BITS: u32 = 2;
/// The bits between the channel mode and the emphasis: the mode extension, the copyright and original bits.
pub(crate) const TRAILING_BITS: u32 = 4;
/// The channel mode of a single channel.
pub(crate) const SINGLE_CHANNEL: u32 = 3;
/// The reserved emphasis.
pub(crate) const RESERVED_EMPHASIS: u32 = 2;
/// The rates of MPEG-1 Layer II valid only in single-channel mode (`iso-iec-11172-3.md`, section 3).
pub(crate) const LAYER_TWO_MONO_RATES: &[u32] = &[32, 48, 56, 80];
/// The rates of MPEG-1 Layer II that require a two-channel mode.
pub(crate) const LAYER_TWO_STEREO_RATES: &[u32] = &[224, 256, 320, 384];
/// Bits per second in a kilobit per second.
pub(crate) const RATES_PER_KILOBIT: u32 = 1000;
/// The factor of a Layer I frame's slots (`iso-iec-11172-3.md`, section 5).
pub(crate) const LAYER_ONE_FACTOR: u32 = 12;
/// The bytes of a Layer I slot.
pub(crate) const LAYER_ONE_SLOT: u32 = 4;
/// The factor of a Layer II or III frame's one-byte slots.
pub(crate) const ONE_BYTE_SLOT_FACTOR: u32 = 144;
/// The factor of a low-sampling-frequency Layer III frame (`iso-iec-13818-3.md`).
pub(crate) const LOW_RATE_LAYER_THREE_FACTOR: u32 = 72;

/// The length of the ADTS fixed and variable headers (`iso-iec-13818-7.md`, section 2).
pub(crate) const ADTS_FIXED_HEADER_LENGTH: usize = 7;
/// The length of the headers with the CRC of a protected frame.
pub(crate) const ADTS_PROTECTED_HEADER_LENGTH: usize = 9;
/// The bits of the `syncword`.
pub(crate) const ADTS_SYNCHRONIZATION_BITS: u32 = 12;
/// The `syncword`, all ones.
pub(crate) const ADTS_SYNCHRONIZATION: u32 = 0xFFF;
/// The bits of `layer`, which is 0.
pub(crate) const ADTS_LAYER_BITS: u32 = 2;
/// The bits of `profile`.
pub(crate) const ADTS_PROFILE_BITS: u32 = 2;
/// The bits of `sampling_frequency_index`.
pub(crate) const ADTS_RATE_BITS: u32 = 4;
/// The largest `sampling_frequency_index` that MPEG-4 does not reserve: 13 and 14 are reserved, and ADTS forbids
/// the escape 15.
pub(crate) const LARGEST_ADTS_RATE_INDEX: u32 = 12;
/// The `sampling_frequency_index` 12, 7,350 Hz, which MPEG-2 reserves.
pub(crate) const MPEG_TWO_RESERVED_RATE_INDEX: u32 = 12;
/// The `ID` of MPEG-2; 0 is MPEG-4.
pub(crate) const MPEG_TWO_ADTS: u32 = 1;
/// The `profile` 3, which MPEG-2 reserves.
pub(crate) const ADTS_RESERVED_PROFILE: u32 = 3;
/// The bits of `channel_configuration`.
pub(crate) const ADTS_CHANNEL_BITS: u32 = 3;
/// The bits of `original_copy`, `home` and the two copyright bits.
pub(crate) const ADTS_FLAG_BITS: u32 = 4;
/// The bits of `frame_length`.
pub(crate) const ADTS_LENGTH_BITS: u32 = 13;
/// The bits of `adts_buffer_fullness`.
pub(crate) const ADTS_FULLNESS_BITS: u32 = 11;
/// The bits of `number_of_raw_data_blocks_in_frame`.
pub(crate) const ADTS_BLOCKS_BITS: u32 = 2;
/// The length of a CRC of a protected frame, 16 bits (`multimedia-wiki-adts`, "CRC check").
pub(crate) const ADTS_BLOCK_CHECK_LENGTH: usize = 2;
/// The length of each `raw_data_block_position` of a protected frame of several raw data blocks, one for each block
/// after the first, 16 bits (`uspto-us-7039850`, the syntax of `adts_header_error_check()`, approved through GS.2
/// at the second review of the G3.5 proposal).
pub(crate) const ADTS_BLOCK_POSITION_LENGTH: usize = 2;

/// The magic of an ADIF header (`iso-iec-13818-7.md`, section 3).
pub(crate) const ADIF_MAGIC: &[u8] = b"ADIF";
/// The bits after the magic up to the number of program configuration elements, without the copyright identifier:
/// its flag, `original_copy`, `home`, `bitstream_type`, `bitrate` and the number (Library of Congress, ADIF).
pub(crate) const ADIF_FIXED_BITS: u32 = 31;
/// The bits of the copyright identifier, where its flag is set.
pub(crate) const COPYRIGHT_IDENTIFIER_BITS: u32 = 72;

/// The `syncword` of AC-3 and E-AC-3, 0x0B77 (ETSI TS 102 366, section 4.4.1.1).
pub(crate) const AC3_SYNCHRONIZATION: u32 = 0x0B77;
/// The bits of the `syncword`.
pub(crate) const AC3_SYNCHRONIZATION_BITS: u32 = 16;
/// The bits of `crc1`, which follows the `syncword` in an AC-3 syncframe.
pub(crate) const CRC_BITS: u32 = 16;
/// The bytes up to and with the `bsid`, in both syntaxes.
pub(crate) const AC3_HEADER_LENGTH: usize = 6;
/// The bits of `bsid`.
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
/// The bits of `fscod`.
pub(crate) const AC3_RATE_BITS: u32 = 2;
/// The reserved `fscod`.
pub(crate) const AC3_RESERVED_RATE: u32 = 3;
/// The `fscod` of 44.1 kHz, whose odd codes add a word.
pub(crate) const AC3_ODD_RATE: u32 = 1;
/// The bits of `frmsizecod`.
pub(crate) const AC3_CODE_BITS: u32 = 6;
/// The bits of `strmtyp` (section E.1.3.1.1).
pub(crate) const STREAM_TYPE_BITS: u32 = 2;
/// The reserved `strmtyp`.
pub(crate) const RESERVED_STREAM_TYPE: u32 = 3;
/// The bits of `substreamid`.
pub(crate) const SUBSTREAM_BITS: u32 = 3;
/// The bits of `frmsiz` (section E.1.3.1.3).
pub(crate) const ENHANCED_SIZE_BITS: u32 = 11;
/// The bits from `frmsiz` to `bsid`: `fscod`, `numblkscod` or `fscod2`, `acmod` and `lfeon` (section E.1.2.2).
pub(crate) const ENHANCED_SKIPPED_BITS: u32 = 8;

/// The bytes of an MLP sync before `major_sync_info()` or the substream directory: `check_nibble`,
/// `access_unit_length` and `input_timing` (Dolby TrueHD description, sections 3.3 and 4.1).
pub(crate) const TRUEHD_UNIT_HEADER_LENGTH: usize = 4;
/// The bits of a nibble.
pub(crate) const NIBBLE_BITS: u32 = 4;
/// The low nibble of a byte.
pub(crate) const NIBBLE_MASK: u8 = 0x0F;
/// What the nibbles of an MLP sync give when combined by exclusive or (section 4.1).
pub(crate) const TRUEHD_CHECK: u32 = 0xF;
/// The bits of `access_unit_length`, in 16-bit words.
pub(crate) const TRUEHD_LENGTH_BITS: u32 = 12;
/// Where `format_sync` is, 32 bits from the access unit's start (section 3.1).
pub(crate) const TRUEHD_SYNCHRONIZATION_OFFSET: usize = 4;
/// The `format_sync` of the FBA syntax (section 4.2).
pub(crate) const TRUEHD_FORMAT_SYNCHRONIZATION: &[u8] = &[0xF8, 0x72, 0x6F, 0xBA];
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

/// The core frame's `SYNC`, 0x7FFE8001, as the bitstream holds it (ETSI TS 102 114 V1.6.1, section 5.4.2).
pub(crate) const DTS_SYNCHRONIZATION: u32 = 0x7FFE_8001;
/// The bits of `SYNC`.
pub(crate) const DTS_SYNCHRONIZATION_BITS: u32 = 32;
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
/// The bits of `FSIZE`.
pub(crate) const DTS_SIZE_BITS: u32 = 14;
/// The smallest valid `FSIZE`, "Valid range for FSIZE: 95 to 16 383" (V1.2.1, section 5.4.1).
pub(crate) const DTS_SMALLEST_SIZE: u32 = 95;
/// `SYNCEXTSSH`, 0x64582025 (V1.6.1, section 7.5.2, table 7-2).
pub(crate) const DTS_SUBSTREAM_SYNCHRONIZATION: u32 = 0x6458_2025;
/// The bytes of the substream header up to `nuExtSSFsize` where `bHeaderSizeType` is 1: 75 bits.
pub(crate) const DTS_SUBSTREAM_HEADER_LENGTH: usize = 10;
/// The same where `bHeaderSizeType` is 0: 67 bits.
pub(crate) const DTS_SMALL_SUBSTREAM_HEADER_LENGTH: usize = 9;
/// The bits of `UserDefinedBits`.
pub(crate) const DTS_USER_BITS: u32 = 8;
/// The bits of `nExtSSIndex`.
pub(crate) const DTS_SUBSTREAM_INDEX_BITS: u32 = 2;
/// The bits of `nuExtSSHeaderSize` where `bHeaderSizeType` is 0.
pub(crate) const SMALL_HEADER_BITS: u32 = 8;
/// The bits of `nuExtSSFsize` where `bHeaderSizeType` is 0.
pub(crate) const SMALL_SIZE_BITS: u32 = 16;
/// The bits of `nuExtSSHeaderSize` where `bHeaderSizeType` is 1.
pub(crate) const LARGE_HEADER_BITS: u32 = 12;
/// The bits of `nuExtSSFsize` where `bHeaderSizeType` is 1.
pub(crate) const LARGE_SIZE_BITS: u32 = 20;
