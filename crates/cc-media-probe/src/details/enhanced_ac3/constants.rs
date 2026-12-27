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

//! The widths of the E-AC-3 syntax elements that the details keep (ETSI TS 102 366, annex E section E.1.2.2, annex F
//! section F.6.1).

/// The message of a substream record whose own members break its rules: a field beyond the width of its syntax
/// element, or fields that make neither a syncframe's header nor an entry of the box in order (`json-output.md` section
/// 8.4).
#[cfg(feature = "serde")]
pub(super) const RECORD_MESSAGE: &str =
  "an E-AC-3 substream record exceeds a width, or makes neither a syncframe header nor a box entry";
/// The fields of an entry of the E-AC-3 specific box that the details give a place: `fscod`, `bsid`, the reserved bit,
/// `asvc`, `bsmod`, `acmod`, `lfeon`, the three reserved bits, `num_dep_sub` and `chan_loc` (section F.6.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(super) const ENTRY_FIELDS: usize = 10;
/// The bits of `numblkscod` (section E.1.3.1.5).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const BLOCK_COUNT_CODE_BITS: u32 = 2;
/// The bits of `chanmap` (section E.1.3.1.8).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const CHANNEL_MAP_BITS: u32 = 16;
/// The bits of `data_rate` (section F.6.2.2).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const DATA_RATE_BITS: u32 = 13;
/// The bits of `num_ind_sub` (section F.6.2.3).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const INDEPENDENT_SUBSTREAMS_BITS: u32 = 3;
/// The bits of `num_dep_sub` (section F.6.2.12).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const DEPENDENT_SUBSTREAMS_BITS: u32 = 4;
/// The bits of `chan_loc` (section F.6.2.13).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const CHANNEL_LOCATIONS_BITS: u32 = 9;
/// The reserved bits before `asvc` in an entry of the E-AC-3 specific box (section F.6.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const ENTRY_RESERVED_BITS: u32 = 1;
/// The reserved bits before `num_dep_sub` (section F.6.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const DEPENDENT_RESERVED_BITS: u32 = 3;
/// The `strmtyp` of a dependent substream (table E.1.1).
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const DEPENDENT: u8 = 1;
/// The substreams of program 0 that the syncframes give: independent substream 0 and its up to 8 dependent
/// substreams (section E.1.3.1.2), as many as the independent substreams of the box's entries, 8, and one more.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PROGRAM_SUBSTREAMS: usize = 9;
