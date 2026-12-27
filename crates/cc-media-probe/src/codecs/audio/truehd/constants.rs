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

//! The constants of the TrueHD header, each with the section of the Dolby TrueHD high-level bitstream description, or
//! of `dolby-truehd-isobmff`, that defines it.

use crate::codecs::CodecFinding;
use crate::model::Speaker::{
  self, BackCenter, BackLeft, BackRight, FrontCenter, FrontLeft, FrontRight, LowFrequency, LowFrequency2, ScreenLeft,
  ScreenRight, SideLeft, SideRight, SurroundDirectLeft, SurroundDirectRight, TopCenter, TopFrontCenter, TopFrontLeft,
  TopFrontRight, TopSideLeft, TopSideRight, WideLeft, WideRight,
};

/// The header's fields in the fixed continuation (plan section 7.4): the details' values and the access unit's place.
pub(super) const CHARGE: usize = 96;
/// The bytes of a 16-bit word, the unit of `access_unit_length` and `substream_end_ptr` (sections 4.1 and 4.5.4).
pub(super) const WORD_BYTES: usize = 2;
/// The bytes of an MLP sync with a major sync, before its substream directory, where `channel_meaning()` has no extra
/// channel meaning: the sync's first 4 and `major_sync_info`'s 28 (sections 3.3, 4.1 and 4.2).
pub(super) const MAJOR_SYNCHRONIZATION_BYTES: usize = 32;
/// The bits of `access_unit_length` in the first word of an MLP sync, below `check_nibble` (section 3.3).
pub(super) const LENGTH_MASK: u16 = 0x0FFF;
/// The value of `signature` (section 4.2.3).
pub(super) const SIGNATURE: u32 = 0xB752;
/// The bits of `major_sync_info_CRC`, which the parser passes over unverified, since the computation that section
/// 4.2.10 states does not give the value that an encoder stores (the maintainer's choice at plan Phase 4, task 5,
/// part 5b).
pub(super) const CRC_BITS: u32 = 16;
/// The bit of a substream directory entry's first byte that adds the `dynamic_range_control` word,
/// `extra_substream_word` (section 4.5.1).
pub(super) const EXTRA_SUBSTREAM_WORD: u8 = 0x80;
/// The bit of an entry's first byte, `restart_nonexistent`, that an access unit with a major sync leaves 0, since the
/// first block of each of its segments holds a restart header (section 4.5.2).
pub(super) const RESTART_NONEXISTENT: u8 = 0x40;
/// The bit of an entry's first byte, `crc_present`, that ends its segment with `substream_parity` and `substream_CRC`,
/// a word (sections 3.3 and 4.5.3).
pub(super) const CRC_PRESENT: u8 = 0x20;
/// The fewest words of a substream segment of an access unit with a major sync, before its check, whose first block
/// holds a restart header (sections 2.5, 3.3, 4.5.2, 4.6.1 and 4.7): `block_header_exists` and
/// `restart_header_exists`, a bit each; `restart_header()`, 122 bits at least, with `max_bits`, which its syntax lists
/// twice, counted once and one `ch_assign`; and `last_block_in_segment`: 125 bits, which the padding takes to the next
/// word.
pub(super) const RESTART_BLOCK_WORDS: usize = 8;
/// The bits of an entry's `substream_end_ptr`, in words from the directory's end (section 4.5.4).
pub(super) const END_POINTER_MASK: u16 = 0x0FFF;
/// The bytes of the MLP specific box after its header: `format_info`, `peak_data_rate` and 33 reserved bits
/// (`dolby-truehd-isobmff` section 2.5).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) const BOX_LENGTH: usize = 10;
/// The reserved bits that end the MLP specific box (`dolby-truehd-isobmff` section 2.5).
pub(super) const BOX_RESERVED_BITS: u32 = 33;

