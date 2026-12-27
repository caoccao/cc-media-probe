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

//! AV1 Bitstream & Decoding Process Specification, sections 5.5 and 6.4, annex A.2, and the AV1 ISO binding, section
//! 2.3.4: what a sequence header and a configuration record each state of the fields that the record restates. The
//! sequence header states each once the fields that set it are read; the record states each that its profile and its
//! other fields allow, and one that they do not warns and states nothing. Where the two disagree, the sequence header's
//! value stands, with a warning that names the record's field (the maintainer's choice at plan Phase 4, task 6).

use super::constants::{
  RECORD_BIT_DEPTH, RECORD_LEVEL, RECORD_MONOCHROME, RECORD_PROFILE, RECORD_SAMPLE_POSITION, RECORD_SUBSAMPLING,
  RECORD_TIER,
};
use crate::codecs::CodecFinding;
use crate::codecs::video::constants::{EIGHT_BITS, TEN_BITS, TWELVE_BITS};
use crate::details::av1::constants::{
  HIGH_PROFILE, LAST_PROFILE, LAST_UNTIERED_LEVEL, PROFESSIONAL_PROFILE, RECORD_VERSION, SRGB_CODE_POINTS,
};
use crate::details::av1::{Av1CodecConfigurationValues, Av1OperatingPointValues, Av1Values};

/// The fields that a sequence header and a configuration record both state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Stated {
  /// `seq_profile`, 0 to 2.
  pub(super) profile: Option<u8>,
  /// The first operating point's `seq_level_idx`.
  pub(super) level: Option<u8>,
  /// The first operating point's `seq_tier`, 0 where the header reads none.
  pub(super) tier: Option<bool>,
  /// The bit depth.
  pub(super) depth: Option<u8>,
  /// `mono_chrome`, 0 where the header reads none.
  pub(super) monochrome: Option<bool>,
  /// `subsampling_x` and `subsampling_y`, as `color_config()` reads or sets them.
  pub(super) subsampling: Option<(bool, bool)>,
  /// `chroma_sample_position`, 0 where `color_config()` reads none.
  pub(super) position: Option<u8>,
}

/// The bit depth of `profile` with `high_bitdepth` and `twelve_bit` (section 5.5.2).
fn depth(profile: u8, high: bool, twelve: bool) -> u8 {
  match (high, profile == PROFESSIONAL_PROFILE && twelve) {
    (false, _) => EIGHT_BITS,
    (true, false) => TEN_BITS,
    (true, true) => TWELVE_BITS,
  }
}

/// Whether `profile`, at 12 bits where `twelve`, allows monochrome where `monochrome` and `subsampling`,
/// `(subsampling_x, subsampling_y)`, otherwise (section 6.4.1; annex A.2): the Main profile 4:2:0 and monochrome, the High
/// profile 4:4:4, and the Professional profile 4:2:2 and monochrome at 8 and 10 bits, and also 4:2:0 and 4:4:4 at 12.
/// Monochrome sets both subsampling flags (section 5.5.2).
pub(super) fn subsampling_allowed(profile: u8, twelve: bool, monochrome: bool, subsampling: (bool, bool)) -> bool {
  let (horizontal, vertical) = subsampling;
  if monochrome {
    return profile != HIGH_PROFILE && horizontal && vertical;
  }
  match profile {
    0 => horizontal && vertical,
    HIGH_PROFILE => !horizontal && !vertical,
    _ if twelve => horizontal || !vertical,
    _ => horizontal && !vertical,
  }
}

/// What the sequence header of `values` and `points` states, each field once the fields that set it are read.
pub(super) fn header(values: &Av1Values, points: &[Av1OperatingPointValues]) -> Stated {
  let Some(profile) = values.sequence_profile.filter(|&profile| profile <= LAST_PROFILE) else {
    return Stated::default();
  };
  let first = points.first().copied().unwrap_or_default();
  let level = first.sequence_level_index;
  let untiered =
    values.reduced_still_picture_header == Some(true) || level.is_some_and(|level| level <= LAST_UNTIERED_LEVEL);
  let tier = level.and(if untiered { Some(false) } else { first.sequence_tier });
  let professional = profile == PROFESSIONAL_PROFILE;
  let twelve = match values.high_bit_depth {
    Some(true) if professional => values.twelve_bit,
    Some(_) => Some(false),
    None => None,
  };
  let depth = values
    .high_bit_depth
    .zip(twelve)
    .map(|(high, twelve)| depth(profile, high, twelve));
  let monochrome = if profile == HIGH_PROFILE {
    values.high_bit_depth.map(|_| false)
  } else {
    values.monochrome
  };
  let code_points = [
    values.color_primaries,
    values.transfer_characteristics,
    values.matrix_coefficients,
  ];
  let srgb = values.color_description_present_flag == Some(true) && code_points == SRGB_CODE_POINTS.map(Some);
  let subsampling = match monochrome {
    Some(true) => Some((true, true)),
    Some(false) if srgb => Some((false, false)),
    Some(false) if professional && twelve == Some(true) => match values.subsampling_x {
      Some(true) => values.subsampling_y.map(|vertical| (true, vertical)),
      horizontal => horizontal.map(|horizontal| (horizontal, false)),
    },
    Some(false) => values.color_range.map(|_| (profile != HIGH_PROFILE, profile == 0)),
    None => None,
  };
  let position = match (monochrome, subsampling) {
    (Some(false), Some((true, true))) => values.chroma_sample_position,
    (Some(_), Some(_)) => Some(0),
    _ => None,
  };
  Stated {
    profile: Some(profile),
    level,
    tier,
    depth,
    monochrome,
    subsampling,
    position,
  }
}

