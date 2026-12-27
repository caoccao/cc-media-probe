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

//! WAVEFORMATEX and WAVEFORMATEXTENSIBLE, Members. QuickTime Sound sample descriptions versions
//! 0 to 2, including LPCM flag values. ISO/IEC 23003-5 section 5.1.

use crate::codecs::CodecFinding;
use crate::details::pcm::constants::CODE_BYTES;
pub(crate) use crate::details::pcm::constants::{FLOAT_ENTRY, INTEGER_ENTRY};

/// Fixed fields, including offsets into the bounded record (plan section 7.4).
pub(super) const CONTINUATION_SIZE: usize = 272;
/// ISO/IEC 23003-5 section 5.1, flags, `format_flags` and `PCM_sample_size` after version zero.
pub(super) const CONFIGURATION_REMAINDER: usize = 5;
/// Microsoft Audio Subtype GUIDs, integer PCM.
pub(super) const INTEGER: u16 = 1;
/// Microsoft Audio Subtype GUIDs, IEEE floating point.
pub(super) const FLOAT: u16 = 3;
/// RFC 2361 Appendix A.7 and A.8.
pub(super) const A_LAW: u16 = 6;
pub(super) const MU_LAW: u16 = 7;
/// QuickTime sound sample description version 1, Bytes per sample for more than eight bits.
pub(super) const TWO_BYTES: u64 = 2;
/// QuickTime sound sample descriptions versions 0 and 1, Number of channels.
pub(super) const STEREO: u16 = 2;
/// QuickTime sound sample description version 2, always3.
pub(super) const FIXED_CHANNELS: u16 = 3;
/// QuickTime sound sample description version 2, always16.
pub(super) const FIXED_SIZE: u16 = 16;
/// QuickTime sound sample description version 1, Redefined sample tables, and version 2, alwaysMinus2.
pub(super) const FIXED_COMPRESSION: i16 = -2;
/// QuickTime sound sample description version 2, always65536.
pub(super) const FIXED_RATE: u32 = 65_536;
/// QuickTime sound sample description version 2, always7F000000.
pub(super) const FIXED_WORD: u32 = 0x7f00_0000;
/// QuickTime version 0 and 1, sampleRate is 16.16.
pub(super) const FRACTION: u32 = 16;
/// QuickTime LPCM flag values, kAudioFormatFlagIsFloat.
pub(super) const FLOAT_FLAG: u32 = 1;
/// QuickTime LPCM flag values, kAudioFormatFlagIsBigEndian.
pub(super) const BIG_FLAG: u32 = 2;
/// QuickTime LPCM flag values, kAudioFormatFlagIsSignedInteger.
pub(super) const SIGNED_FLAG: u32 = 4;
/// QuickTime Sound sample descriptions, data format codes.
pub(super) const UNSPECIFIED: [u8; CODE_BYTES] = [0; CODE_BYTES];
pub(super) const NONE: [u8; CODE_BYTES] = *b"NONE";
pub(super) const RAW: [u8; CODE_BYTES] = *b"raw ";
pub(super) const TWOS: [u8; CODE_BYTES] = *b"twos";
pub(super) const LITTLE: [u8; CODE_BYTES] = *b"sowt";
pub(super) const INTEGER_24: [u8; CODE_BYTES] = *b"in24";
pub(super) const INTEGER_32: [u8; CODE_BYTES] = *b"in32";
pub(super) const FLOAT_32: [u8; CODE_BYTES] = *b"fl32";
pub(super) const FLOAT_64: [u8; CODE_BYTES] = *b"fl64";
pub(super) const A_LAW_CODE: [u8; CODE_BYTES] = *b"alaw";
pub(super) const MU_LAW_CODE: [u8; CODE_BYTES] = *b"ulaw";
pub(super) const LINEAR: [u8; CODE_BYTES] = *b"lpcm";
/// ISO/IEC 23003-5 section 5.1, formats, supported widths and `format_flags` bit.
pub(super) const INTEGER_WIDTHS: &[u8] = &[16, 24, 32];
pub(super) const FLOAT_WIDTHS: &[u8] = &[32, 64];
pub(super) const LITTLE_FLAG: u8 = 1;
/// QuickTime sampleSize and named data formats, and the RIFF PCM signedness boundary.
pub(super) const BYTE_BITS: u16 = 8;
pub(super) const EIGHT: u64 = 8;
pub(super) const SIXTEEN: u64 = 16;
pub(super) const TWENTY_FOUR: u64 = 24;
pub(super) const THIRTY_TWO: u64 = 32;
pub(super) const SIXTY_FOUR: u64 = 64;
pub(super) const MASK: CodecFinding = CodecFinding::Warning(
  "pcm.channel_mask",
  "the WAVE channel mask names more positions than channels or an undefined speaker",
);
pub(super) const PRECISION: CodecFinding =
  CodecFinding::Warning("pcm.valid_bits", "the valid precision must fit the sample container");