/// The sampling rate of each `audio_sampling_frequency` that table 3 defines, in hertz.
pub(super) const SAMPLE_RATES: [(u8, u32); 6] = [
  (0, 48_000),
  (1, 96_000),
  (2, 192_000),
  (8, 44_100),
  (9, 88_200),
  (10, 176_400),
];
/// `peak_data_rate` counts sixteenths of a bit per sample period (section 4.2.6; `dolby-truehd-isobmff` section 2.5.1).
pub(super) const PEAK_DATA_RATE_DIVISOR: u64 = 16;

/// The bit of `flags` that reads `8ch_presentation_channel_assignment` by table 11 (table 12).
pub(super) const TOP_SIDE_FLAG: u16 = 0x0800;
/// The channels of the 8-channel presentation that it must have more than for that bit to be set (table 12).
pub(super) const TOP_SIDE_FLAG_CHANNELS: u64 = 6;
/// The `8ch_multichannel_type` that `dolby-truehd-isobmff` reads by its table 7, table 11 here, and that the bitstream
/// description reserves (section 4.2.2; `dolby-truehd-isobmff` section 3.1).
pub(super) const TOP_SIDE_TYPE: u8 = 1;
/// The bits of an assignment that tables 10 and 11 give the same channels: L/R, C, LFE and Ls/Rs.
pub(super) const SHARED_ASSIGNMENT: u16 = 0x000F;
/// The bit that table 10 reads as Tfl/Tfr and table 11 as Tsl/Tsr.
pub(super) const TOP_ASSIGNMENT: u16 = 0x0010;
/// The bits that table 11 reserves, 5 to 12.
pub(super) const TOP_SIDE_RESERVED: u16 = 0x1FE0;
/// The speakers of each bit of `8ch_presentation_channel_assignment` by table 10, in bit order, Ls/Rs at the sides,
/// as section 1.4 equates them with ITU-R BS.2051's side channels.
pub(super) const EIGHT_CHANNEL_SPEAKERS: [&[Speaker]; 13] = [
  &[FrontLeft, FrontRight],
  &[FrontCenter],
  &[LowFrequency],
  &[SideLeft, SideRight],
  &[TopFrontLeft, TopFrontRight],
  &[ScreenLeft, ScreenRight],
  &[BackLeft, BackRight],
  &[BackCenter],
  &[TopCenter],
  &[SurroundDirectLeft, SurroundDirectRight],
  &[WideLeft, WideRight],
  &[TopFrontCenter],
  &[LowFrequency2],
];
/// The speakers of bit 4 by table 11, Tsl/Tsr.
pub(super) const TOP_SIDE_SPEAKERS: &[Speaker] = &[TopSideLeft, TopSideRight];
/// The most channels that the 8-channel presentation allocates (tables 10 and 11, note 2).
pub(super) const EIGHT_CHANNELS: u64 = 8;
/// The most channels that the 6-channel presentation allocates (table 7, note 2).
pub(super) const SIX_CHANNELS: u64 = 6;
/// The channels that the 2-channel presentation has, one or two (section 4.2.9).
pub(super) const TWO_CHANNEL_COUNTS: [u64; 2] = [1, 2];

/// The place of bits 3 and 2 of `substream_info`, the 6-channel presentation's substreams (table 14).
pub(super) const SIX_CHANNEL_CARRIAGE_SHIFT: u32 = 2;
/// Their mask once in place.
pub(super) const SIX_CHANNEL_CARRIAGE_MASK: u8 = 0x3;
/// The place of bits 6 to 4 of `substream_info`, the 8-channel presentation's substreams (table 15).
pub(super) const EIGHT_CHANNEL_CARRIAGE_SHIFT: u32 = 4;
/// Their mask once in place.
pub(super) const EIGHT_CHANNEL_CARRIAGE_MASK: u8 = 0x7;
/// The last substream that the 6-channel presentation reads for each code of bits 3 and 2, none for the illegal 00
/// (table 14).
pub(super) const SIX_CHANNEL_LAST_SUBSTREAM: [Option<u8>; 4] = [None, Some(0), Some(1), Some(1)];
/// The last substream that the 8-channel presentation reads for each code of bits 6 to 4, none for the illegal 000
/// (table 15).
pub(super) const EIGHT_CHANNEL_LAST_SUBSTREAM: [Option<u8>; 8] =
  [None, Some(0), Some(1), Some(1), Some(2), Some(2), Some(2), Some(2)];
