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

//! MPEG audio and ADTS frame sizes shared by detection and codec headers. ISO/IEC 11172-3 sections 2 to 5,
//! 13818-3 section 2 and 13818-7 section 2 of the project descriptions.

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

/// The column of MPEG-1 Layer I in `MPEG_AUDIO_BIT_RATES`.
pub(crate) const MPEG_ONE_LAYER_ONE: usize = 0;
/// The column of MPEG-1 Layer II.
pub(crate) const MPEG_ONE_LAYER_TWO: usize = 1;
/// The column of MPEG-1 Layer III.
pub(crate) const MPEG_ONE_LAYER_THREE: usize = 2;
/// The column of MPEG-2 Layer I.
pub(crate) const MPEG_TWO_LAYER_ONE: usize = 3;
/// The column of MPEG-2 Layers II and III.
pub(crate) const MPEG_TWO_LAYERS_TWO_AND_THREE: usize = 4;

/// The bit rates in kilobits per second of the indexes 1 to 14, by column (`iso-iec-11172-3.md`, section 3).
pub(crate) const MPEG_AUDIO_BIT_RATES: [[u32; 5]; 14] = [
  [32, 32, 32, 32, 8],
  [64, 48, 40, 48, 16],
  [96, 56, 48, 56, 24],
  [128, 64, 56, 64, 32],
  [160, 80, 64, 80, 40],
  [192, 96, 80, 96, 48],
  [224, 112, 96, 112, 56],
  [256, 128, 112, 128, 64],
  [288, 160, 128, 144, 80],
  [320, 192, 160, 160, 96],
  [352, 224, 192, 176, 112],
  [384, 256, 224, 192, 128],
  [416, 320, 256, 224, 144],
  [448, 384, 320, 256, 160],
];

/// The sample rates in hertz of the indexes 0 to 2, for MPEG-1 MPEG-2 and MPEG 2.5 (`iso-iec-11172-3.md`, section 4).
pub(crate) const MPEG_AUDIO_SAMPLE_RATES: [[u32; 3]; 3] = [
  [44_100, 48_000, 32_000],
  [22_050, 24_000, 16_000],
  [11_025, 12_000, 8_000],
];

/// ISO/IEC 11172-3 description section 2, the non-ISO MPEG 2.5 version.
pub(crate) const MPEG_TWO_HALF: u32 = 0;
