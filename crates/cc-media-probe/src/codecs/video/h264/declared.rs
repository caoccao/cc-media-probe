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

//! The committed description of ISO/IEC 14496-15, section 2, and ITU-T H.264, sections 7.4.2.1.1 and A.3: the values
//! that a configuration record declares for the stream, its `AVCProfileIndication` with the constraint set flags of
//! `profile_compatibility`, its `AVCLevelIndication`, and its High-profile extension's `chroma_format` and bit depths,
//! which stand as declared values where the parameter sets establish none, as a cut, missing candidates, candidates
//! that disagree or a forbidden value of the primary set leave them (`api.md` section 11.5; the maintainer's choice at
//! plan Phase 4, task 8, part 8b). A profile that the specification reserves, a level that names no level of the
//! record's profile, or a bit depth beyond 14, gives none, with its warning, which names the record (the review of
//! revision 224; the maintainer's choice at the review of revision 250 of task 9).

use super::constants::{LARGEST_DEPTH_MINUS_EIGHT, RECORD_BIT_DEPTH, RECORD_LEVEL, RECORD_PROFILE};
use super::names::indicated;
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::agreement::DeclaredValues;
use crate::codecs::video::parameter_sets::constants::MONOCHROME;
use crate::codecs::video::parameter_sets::normalized::{bit_depth, chroma_format};
use crate::details::h264::H264ConfigurationRecordValues;

/// The values that `record` declares, each forbidden one withheld with its finding given to `warn`.
pub(super) fn declared_values(
  record: &H264ConfigurationRecordValues,
  warn: &mut impl FnMut(CodecFinding),
) -> DeclaredValues {
  let stated = (
    record.profile_indication,
    record.profile_compatibility,
    record.level_indication,
  );
  let (profile, level) = indicated(stated, (RECORD_PROFILE, RECORD_LEVEL), warn);
  let format = record.chroma_format.map(u32::from);
  let depths = [record.bit_depth_luma_minus_eight, record.bit_depth_chroma_minus_eight];
  let depths = depths.map(|depth| depth.map(u32::from));
  let bit_depth = bit_depth(depths, format == Some(MONOCHROME), LARGEST_DEPTH_MINUS_EIGHT, || {
    warn(RECORD_BIT_DEPTH);
  });
  DeclaredValues {
    profile,
    level,
    high_tier: None,
    bit_depth,
    chroma_format: format.and_then(chroma_format),
  }
}
