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

//! ITU-T H.266, sections 7.4.4.1, A.3 and A.4.1: the profile, the tier and the level that a sequence parameter set's
//! `profile_tier_level( )` indicates. A `general_profile_idc` that Annex A reserves indicates no profile, and a
//! `general_level_idc` that it reserves no level; and the High tier below level 4.0, which section A.4.1 forbids, is no
//! tier, while the level stands. At level 15.5 the flag is 1, and decoders ignore a 0, which gives no tier. Each
//! forbidden value is withheld with a finding.

use super::constants::{LEVEL, LEVELS, LOWEST_LEVEL_OF_HIGH_TIER, PROFILE, PROFILES, TIER, UNLIMITED_LEVEL};
use super::sequence::Sequence;
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::agreement::{Named, named};

/// What a `profile_tier_level( )` indicates, each value absent where it was not read or is forbidden.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Indicated {
  /// The profile.
  pub(super) profile: Option<Named>,
  /// The level.
  pub(super) level: Option<Named>,
  /// Whether the tier is the High tier.
  pub(super) high_tier: Option<bool>,
}

/// The name of `code` in `table`.
fn name(table: &[(u8, &'static str)], code: u8) -> Option<&'static str> {
  table.iter().find(|&&(known, _)| known == code).map(|&(_, name)| name)
}

/// What the `profile_tier_level( )` of `set` indicates, each forbidden value withheld with its finding given to
/// `warn`; nothing where the set leaves it to its video parameter set (the maintainer's choice at plan Phase 4, task 9,
/// part 9c).
pub(super) fn indicated(set: &Sequence, warn: &mut dyn FnMut(CodecFinding)) -> Indicated {
  let profile = set
    .profile_indication
    .and_then(|code| named(code, name(&PROFILES, code), || warn(PROFILE)));
  let level = set
    .level_indication
    .and_then(|code| named(code, name(&LEVELS, code), || warn(LEVEL)));
  let high_tier = set.tier_flag.filter(|&high| {
    let Some((level, _)) = level else { return true };
    let allowed = if high {
      level >= LOWEST_LEVEL_OF_HIGH_TIER
    } else {
      level != UNLIMITED_LEVEL
    };
    if !allowed {
      warn(TIER);
    }
    allowed
  });
  Indicated {
    profile,
    level,
    high_tier,
  }
}
