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

//! `iec-61834-2.md` sections 2 to 7 and SMPTE ST 314 sections 4.2 to 4.6 and 4.7.2: the layout of a DIF sequence, the
//! codes and bits of its header block and auxiliary packs that the reader and the mapping give meaning to, the
//! continuation charge of the reader, and the findings of the mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the DV reader (plan section 7.4): its header's fields and the place of its walk.
pub(super) const CHARGE: usize = 56;
/// The bytes of a DIF block's ID (SMPTE ST 314 table 1).
pub(super) const IDENTIFIER_LENGTH: usize = 3;
/// The bytes of a DIF block after its ID, of the 80 of the block (SMPTE ST 314 section 4.2), which the walk passes over
/// where a transmitting flag marks them invalid (`iec-61834-2.md` section 3).
pub(super) const BLOCK_DATA: usize = 77;
/// The bytes of a DIF sequence: 150 blocks (SMPTE ST 314 section 4.2).
pub(super) const SEQUENCE_LENGTH: usize = 12_000;
/// The DIF sequences of a channel of a frame of the 525/60 system, `DSF` 0.
pub(super) const SEQUENCES_525: usize = 10;
/// The DIF sequences of a channel of a frame of the 625/50 system, `DSF` 1.
pub(super) const SEQUENCES_625: usize = 12;
/// The DIF channels of a frame of the 50 Mb/s structure (SMPTE ST 314 section 4.2).
pub(super) const TWO_CHANNELS: usize = 2;
/// The section types of the header, the subcode, the VAUX and the audio DIF blocks (SMPTE ST 314 table 2).
pub(super) const HEADER_SECTION: u8 = 0b000;
/// The section type of the VAUX DIF blocks.
pub(super) const VAUX_SECTION: u8 = 0b010;
/// The section type of the audio DIF blocks.
pub(super) const AUDIO_SECTION: u8 = 0b011;
/// The bits by which a block's section type stands in its first ID byte, and its sequence number in its second.
pub(super) const SECTION_SHIFT: u32 = 5;
/// The bits by which a block's DIF sequence number stands in its second ID byte.
pub(super) const SEQUENCE_SHIFT: u32 = 4;
/// `FSC`, the bit of the second channel of the 50 Mb/s structure in a block's second ID byte.
pub(super) const CHANNEL_BIT: u8 = 0x08;
/// The bytes of the header block's data that the reader reads, its bytes 3 to 7.
pub(super) const HEADER_DATA: usize = 5;
/// The bytes that the walk passes over after the header block's data: the block's bytes 8 to 79, and the two subcode
/// DIF blocks between it and the VAUX blocks (SMPTE ST 314 figure 4).
pub(super) const HEADER_PASSED: usize = 232;
/// The VAUX DIF blocks of a sequence, the blocks that the walk reads after the header block.
pub(super) const VAUX_BLOCKS: u8 = 3;
/// The blocks that the walk reads before the audio blocks: the header block and the VAUX blocks.
pub(super) const BEFORE_AUDIO: u8 = 4;
/// The bytes of a DIF block (SMPTE ST 314 section 4.2).
pub(super) const BLOCK_LENGTH: usize = 80;
/// The offset of a sequence's first VAUX DIF block, after the header and the subcode blocks, 3 of 80 bytes (SMPTE ST
/// 314 figure 4).
pub(super) const VAUX_OFFSET: usize = 240;
/// The SMPTE formats' video source pack, pack 39 of the VAUX blocks of an even DIF sequence, the first among them
/// (SMPTE ST 314 section 4.5.2).
pub(super) const SMPTE_VIDEO_SOURCE: usize = 39;
/// The SMPTE formats' video source control pack, pack 40.
pub(super) const SMPTE_VIDEO_CONTROL: usize = 40;
/// The SMPTE formats' audio source pack, pack 3 of the audio blocks of an even DIF sequence (SMPTE ST 314 section
/// 4.6.2.3).
pub(super) const SMPTE_AUDIO_SOURCE: u8 = 3;
/// The packs of a VAUX DIF block, and the reserved bytes after them (SMPTE ST 314 section 4.5.2).
pub(super) const VAUX_PACKS: usize = 15;
/// The reserved bytes after a VAUX DIF block's packs.
pub(super) const VAUX_RESERVED: usize = 2;
/// The block number of a sequence's last audio DIF block, of 9, each followed but the last by 15 video DIF blocks
/// (SMPTE ST 314 figure 4).
pub(super) const LAST_AUDIO_BLOCK: u8 = 8;
/// The bytes of the 15 video DIF blocks after each audio DIF block but the last.
pub(super) const VIDEO_RUN: usize = 1200;
/// The bytes of an audio DIF block's data after its auxiliary pack (`rfc6469` 2.1).
pub(super) const AUDIO_DATA: usize = 72;
/// The bytes of a pack: its header `PC0` and its data `PC1` to `PC4` (SMPTE ST 314 section 4.5.2).
pub(super) const PACK_LENGTH: usize = 5;
/// The header of the video source pack, VS (SMPTE ST 314 table 13).
pub(super) const VIDEO_SOURCE: u8 = 0x60;
/// The header of the video source control pack, VSC (SMPTE ST 314 table 14).
pub(super) const VIDEO_SOURCE_CONTROL: u8 = 0x61;
/// The header of the audio source pack, AS (SMPTE ST 314 table 16).
pub(super) const AUDIO_SOURCE: u8 = 0x50;
/// The most significant bit of a byte: `DSF`, a `TF`, `FF` and `LF`.
pub(super) const HIGH_BIT: u8 = 0x80;
/// The bits of an application identifier, the low 3 of its byte.
pub(super) const APPLICATION_MASK: u8 = 0x07;
/// `50/60` of a source pack's `PC3`, and `FC` of the video source control pack's.
pub(super) const BIT_FIVE: u8 = 0x20;
/// `FS` of the video source control pack's `PC3`.
pub(super) const BIT_SIX: u8 = 0x40;
/// `IL` of the video source control pack's `PC3`.
pub(super) const BIT_FOUR: u8 = 0x10;
/// `STYPE` of a source pack's `PC3`.
pub(super) const SIGNAL_TYPE_MASK: u8 = 0x1f;
/// `DISP` of the video source control pack's `PC2`, `QU` of the audio source pack's `PC4`, and `SMP` after a shift of 3.
pub(super) const THREE_BIT_MASK: u8 = 0x07;
/// The bits by which `SMP` stands above `QU`.
pub(super) const SAMPLING_SHIFT: u32 = 3;
/// `AF SIZE` of the audio source pack's `PC1`.
pub(super) const FRAME_SIZE_MASK: u8 = 0x3f;
/// The bits by which the channel mode stands in the audio source pack's `PC2`.
pub(super) const CHANNEL_MODE_SHIFT: u32 = 5;
/// `AUDIO MODE` of the audio source pack's `PC2`.
pub(super) const AUDIO_MODE_MASK: u8 = 0x0f;

