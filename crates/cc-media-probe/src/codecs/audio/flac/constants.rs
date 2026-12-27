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

//! The constants of the FLAC codec header (RFC 9639 sections 8.1, 8.2 and 8.6.2; `xiph-flac-in-isobmff` 3.3.2).

use crate::model::Speaker;

/// The length of a metadata block header: the last-block flag and the block type in one byte, then the block's length
/// in three (RFC 9639 section 8.1).
pub const BLOCK_HEADER_LENGTH: usize = 4;
/// The last-metadata-block flag, the first bit of the header (RFC 9639 section 8.1).
pub const LAST_BLOCK_FLAG: u8 = 0b1000_0000;
/// The block type, the 7 remaining bits of the header's first byte (RFC 9639 section 8.1).
pub const BLOCK_TYPE_BITS: u8 = 0b0111_1111;
/// The block type of the streaminfo metadata block (RFC 9639 section 8.1, table 2).
pub const STREAMINFO_TYPE: u8 = 0;
/// The block type of the Vorbis comment metadata block (RFC 9639 section 8.1, table 2).
pub const VORBIS_COMMENT_TYPE: u8 = 4;
/// The forbidden block type, "to avoid confusion with a frame sync code" (RFC 9639 section 8.1, table 2).
pub const FORBIDDEN_TYPE: u8 = 127;
/// The length of the streaminfo metadata block, excluding its header: the 272 bits of table 3 (RFC 9639 section
/// 8.2).
pub const STREAMINFO_LENGTH: usize = 34;
/// The length of a metadata block header's length field, u(24) (RFC 9639 section 8.1).
pub const LENGTH_FIELD_LENGTH: usize = 3;
/// The streaminfo's length as its header codes it in three bytes, big-endian (RFC 9639 sections 8.1 and 8.2).
pub const STREAMINFO_LENGTH_FIELD: [u8; LENGTH_FIELD_LENGTH] = [0, 0, 34];

/// The length of the FLAC-specific box's full-box header after the box header: `Version`, 8 bits, and `Flags`, 24
/// bits (`xiph-flac-in-isobmff` 3.3.2).
pub const FULL_BOX_HEADER_LENGTH: usize = 4;
/// The FLAC-specific box's version that the binding defines, the only one whose fields are read
/// (`xiph-flac-in-isobmff` 3.3.2: "This specification defines version 0 of this box").
pub const READ_CONFIGURATION_VERSION: u8 = 0;
/// The shortest payload of the FLAC-specific box of version 0: its version and flags, then the streaminfo block,
/// header and body, since "a minimum of a single `FLACMetadataBlock`", the streaminfo's, "is required"
/// (`xiph-flac-in-isobmff` 3.3.2).
pub const MINIMUM_BOX_LENGTH: usize = FULL_BOX_HEADER_LENGTH + BLOCK_HEADER_LENGTH + STREAMINFO_LENGTH;

/// The width of the minimum and the maximum block size, u(16) (RFC 9639 section 8.2, table 3).
pub const BLOCK_SIZE_BITS: u32 = 16;
/// The width of the minimum and the maximum frame size, u(24).
pub const FRAME_SIZE_BITS: u32 = 24;
/// The width of the sample rate, u(20).
pub const SAMPLE_RATE_BITS: u32 = 20;
/// The width of the number of channels minus 1, u(3).
pub const CHANNELS_BITS: u32 = 3;
/// The width of the bits per sample minus 1, u(5).
pub const BITS_PER_SAMPLE_BITS: u32 = 5;
/// The width of the total number of interchannel samples, u(36).
pub const TOTAL_SAMPLES_BITS: u32 = 36;
/// The width of the MD5 checksum, u(128).
pub const CHECKSUM_BITS: u64 = 128;
/// The width of each half of the MD5 checksum: the bit reader reads at most 64 bits a field.
pub const CHECKSUM_HALF_BITS: u32 = 64;

/// The fewest bits per sample that FLAC supports, 4 (RFC 9639 section 8.2: "FLAC supports from 4 to 32 bits per
/// sample").
pub const MINIMUM_BITS_PER_SAMPLE: u64 = 4;
/// The smallest block size that the streaminfo may state (RFC 9639 section 8.2: "MUST be in the 16-65535 range").
pub const MINIMUM_BLOCK_SIZE: u16 = 16;

/// The name of the channel mask field of a Vorbis comment, compared without ASCII case (RFC 9639 section 8.6.2).
pub const CHANNEL_MASK_FIELD: &[u8] = b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK";
/// The separator of a Vorbis comment field's name and contents (RFC 9639 section 8.6).
pub const FIELD_SEPARATOR: u8 = b'=';
/// The prefix of the channel mask's hexadecimal representation, compared without ASCII case (RFC 9639 section
/// 8.6.2).
pub const MASK_PREFIX: &[u8] = b"0x";
/// The radix of the channel mask's digits.
pub const MASK_RADIX: u32 = 16;

/// The stated size of the continuation value, which counts toward a stream's header limit (plan section 7.4): the
/// twelve fields of `FlacValues`, each with whether it was read, the state of the Vorbis comments, the body still to
/// pass over and whether the box's end is awaited, at the alignment of 8 bytes of the total samples, at least the size
/// of `Continuation`, as a test checks.
pub const CONTINUATION_SIZE: usize = 104;

