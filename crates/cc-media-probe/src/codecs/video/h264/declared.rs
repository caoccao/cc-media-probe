/*
* Copyright (c) 2026. caoccao.com Sam Cao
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
//! plan Phase 4, task 8, part 8b). A level that names no level of the record's profile, or a bit depth beyond 14, gives
//! none, with its warning, which names the record (the review of revision 224).

use super::constants::{EIGHT_BITS, LARGEST_DEPTH_MINUS_EIGHT, MONOCHROME, RECORD_BIT_DEPTH, RECORD_LEVEL};
use super::names::{level_name, profile_known, profile_name};
use super::normalized::chroma;
use super::warnings::Warnings;
use crate::codecs::CodecFinding;
use crate::details::h264::H264ConfigurationRecordValues;
use crate::model::ChromaFormat;

/// The values that a configuration record declares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DeclaredValues {
  /// `AVCProfileIndication` with the name of the profile that it and the constraint set flags of
  /// `profile_compatibility` indicate.
  pub(super) profile: Option<(u8, Option<&'static str>)>,
  /// `AVCLevelIndication` with the level that it names.
  pub(super) level: Option<(u8, Option<&'static str>)>,
  /// The common bit depth that the extension states.
  pub(super) bit_depth: Option<u64>,
  /// The chroma format that the extension states.
  pub(super) chroma_format: Option<ChromaFormat>,
}

impl DeclaredValues {
  /// The values that `record` declares, each forbidden one withheld with its finding given to `warn`.
  pub(super) fn of(record: &H264ConfigurationRecordValues, warn: &mut impl FnMut(CodecFinding)) -> Self {
    let profile = record.profile_indication;
    let flags = record.profile_compatibility.unwrap_or_default();
    let mut level = record
      .level_indication
      .map(|level| (level, level_name(profile.unwrap_or_default(), flags, level)));
    if profile.is_some_and(profile_known) && level.is_some_and(|(_, name)| name.is_none()) {
      warn(RECORD_LEVEL);
      level = None;
    }
    let format = record.chroma_format.map(u32::from);
    let depths = [record.bit_depth_luma_minus_eight, record.bit_depth_chroma_minus_eight];
    let bit_depth = if depths
      .iter()
      .flatten()
      .any(|&depth| u32::from(depth) > LARGEST_DEPTH_MINUS_EIGHT)
    {
      warn(RECORD_BIT_DEPTH);
      None
    } else if let [Some(luma), Some(chroma)] = depths {
      (format == Some(MONOCHROME) || luma == chroma).then(|| u64::from(u32::from(luma).saturating_add(EIGHT_BITS)))
    } else {
      None
    };
    Self {
      profile: profile.map(|profile| (profile, profile_name(profile, flags))),
      level,
      bit_depth,
      chroma_format: format.and_then(|format| chroma(format, &mut Warnings::default())),
    }
  }
}