/// The 8-channel codes that copy the 6-channel presentation, with the 6-channel code that each copies (table 15).
pub(super) const COPIES: [(u8, u8); 2] = [(2, 2), (3, 3)];
/// The 6-channel code that copies the 2-channel presentation (table 14).
pub(super) const SIX_CHANNEL_COPY: u8 = 1;
/// The 8-channel code that copies the 2-channel presentation (table 15).
pub(super) const EIGHT_CHANNEL_COPY: u8 = 1;
/// The substreams from which table 16 restricts `substream_info` by `extended_substream_info`.
pub(super) const RESTRICTED_SUBSTREAMS: u8 = 4;
/// The 8-channel and 6-channel codes that table 16 permits for each `extended_substream_info`.
pub(super) const PERMITTED_CARRIAGES: [(&[u8], &[u8]); 4] =
  [(&[4, 5, 6, 7], &[1, 2, 3]), (&[4], &[2, 3]), (&[6], &[2]), (&[7], &[3])];
/// The substreams that a 16-channel presentation needs, since it is carried in substream 3 at least (table 13).
pub(super) const SIXTEEN_CHANNEL_SUBSTREAMS: u8 = 4;
/// The bits of `substream_info` that are reserved and set to 0 (section 4.2.9).
pub(super) const SUBSTREAM_RESERVED: u8 = 0x03;
/// The bit of `16ch_channel_count` that is set to 0, since the presentation has at most 16 channels (section 4.4.3).
pub(super) const SIXTEEN_CHANNEL_COUNT_RESERVED: u8 = 0x10;
/// The values of `16ch_content_description` that table 17 defines.
pub(super) const CONTENT_DESCRIPTIONS: &[u8] = &[1, 2, 3, 5, 6, 7];
/// The bits of `16ch_channel_assignment` of a top pair: Tfl/Tfr, Tsl/Tsr and Tbl/Tbr (table 18).
pub(super) const TOP_PAIRS: u16 = 0x00E0;
/// The bits of `16ch_channel_assignment` of LFE channels: LFE and LFE2 (table 18).
pub(super) const LOW_FREQUENCY_EFFECTS_FEEDS: u16 = 0x0204;
/// The channels of each bit of `16ch_channel_assignment`, from bit 0 (table 18).
pub(super) const SIXTEEN_CHANNEL_COUNTS: [u64; 10] = [2, 1, 1, 2, 2, 2, 2, 2, 2, 1];
/// The channels of each `16ch_intermediate_spatial_format` that table 19 defines.
pub(super) const INTERMEDIATE_SPATIAL_FORMATS: [(u8, u64); 3] = [(2, 10), (3, 14), (4, 15)];
/// The most channels that the 16-channel presentation has (section 4.4.3).
pub(super) const SIXTEEN_CHANNELS: u64 = 16;