/// What a configuration record of version 1 states, a field that its profile and its other fields do not allow warning
/// and stating nothing, and its fields that differ from what its sequence header, `header`, states warning too, each
/// field once.
pub(super) fn record(
  configuration: &Av1CodecConfigurationValues,
  header: &Stated,
  findings: &mut Vec<CodecFinding>,
) -> Stated {
  if configuration.version != Some(RECORD_VERSION) {
    return Stated::default();
  }
  let profile = configuration
    .sequence_profile
    .filter(|&profile| profile <= LAST_PROFILE);
  let level = configuration.sequence_level_index;
  let tier = configuration.sequence_tier;
  let twelve = configuration.twelve_bit;
  let high = configuration.high_bit_depth;
  let depth = profile
    .zip(high)
    .zip(twelve)
    .map(|((profile, high), twelve)| depth(profile, high, twelve));
  let twelve_read = profile == Some(PROFESSIONAL_PROFILE) && high == Some(true);
  let monochrome = configuration.monochrome;
  let subsampling = configuration
    .chroma_subsampling_x
    .zip(configuration.chroma_subsampling_y);
  let position = configuration.chroma_sample_position;
  let allowed = profile
    .zip(monochrome)
    .zip(subsampling)
    .is_none_or(|((profile, monochrome), subsampling)| {
      subsampling_allowed(profile, twelve == Some(true), monochrome, subsampling)
    });
  let quarter = monochrome == Some(false) && subsampling == Some((true, true));
  let wrong_profile = profile.is_some() && header.profile.is_some() && profile != header.profile;
  let wrong_tier =
    tier == Some(true) && level.is_some_and(|level| level <= LAST_UNTIERED_LEVEL) || differs(tier, header.tier);
  let wrong_depth = twelve == Some(true) && !twelve_read || differs(depth, header.depth);
  let wrong_monochrome =
    monochrome == Some(true) && profile == Some(HIGH_PROFILE) || differs(monochrome, header.monochrome);
  let wrong_subsampling = !allowed || differs(subsampling, header.subsampling);
  let wrong_position = position.is_some_and(|position| position != 0) && subsampling.is_some() && !quarter
    || differs(position, header.position);
  for (wrong, finding) in [
    (wrong_profile, RECORD_PROFILE),
    (differs(level, header.level), RECORD_LEVEL),
    (wrong_tier, RECORD_TIER),
    (wrong_depth, RECORD_BIT_DEPTH),
    (wrong_monochrome, RECORD_MONOCHROME),
    (wrong_subsampling, RECORD_SUBSAMPLING),
    (wrong_position, RECORD_SAMPLE_POSITION),
  ] {
    if wrong {
      findings.push(finding);
    }
  }
  Stated {
    profile,
    level,
    tier: tier.filter(|_| !wrong_tier),
    depth: depth.filter(|_| !wrong_depth),
    monochrome: monochrome.filter(|_| !wrong_monochrome),
    subsampling: subsampling.filter(|_| !wrong_subsampling),
    position: position.filter(|_| !wrong_position),
  }
}

/// Whether a record's value and its sequence header's are both stated and differ.
fn differs<Value: PartialEq>(record: Option<Value>, header: Option<Value>) -> bool {
  record.zip(header).is_some_and(|(record, header)| record != header)
}

impl Stated {
  /// Each field that the sequence header states, `self`, or else the record's.
  pub(super) fn or(self, record: Stated) -> Stated {
    Stated {
      profile: self.profile.or(record.profile),
      level: self.level.or(record.level),
      tier: self.tier.or(record.tier),
      depth: self.depth.or(record.depth),
      monochrome: self.monochrome.or(record.monochrome),
      subsampling: self.subsampling.or(record.subsampling),
      position: self.position.or(record.position),
    }
  }
}