/// The size of a frame, 720 samples by its system's lines (`iec-61834-2.md` sections 3 and 6).
pub(super) const WIDTH: u64 = 720;
/// The lines of a frame of the 525/60 system.
pub(super) const LINES_525: u64 = 480;
/// The lines of a frame of the 625/50 system.
pub(super) const LINES_625: u64 = 576;
/// The frame rate of the 525/60 system, 30000/1001.
pub(super) const RATE_525: (i64, u64) = (30_000, 1001);
/// The frame rate of the 625/50 system.
pub(super) const RATE_625: (i64, u64) = (25, 1);
/// The bit depth of DV's samples (SMPTE ST 314 table 20).
pub(super) const EIGHT_BITS: u64 = 8;
/// The SMPTE display modes: 000 for 4:3, 010 for 16:9 (SMPTE ST 314 table 14).
pub(super) const DISPLAY_MODES: [(u8, i64, u64); 2] = [(0b000, 4, 3), (0b010, 16, 9)];
/// The sampling frequencies of `SMP`: 48 kHz in every system, 44.1 and 32 kHz in consumer DV (`iec-61834-2.md`
/// sections 5 and 7).
pub(super) const SAMPLE_RATES: [u32; 3] = [48_000, 44_100, 32_000];
/// The bits of `QU`: 16-bit linear in every system, 12-bit nonlinear in consumer DV.
pub(super) const QUANTIZATIONS: [u64; 2] = [16, 12];
/// The channels of consumer DV's channel mode 0 and 1 (`iec-61834-2.md` section 7).
pub(super) const CONSUMER_CHANNELS: [u64; 2] = [2, 4];
/// Consumer DV's audio modes as `SMP`, `QU` and channel mode together: 48, 44.1 or 32 kHz of 16 bits on 2 channels,
/// or 32 kHz of 12 bits on 4 (`iec-61834-2.md` section 6).
pub(super) const CONSUMER_AUDIO: [(u8, u8, u8); 4] = [(0, 0, 0), (1, 0, 0), (2, 0, 0), (2, 1, 1)];
/// The SMPTE audio `STYPE` of 2 and of 4 audio blocks a frame, each of one channel (SMPTE ST 314 table 16).
pub(super) const AUDIO_BLOCK_TYPES: [(u8, u64); 2] = [(0b00000, 2), (0b00010, 4)];
/// The SMPTE formats' `AF SIZE` codes of the 525/60 system, 1,600 and 1,602 samples a frame (`iec-61834-2.md` section
/// 5).
pub(super) const FRAME_SIZES_525: [u8; 2] = [0b01_0100, 0b01_0110];
/// The SMPTE formats' `AF SIZE` code of the 625/50 system, 1,920 samples a frame.
pub(super) const FRAME_SIZES_625: [u8; 1] = [0b01_1000];
/// The audio channels of each SMPTE format, by its video `STYPE`: 2 in the 25 Mb/s format of 4:1:1, 4 in the 50 Mb/s
/// format of 4:2:2 (`iec-61834-2.md` section 5).
pub(super) const FORMAT_CHANNELS: [(u8, u64); 2] = [(0b00000, 2), (0b00100, 4)];