/// A reserved `audio_sampling_frequency` gives no sample rate (table 3).
pub(super) const RATE: CodecFinding = CodecFinding::Warning(
  "truehd.sample_rate_code",
  "the TrueHD sampling frequency code is reserved",
);
/// Reserved bits whose value the description states hold another (sections 3.3, 4.2.9 and 4.4.3).
pub(super) const RESERVED: CodecFinding = CodecFinding::Warning(
  "truehd.reserved",
  "reserved bits of the TrueHD major sync do not hold their stated values",
);
/// A `6ch_multichannel_type` of 1, which the description reserves and `dolby-truehd-isobmff` requires to be 0.
pub(super) const MULTICHANNEL_TYPE: CodecFinding = CodecFinding::Warning(
  "truehd.multichannel_type",
  "the 6-channel multichannel type of TrueHD is reserved",
);
/// A `substream_info` that table 14, 15 or 16 does not allow, or that names a substream that the stream lacks.
pub(super) const SUBSTREAM_INFORMATION: CodecFinding = CodecFinding::Warning(
  "truehd.substream_information",
  "the TrueHD substream information does not describe the substreams of the stream",
);
/// An 8-channel assignment of bits that table 11 reserves.
pub(super) const ASSIGNMENT: CodecFinding = CodecFinding::Warning(
  "truehd.channel_assignment",
  "the 8-channel channel assignment of TrueHD sets reserved bits",
);
/// An 8-channel assignment that the two Dolby documents read by different tables, whose channels then differ (the
/// maintainer's choice at plan Phase 4, task 5, part 5b).
pub(super) const ASSIGNMENT_TABLE: CodecFinding = CodecFinding::Warning(
  "truehd.channel_assignment_table",
  "the two Dolby descriptions read this 8-channel channel assignment as different channels",
);
/// Bit 11 of `flags` set for an 8-channel presentation of six channels or fewer (table 12).
pub(super) const TOP_SIDE_FLAG_COUNT: CodecFinding = CodecFinding::Warning(
  "truehd.flags",
  "the TrueHD flags read the 8-channel channel assignment by table 11 for six channels or fewer",
);
/// An 8-channel assignment of more than eight channels (tables 10 and 11, note 2).
pub(super) const CHANNELS: CodecFinding = CodecFinding::Warning(
  "truehd.channel_count",
  "the 8-channel presentation of TrueHD allocates more than eight channels",
);
/// A copy of a presentation with a number of channels that the presentation it copies cannot have: one or two for the
/// 2-channel presentation, those of its assignment, at most six, for the 6-channel one (section 4.2.9, tables 7, 14
/// and 15).
pub(super) const COPIED_PRESENTATION: CodecFinding = CodecFinding::Warning(
  "truehd.copied_presentation",
  "a presentation of TrueHD that copies another has channels that the copied presentation cannot have",
);
/// A 16-channel presentation without its channel meaning, or of a content description or an intermediate spatial
/// format that tables 17 and 19 do not define.
pub(super) const SIXTEEN_CHANNEL_MEANING: CodecFinding = CodecFinding::Warning(
  "truehd.sixteen_channel_meaning",
  "the 16-channel presentation of TrueHD lacks its channel meaning or has a reserved description",
);
/// A 16-channel presentation whose loudspeaker feeds, intermediate spatial format and dynamic objects do not have the
/// channels that `16ch_channel_count` states (section 4.4.6).
pub(super) const SIXTEEN_CHANNEL_COUNT: CodecFinding = CodecFinding::Warning(
  "truehd.sixteen_channel_count",
  "the channels that the 16-channel presentation of TrueHD describes differ from its channel count",
);
/// A 16-channel presentation whose `lfe_only` of 0 states loudspeaker feeds other than an LFE channel, and whose
/// `16ch_channel_assignment` assigns none (sections 4.4.7 and 4.4.8, table 18).
pub(super) const SIXTEEN_CHANNEL_ASSIGNMENT: CodecFinding = CodecFinding::Warning(
  "truehd.sixteen_channel_assignment",
  "the 16-channel presentation of TrueHD states loudspeaker feeds besides LFE but assigns none",
);
/// A substream directory entry of an access unit with a major sync whose `restart_nonexistent` is 1 (section 4.5.2).
pub(super) const RESTART: CodecFinding = CodecFinding::Warning(
  "truehd.restart_nonexistent",
  "a substream of the TrueHD access unit with the major sync states no restart header",
);