/// The speakers of the default channel assignment for 1 to 8 channels (RFC 9639 section 9.1.3, table 16), each
/// channel's or none: mono is front center, the position of WAVE's mono mask, and the "back/surround" pair of 5 and
/// 6 channels is unassigned, since it names neither the back nor the side speakers of the channel mask, as the
/// maintainer chose on 2026-12-10.
pub const DEFAULT_LAYOUTS: [&[Option<Speaker>]; 8] = [
  &[Some(Speaker::FrontCenter)],
  &[Some(Speaker::FrontLeft), Some(Speaker::FrontRight)],
  &[
    Some(Speaker::FrontLeft),
    Some(Speaker::FrontRight),
    Some(Speaker::FrontCenter),
  ],
  &[
    Some(Speaker::FrontLeft),
    Some(Speaker::FrontRight),
    Some(Speaker::BackLeft),
    Some(Speaker::BackRight),
  ],
  &[
    Some(Speaker::FrontLeft),
    Some(Speaker::FrontRight),
    Some(Speaker::FrontCenter),
    None,
    None,
  ],
  &[
    Some(Speaker::FrontLeft),
    Some(Speaker::FrontRight),
    Some(Speaker::FrontCenter),
    Some(Speaker::LowFrequency),
    None,
    None,
  ],
  &[
    Some(Speaker::FrontLeft),
    Some(Speaker::FrontRight),
    Some(Speaker::FrontCenter),
    Some(Speaker::LowFrequency),
    Some(Speaker::BackCenter),
    Some(Speaker::SideLeft),
    Some(Speaker::SideRight),
  ],
  &[
    Some(Speaker::FrontLeft),
    Some(Speaker::FrontRight),
    Some(Speaker::FrontCenter),
    Some(Speaker::LowFrequency),
    Some(Speaker::BackLeft),
    Some(Speaker::BackRight),
    Some(Speaker::SideLeft),
    Some(Speaker::SideRight),
  ],
];

/// The code of the diagnostic of a minimum or maximum block size outside 16 to 65535, or of a minimum above the
/// maximum (RFC 9639 section 8.2).
pub const BLOCK_SIZE_FORBIDDEN_CODE: &str = "flac.block_size_forbidden";
/// Its message.
pub const BLOCK_SIZE_FORBIDDEN_MESSAGE: &str = "the streaminfo's block sizes break the rule that both lie from 16 to 65535 and the minimum does not exceed the maximum";
/// The code of the diagnostic of bits per sample below 4, which gives no bit depth (RFC 9639 section 8.2).
pub const BITS_PER_SAMPLE_FORBIDDEN_CODE: &str = "flac.bits_per_sample_forbidden";
/// Its message.
pub const BITS_PER_SAMPLE_FORBIDDEN_MESSAGE: &str =
  "the streaminfo states fewer than 4 bits per sample, which FLAC does not support, so the bit depth is not reported";
/// The code of the diagnostic of FLAC-specific box flags other than 0 (`xiph-flac-in-isobmff` 3.3.2).
pub const CONFIGURATION_FLAGS_SET_CODE: &str = "flac.configuration_flags_set";
/// Its message.
pub const CONFIGURATION_FLAGS_SET_MESSAGE: &str = "the FLAC-specific box sets flags that its binding sets to 0";
/// The code of the diagnostic of a Vorbis comment block whose lengths run past it, which gives no channel layout.
pub const VORBIS_COMMENT_DAMAGED_CODE: &str = "flac.vorbis_comment_damaged";
/// Its message.
pub const VORBIS_COMMENT_DAMAGED_MESSAGE: &str =
  "the Vorbis comment block's lengths run past the block, so the channel layout is not reported";
/// The code of the diagnostic of a Vorbis comment field without the `=` that separates its name and contents, which
/// gives no channel layout (RFC 9639 section 8.6: "Each field consists of a field name and field contents, separated
/// by an = character").
pub const VORBIS_COMMENT_FIELD_MALFORMED_CODE: &str = "flac.vorbis_comment_field_malformed";
/// Its message.
pub const VORBIS_COMMENT_FIELD_MALFORMED_MESSAGE: &str =
  "a Vorbis comment field has no = between its name and contents, so the channel layout is not reported";
/// The code of the diagnostic of a second Vorbis comment block, which gives no channel layout (RFC 9639 section 8.6:
/// "A FLAC file MUST NOT contain more than one Vorbis comment metadata block").
pub const VORBIS_COMMENT_REPEATED_CODE: &str = "flac.vorbis_comment_repeated";
/// Its message.
pub const VORBIS_COMMENT_REPEATED_MESSAGE: &str =
  "the header holds more than one Vorbis comment block, so the channel layout is not reported";
/// The code of the diagnostic of a channel mask field whose value is no mask (RFC 9639 section 8.6.2).
pub const CHANNEL_MASK_INVALID_CODE: &str = "flac.channel_mask_invalid";
/// Its message.
pub const CHANNEL_MASK_INVALID_MESSAGE: &str =
  "a channel mask field holds no hexadecimal mask within 32 bits, so the channel layout is not reported";
/// The code of the diagnostic of channel mask fields that state different masks.
pub const CHANNEL_MASK_REPEATED_CODE: &str = "flac.channel_mask_repeated";
/// Its message.
pub const CHANNEL_MASK_REPEATED_MESSAGE: &str =
  "channel mask fields state different masks, so the channel layout is not reported";
/// The code of the diagnostic of a channel mask that names more speakers than there are channels, or a speaker that
/// no bit defines (the maintainer's choice at plan Phase 3, task 10).
pub const CHANNEL_MASK_UNUSABLE_CODE: &str = "flac.channel_mask_unusable";
/// Its message.
pub const CHANNEL_MASK_UNUSABLE_MESSAGE: &str = "the channel mask names more speakers than there are channels, or an \
                                                 undefined speaker, so the channel layout is not reported";
