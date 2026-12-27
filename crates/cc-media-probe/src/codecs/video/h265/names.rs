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

//! ITU-T H.265, sections A.3 and A.4.1: the name of a profile, by `general_profile_idc` and the constraint flags that
//! indicate a profile of its family (Tables A.2, A.3, A.5 and A.7), and of a level, by `general_level_idc`, 30 times
//! the level; and whether a combination of those flags indicates a profile of an identifier, those of Annexes G, H and
//! I among them.

use super::constants::{
  CONSTRAINT_FLAGS_MASK, CONSTRAINT_FLAGS_SHIFT, FOURTEEN_BIT_FLAG, FOURTEEN_BIT_PLACE, LAYERED_PROFILES, LEVELS,
  PROFILES,
};

/// The constraint flags among the 48 constraint bits `constraints`, as the tables order them.
fn table_flags(constraints: u64) -> u16 {
  // general_max_12bit_constraint_flag to general_lower_bit_rate_constraint_flag, below
  // general_max_14bit_constraint_flag
  let shifted = constraints.checked_shr(CONSTRAINT_FLAGS_SHIFT).unwrap_or_default() & CONSTRAINT_FLAGS_MASK;
  let fourteen = if constraints & FOURTEEN_BIT_FLAG == 0 {
    0
  } else {
    FOURTEEN_BIT_PLACE
  };
  u16::try_from(shifted | fourteen).unwrap_or_default()
}

/// The name of the profile that `profile` and the 48 constraint bits `constraints` indicate; none for a combination
/// that the specification reserves or does not define for a base layer.
pub(super) fn profile_name(profile: u8, constraints: u64) -> Option<&'static str> {
  let flags = table_flags(constraints);
  PROFILES
    .iter()
    .find_map(|&(code, mask, value, name)| (code == profile && flags & mask == value).then_some(name))
}

/// Whether the constraint flags of the 48 bits `constraints` indicate a profile of `profile`, one of
/// `PROFILES_OF_CONSTRAINTS`, by those of the flags that the syntax states there, `stated`, in the places of
/// `PROFILES`: any combination does where it states none.
pub(super) fn combination_specified(profile: u8, constraints: u64, stated: u16) -> bool {
  let flags = table_flags(constraints);
  let families = PROFILES.iter().map(|&(code, mask, value, _)| (code, mask, value));
  families
    .chain(LAYERED_PROFILES.iter().copied())
    .any(|(code, mask, value)| code == profile && (flags ^ value) & mask & stated == 0)
}

/// Whether Annex A specifies `profile`, a `general_profile_idc`, by whatever constraint flags.
pub(super) fn profile_known(profile: u8) -> bool {
  PROFILES.iter().any(|&(code, ..)| code == profile)
}

/// The name of the level of `level`, a `general_level_idc`; none where it names no level of Table A.8 or 8.5.
pub(super) fn level_name(level: u8) -> Option<&'static str> {
  LEVELS.iter().find(|&&(code, _)| code == level).map(|&(_, name)| name)
}
