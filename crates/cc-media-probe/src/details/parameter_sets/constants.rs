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

//! The widths and values that the parameter sets of H.264, H.265 and H.266 share, and the messages of their form (ITU-T
//! H.264, sections 7.3.2.1.1, 9.1 and E.1.1; ITU-T H.265, sections 7.3.2, 9.2 and E.2.1; ITU-T H.266, sections 7.3.2
//! and 9.2, with ITU-T H.274, section 7.2).

/// The message of a decimal string that is not a canonical number within its width (`json-output.md` section 5.4).
#[cfg(feature = "serde")]
pub(crate) const DECIMAL_MESSAGE: &str =
  "an identifier or count of a parameter set is not a canonical decimal string within its width";
/// The message of a list of a parameter set that holds more values than its syntax allows.
#[cfg(feature = "serde")]
pub(crate) const ENTRIES_MESSAGE: &str = "a list of a parameter set holds more values than its syntax allows";
/// The bits of `profile_idc`, `level_idc`, `aspect_ratio_idc` and each color code point (sections 7.3.2.1.1 and E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const BYTE_BITS: u32 = 8;
/// The bits of `sar_width`, `sar_height` (section E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SAMPLE_ASPECT_RATIO_BITS: u32 = 16;
/// The bits of `video_format` (section E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const VIDEO_FORMAT_BITS: u32 = 3;
/// The bits of `num_units_in_tick` and `time_scale` (section E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const TICK_BITS: u32 = 32;
/// The bits of H.265's `max_sub_layers_minus1` and of H.266's `max_sublayers_minus1` of a video and of a sequence
/// parameter set (ITU-T H.265, sections 7.3.2.1 and 7.3.2.2.1; ITU-T H.266, sections 7.3.2.3 and 7.3.2.4).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SUBLAYER_COUNT_BITS: u32 = 3;
/// The largest value of those fields (ITU-T H.265, sections 7.4.3.1 and 7.4.3.2.1; ITU-T H.266, sections 7.4.3.3 and
/// 7.4.3.4).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_SUBLAYERS_MINUS_ONE: u8 = 6;
/// The fewest bits of an Exp-Golomb code, `1` for codeNum 0 (section 9.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const FEWEST_CODE_BITS: u64 = 1;
/// `aspect_ratio_idc` 255, `Extended_SAR`, which reads `sar_width` and `sar_height` (Table E-1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const EXTENDED_SAMPLE_ASPECT_RATIO: u8 = 255;