/// An SMPTE display mode that table 14 reserves.
pub(super) const DISPLAY_MODE: CodecFinding = CodecFinding::Warning(
  "dv.display_mode",
  "the DV video source control pack's DISP is reserved, so it gives no aspect ratio",
);
/// An audio source pack whose `50/60`, or in the SMPTE formats `AF SIZE`, belongs to another system than the header
/// block's `DSF` (`iec-61834-2.md` section 5).
pub(super) const AUDIO_SYSTEM: CodecFinding = CodecFinding::Warning(
  "dv.audio_system",
  "the DV audio source pack's 50/60 or AF SIZE differs from the header block's DSF, whose system stands",
);
/// A video source pack whose `50/60` differs from the header block's `DSF`.
pub(super) const SYSTEM: CodecFinding = CodecFinding::Warning(
  "dv.system",
  "the DV video source pack's 50/60 differs from the header block's DSF, whose system stands",
);
/// An audio source pack's reserved `SMP`.
pub(super) const SAMPLING_FREQUENCY: CodecFinding = CodecFinding::Warning(
  "dv.sampling_frequency",
  "the DV audio source pack's SMP is reserved, so it gives no sample rate",
);
/// An audio source pack's reserved `QU`.
pub(super) const QUANTIZATION: CodecFinding = CodecFinding::Warning(
  "dv.quantization",
  "the DV audio source pack's QU is reserved, so it gives no bit depth",
);
/// A consumer audio source pack whose `SMP`, `QU` and channel mode are each defined but not a mode of consumer DV
/// together (`iec-61834-2.md` section 6).
pub(super) const AUDIO_COMBINATION: CodecFinding = CodecFinding::Warning(
  "dv.audio_combination",
  "the DV audio source pack's SMP, QU and channel mode are no mode of consumer DV, so it gives no audio properties",
);
/// An SMPTE audio source pack whose `STYPE` gives other audio channels than the video source pack's format carries
/// (`iec-61834-2.md` section 5).
pub(super) const FORMAT_AUDIO: CodecFinding = CodecFinding::Warning(
  "dv.format_audio",
  "the DV audio source pack's STYPE differs from the channels of the video's format, so it gives no channel count",
);
/// An audio source pack's reserved channel mode, or SMPTE `CHN` or `STYPE`.
pub(super) const CHANNELS: CodecFinding = CodecFinding::Warning(
  "dv.channels",
  "the DV audio source pack's channel mode or audio signal type is reserved, so it gives no channel count",
);
