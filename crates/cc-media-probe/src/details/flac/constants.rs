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

//! The constants of the FLAC codec's details: the length of the MD5 checksum, and with the `serde` feature the names
//! of the members of the details' form (`json-output.md` section 8), the largest value of each field that the
//! streaminfo metadata block codes in fewer bits than its type holds (RFC 9639 section 8.2, table 3), and the
//! message of details that reading refuses.

/// The length of the streaminfo's MD5 checksum of the unencoded audio, u(128) (RFC 9639 section 8.2).
pub const MD5_CHECKSUM_LENGTH: usize = 16;

/// The name of the member of the FLAC-specific box's version.
#[cfg(feature = "serde")]
pub const CONFIGURATION_VERSION_MEMBER: &str = "configuration_version";
/// The name of the member of the FLAC-specific box's flags.
#[cfg(feature = "serde")]
pub const CONFIGURATION_FLAGS_MEMBER: &str = "configuration_flags";
/// The name of the member of the minimum block size.
#[cfg(feature = "serde")]
pub const MINIMUM_BLOCK_SIZE_MEMBER: &str = "minimum_block_size";
/// The name of the member of the maximum block size.
#[cfg(feature = "serde")]
pub const MAXIMUM_BLOCK_SIZE_MEMBER: &str = "maximum_block_size";
/// The name of the member of the minimum frame size.
#[cfg(feature = "serde")]
pub const MINIMUM_FRAME_SIZE_MEMBER: &str = "minimum_frame_size";
/// The name of the member of the maximum frame size.
#[cfg(feature = "serde")]
pub const MAXIMUM_FRAME_SIZE_MEMBER: &str = "maximum_frame_size";
/// The name of the member of the sample rate.
#[cfg(feature = "serde")]
pub const SAMPLE_RATE_MEMBER: &str = "sample_rate";
/// The name of the member of the number of channels minus 1.
#[cfg(feature = "serde")]
pub const NUMBER_OF_CHANNELS_MINUS_ONE_MEMBER: &str = "number_of_channels_minus_one";
/// The name of the member of the bits per sample minus 1.
#[cfg(feature = "serde")]
pub const BITS_PER_SAMPLE_MINUS_ONE_MEMBER: &str = "bits_per_sample_minus_one";
/// The name of the member of the total number of interchannel samples.
#[cfg(feature = "serde")]
pub const TOTAL_INTERCHANNEL_SAMPLES_MEMBER: &str = "total_interchannel_samples";
/// The name of the member of the MD5 checksum.
#[cfg(feature = "serde")]
pub const MD5_CHECKSUM_MEMBER: &str = "md5_checksum";
/// The name of the member of the channel mask.
#[cfg(feature = "serde")]
pub const CHANNEL_MASK_MEMBER: &str = "channel_mask";

/// The largest FLAC-specific box flags, 24 bits (`xiph-flac-in-isobmff` 3.3.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const MAXIMUM_CONFIGURATION_FLAGS: u32 = 0xff_ffff;
/// The largest frame size, u(24).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const MAXIMUM_FRAME_SIZE: u32 = 0xff_ffff;
/// The largest sample rate, u(20).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const MAXIMUM_SAMPLE_RATE: u32 = 0xf_ffff;
/// The largest number of channels minus 1, u(3).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const MAXIMUM_NUMBER_OF_CHANNELS_MINUS_ONE: u8 = 7;
/// The largest bits per sample minus 1, u(5).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const MAXIMUM_BITS_PER_SAMPLE_MINUS_ONE: u8 = 31;
/// The largest total number of interchannel samples, u(36).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub const MAXIMUM_TOTAL_INTERCHANNEL_SAMPLES: u64 = 0xf_ffff_ffff;

/// The message of FLAC details with a value beyond the bits that its field codes (`json-output.md` section 8.1).
#[cfg(feature = "serde")]
pub const FLAC_DETAILS_MESSAGE: &str = "a field of FLAC details exceeds the bits that a FLAC header codes it in";