pub(super) const WIDTH: CodecFinding =
  CodecFinding::Warning("pcm.sample_size", "the sample size is invalid for this encoding");
pub(super) const FLAGS: CodecFinding = CodecFinding::Warning(
  "pcm.reserved_flags",
  "the reserved PCM configuration flags must be zero",
);
pub(super) const CLOCK: CodecFinding =
  CodecFinding::Warning("pcm.sample_rate", "the sound sample rate must be finite and positive");
pub(super) const RANGE: CodecFinding = CodecFinding::Warning(
  "pcm.sample_rate_range",
  "the sample rate lies outside the exact rational range",
);
pub(super) const ALIGNMENT: CodecFinding = CodecFinding::Warning(
  "pcm.block_alignment",
  "nBlockAlign must equal the byte width of a WAVE sample frame",
);
pub(super) const AVERAGE: CodecFinding = CodecFinding::Warning(
  "pcm.average_bytes_per_second",
  "nAvgBytesPerSec must match the sample rate and the stored PCM frame width",
);
pub(super) const SAMPLE_BYTES: CodecFinding = CodecFinding::Warning(
  "pcm.bytes_per_sample",
  "QuickTime bytesPerSample must match the sample format",
);
pub(super) const OLD_CHANNELS: CodecFinding = CodecFinding::Warning(
  "pcm.number_of_channels",
  "QuickTime sound descriptions of version 0 or 1 must be mono or stereo",
);
pub(super) const REVISION: CodecFinding =
  CodecFinding::Warning("pcm.revision_level", "QuickTime revisionLevel must be zero");
pub(super) const VENDOR: CodecFinding = CodecFinding::Warning("pcm.vendor", "QuickTime vendor must be zero");
pub(super) const COMPRESSION: CodecFinding = CodecFinding::Warning(
  "pcm.compression_identifier",
  "QuickTime compressionID must be zero in version 0 and zero or -2 in version 1",
);
pub(super) const PACKET_SIZE: CodecFinding =
  CodecFinding::Warning("pcm.packet_size", "QuickTime packetSize must be zero");
pub(super) const CHANNELS_FIELD: CodecFinding = CodecFinding::Warning("pcm.always_3", "QuickTime always3 must be 3");
pub(super) const SIZE_FIELD: CodecFinding = CodecFinding::Warning("pcm.always_16", "QuickTime always16 must be 16");
pub(super) const COMPRESSION_FIELD: CodecFinding =
  CodecFinding::Warning("pcm.always_minus_2", "QuickTime alwaysMinus2 must be -2");
pub(super) const PACKET_FIELD: CodecFinding = CodecFinding::Warning("pcm.always_0", "QuickTime always0 must be 0");
pub(super) const RATE_FIELD: CodecFinding =
  CodecFinding::Warning("pcm.always_65536", "QuickTime always65536 must be 65536");
pub(super) const WORD_FIELD: CodecFinding =
  CodecFinding::Warning("pcm.always_7f000000", "QuickTime always7F000000 must be 0x7F000000");
