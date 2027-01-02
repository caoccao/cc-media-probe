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

//! The versions of FFV1 (RFC 9043, sections 4.2.1 and 4.2.2) that the details' rules and the reader check.

/// The version whose parameters a key frame holds after `keyframe`, and the one before it (Table 5).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FRAME_VERSIONS: [u32; 2] = [0, 1];
/// The version whose parameters a configuration record holds (Table 5).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RECORD_VERSION: u32 = 3;
/// The first `micro_version` of version 3's stable variant; 0 to 3 are development variants, which "may be
/// incompatible with the stable variants" (Table 6).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STABLE_MICRO_VERSION: u32 = 4;
/// `colorspace_type` 0, YCbCr, whose chroma planes take the subsampling of `log2_h_chroma_subsample` and
/// `log2_v_chroma_subsample` (section 4.2.5).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const YCBCR: u32 = 0;
/// The least power of 2 beyond the exact range, 2^53 - 1, of a report's numbers (R24).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FIRST_BEYOND_EXPONENT: u32 = 53;
/// The largest power of 2 of at most 10,000 decimal digits, the most that an exact value's part holds: 2^33219 has
/// 10,000 (`json-output.md` section 8).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LARGEST_EXACT_EXPONENT: u32 = 33_219;
/// The factors of a chroma format's subsampling, the horizontal and the vertical.
pub(crate) const FACTORS: usize = 2;
/// The fields of the exact values of chroma subsampling factors, the members of a chroma format's subsampling (R24;
/// `json-output.md` sections 5.5 and 8).
pub(crate) const SUBSAMPLING_FIELDS: [&str; FACTORS] = ["chroma_format.horizontal", "chroma_format.vertical"];
/// The input of each of those exact values, the details' field whose power of 2 it is.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SUBSAMPLING_INPUTS: [&str; FACTORS] =
  ["log2_horizontal_chroma_subsample", "log2_vertical_chroma_subsample"];
/// The most quantization table sets, of which a configuration record holds 1 at least (section 4.2.13).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MOST_TABLE_SETS: usize = 8;

/// The RGB value of `colorspace_type` (RFC 9043 Table 8).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const RGB: u32 = 1;
/// The bits of a sample where `bits_per_raw_sample` is absent by design or 0 (section 4.2.7).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) const DEFAULT_BITS: u32 = 8;
