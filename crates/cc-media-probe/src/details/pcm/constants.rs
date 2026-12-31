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

//! Widths and versions in the three PCM descriptions, shared by the reader and the parser.

/// Name of the normalized clock in the exact value list (JSON guide section 8).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RATE_FIELD: &str = "sample_rate";
/// Input of the exact clock in the JSON guide, section 8.2.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RATE_INPUT: &str = "audio_sample_rate_bits";
/// WAVEFORMATEXTENSIBLE, Members, `SubFormat` GUID.
pub(crate) const GUID_BYTES: usize = 16;
/// QuickTime sound sample descriptions and ISO/IEC 23003-5 section 5.1, sample entry type.
pub(crate) const CODE_BYTES: usize = 4;
/// ISO/IEC 23003-5 section 5.1, the signed integer PCM sample entry.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const INTEGER_ENTRY: [u8; CODE_BYTES] = *b"ipcm";
/// ISO/IEC 23003-5 section 5.1, the floating-point PCM sample entry.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FLOAT_ENTRY: [u8; CODE_BYTES] = *b"fpcm";
/// WAVEFORMATEXTENSIBLE, Members, minimum cbSize.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENSION: u16 = 22;
/// WAVEFORMATEXTENSIBLE tag, ITU-R BS.2088-2 section 2.6.2.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENSIBLE: u16 = 0xfffe;
/// QuickTime sound sample description version 2, first possible extension offset in the sample entry.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MINIMUM_SIZE: u32 = 72;
/// QuickTime sound sample description version 2.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SECOND: u16 = 2;
/// ISO/IEC 14496-12 section 4.2, the largest value of a full box's flags.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FLAGS: u32 = 0xff_ffff;

/// Microsoft Audio Subtype GUIDs, integer PCM.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const INTEGER: u16 = 1;
/// Microsoft Audio Subtype GUIDs, IEEE floating point.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FLOAT: u16 = 3;
/// RFC 2361 Appendix A.7 and A.8.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const A_LAW: u16 = 6;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MU_LAW: u16 = 7;
/// QuickTime LPCM flag values, kAudioFormatFlagIsFloat.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FLOAT_FLAG: u32 = 1;
/// QuickTime LPCM flag values, kAudioFormatFlagIsBigEndian.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const BIG_FLAG: u32 = 2;
/// QuickTime LPCM flag values, kAudioFormatFlagIsSignedInteger.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SIGNED_FLAG: u32 = 4;
/// QuickTime Sound sample descriptions, data format codes.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const UNSPECIFIED: [u8; CODE_BYTES] = [0; CODE_BYTES];
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const NONE: [u8; CODE_BYTES] = *b"NONE";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const RAW: [u8; CODE_BYTES] = *b"raw ";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const TWOS: [u8; CODE_BYTES] = *b"twos";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LITTLE: [u8; CODE_BYTES] = *b"sowt";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const INTEGER_24: [u8; CODE_BYTES] = *b"in24";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const INTEGER_32: [u8; CODE_BYTES] = *b"in32";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FLOAT_32: [u8; CODE_BYTES] = *b"fl32";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FLOAT_64: [u8; CODE_BYTES] = *b"fl64";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const A_LAW_CODE: [u8; CODE_BYTES] = *b"alaw";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const MU_LAW_CODE: [u8; CODE_BYTES] = *b"ulaw";
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LINEAR: [u8; CODE_BYTES] = *b"lpcm";
/// ISO/IEC 23003-5 section 5.1, little-endian bit of `format_flags`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LITTLE_FLAG: u8 = 1;
/// QuickTime sampleSize and named data formats, and the RIFF PCM signedness boundary.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const BYTE_BITS: u16 = 8;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EIGHT: u64 = 8;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTEEN: u64 = 16;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const TWENTY_FOUR: u64 = 24;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const THIRTY_TWO: u64 = 32;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SIXTY_FOUR: u64 = 64;
