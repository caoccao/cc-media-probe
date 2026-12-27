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

//! ITU-T H.264, sections A.2, A.3, F.6, G.6, H.6 and I.6: the names of a profile, by `profile_idc` and the constraint
//! set flags that indicate a profile of it, and of a level, by `level_idc`, which names level 1b with
//! `constraint_set3_flag` for the Baseline, Main and Extended profiles and by 9 for every other profile.

use super::constants::CONSTRAINT_SET_3;
use super::constants::{ELEVEN_FOR_ONE_B, LEVEL_ELEVEN, LEVEL_NINE, LEVELS, ONE_B, PROFILES};
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::agreement::{Named, named};

/// The profile and the level that `profile`, a `profile_idc`, and `level`, a `level_idc`, indicate beside the
/// constraint byte `flags`: each absent where it was not read, and where the specification reserves it and so names
/// nothing by it, with its finding, `reserved_profile` or `reserved_level`, given to `warn` (section A.2; the
/// maintainer's choice at the review of revision 250 of plan Phase 4, task 9).
pub(super) fn indicated(
  (profile, flags, level): (Option<u8>, Option<u8>, Option<u8>),
  (reserved_profile, reserved_level): (CodecFinding, CodecFinding),
  warn: &mut dyn FnMut(CodecFinding),
) -> (Option<Named>, Option<Named>) {
  let flags = flags.unwrap_or_default();
  let of_level = |code: u8| level_name(profile.unwrap_or_default(), flags, code);
  (
    profile.and_then(|code| named(code, profile_name(code, flags), || warn(reserved_profile))),
    level.and_then(|code| named(code, of_level(code), || warn(reserved_level))),
  )
}

/// The name of the profile that `profile` and the constraint byte `flags` indicate; none for a `profile_idc` that the
/// specification does not define.
pub(super) fn profile_name(profile: u8, flags: u8) -> Option<&'static str> {
  PROFILES
    .iter()
    .find_map(|&(code, needed, name)| (code == profile && flags & needed == needed).then_some(name))
}

/// Whether the specification defines `profile`.
fn profile_known(profile: u8) -> bool {
  PROFILES.iter().any(|&(code, _, _)| code == profile)
}

/// The name of the level that `level` names for `profile` with the constraint byte `flags`; none for a `level_idc`
/// that names no level of Table A-1, and for 9 and 11 under a profile that the specification does not define, whose
/// level 1b is not known.
pub(super) fn level_name(profile: u8, flags: u8, level: u8) -> Option<&'static str> {
  let eleven = ELEVEN_FOR_ONE_B.contains(&profile);
  let known = profile_known(profile);
  match level {
    LEVEL_ELEVEN if eleven && flags & CONSTRAINT_SET_3 != 0 => Some(ONE_B),
    LEVEL_NINE if known && !eleven => Some(ONE_B),
    LEVEL_NINE | LEVEL_ELEVEN if !known => None,
    _ => LEVELS.iter().find(|&&(code, _)| code == level).map(|&(_, name)| name),
  }
}
