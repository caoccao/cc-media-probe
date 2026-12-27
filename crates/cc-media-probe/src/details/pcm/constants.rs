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
