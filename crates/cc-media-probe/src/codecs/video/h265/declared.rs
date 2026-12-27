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

//! The committed description of ISO/IEC 14496-15, section 3, and ITU-T H.265, sections 7.4.3.2.1 and A.3: the values
//! that a configuration record declares for the stream, its profile, tier and level, its `chromaFormat` and its bit
//! depths, which stand as declared values where the parameter sets establish none, as H.264's record's do (`api.md`
//! section 11.5). A profile, a tier or a level that the specification forbids gives none, with its warning, as a
//! sequence parameter set's does (`conformance.rs`).

use super::conformance::indicated;
use super::constants::{LARGEST_DEPTH_MINUS_EIGHT, RECORD_INDICATION, RESERVED_COMPATIBILITY_FLAGS};
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::agreement::DeclaredValues;
use crate::codecs::video::parameter_sets::constants::MONOCHROME;
use crate::codecs::video::parameter_sets::normalized::{bit_depth, chroma_format};
use crate::details::h265::H265ConfigurationRecordValues;
use crate::details::parameter_sets::ProfileTierLevelValues;

/// The values that `record` declares, each forbidden one withheld with its finding given to `warn`.
pub(super) fn declared_values(
  record: &H265ConfigurationRecordValues,
  warn: &mut impl FnMut(CodecFinding),
) -> DeclaredValues {
  let stated = ProfileTierLevelValues {
    profile_space: record.profile_space,
    tier_flag: record.tier_flag,
    profile_indication: record.profile_indication,
    profile_compatibility_flags: record.profile_compatibility_flags,
    constraint_indicator_flags: record.constraint_indicator_flags,
    level_indication: record.level_indication,
    ..ProfileTierLevelValues::default()
  };
  let indicated = indicated(&stated, RESERVED_COMPATIBILITY_FLAGS, &RECORD_INDICATION, warn);
  let format = record.chroma_format.map(u32::from);
  let depths = [record.bit_depth_luma_minus_eight, record.bit_depth_chroma_minus_eight];
  // Three bits hold no depth beyond the range.
  let depths = depths.map(|depth| depth.map(u32::from));
  DeclaredValues {
    profile: indicated.profile,
    level: indicated.level,
    high_tier: indicated.high_tier,
    bit_depth: bit_depth(depths, format == Some(MONOCHROME), LARGEST_DEPTH_MINUS_EIGHT, || {}),
    chroma_format: format.and_then(chroma_format),
  }
}
