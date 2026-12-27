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

//! ITU-T H.265, sections 7.4.4, A.3 and A.4.1: the profile, the tier and the level that the general part of a
//! `profile_tier_level( )` indicates, which a parameter set and a configuration record state alike (R36). A
//! `general_profile_space` other than 0 defines none of them; a `general_profile_idc`, or the constraint flags beside
//! it, that Annex A reserves indicates no profile, and a `general_level_idc` that it reserves no level; and the High
//! tier below level 4, which section A.4.1 forbids, is no tier, while the level stands. Level 8.5 has no tier: its
//! `general_tier_flag` is 1, a 0 is reserved, and decoders ignore either. Each forbidden value is withheld with the
//! finding of its source, so that the next source of its precedence can give it, and no source's tier stands beside
//! another's level that does not have it (the review of revisions 248 and 249 of plan Phase 4, task 9). The profile
//! stands beside compatibility flags that contradict it, with a finding, since `general_profile_idc` indicates it by
//! itself in Annex A (the review of revision 250), and beside constraint bits that the syntax of its profile reserves,
//! with one of its own, since decoders ignore them (the review of revision 251). The compatibility flag of an
//! identifier of which the constraint flags beside it indicate no profile contradicts it too, since each annex binds
//! `general_profile_idc` and that flag alike to them (the review of revision 252): an identifier of Annexes G, H and I
//! as one of Annex A, wherever the syntax states the flags, which another identifier can make it do (the review of
//! revision 253): 4 to 11 the nine or the ten flags, and 2 without them `general_one_picture_only_constraint_flag`
//! alone, which every profile of 12, 13 and 14 needs 0 (the review of revision 254). A video parameter set of one
//! layer, whose bitstream has the base layer alone, claims the profiles of Annex A alone, as section 7.4.4 asks, where
//! section F.7.4.4 allows the others beside several layers.

use super::constants::{
  FIRST_COMPATIBILITY_FLAG, LOWEST_LEVEL_OF_HIGH_TIER, NINE_FLAGS, ONE_PICTURE_FLAG, PROFILE_OF_ONE_PICTURE,
  PROFILES_OF_CONSTRAINTS, PROFILES_OF_FOURTEEN_BITS, PROFILES_OF_INDEPENDENT_LAYERS, PROFILES_OF_NINE_FLAGS,
  RESERVED_AFTER_FOUR_FLAGS, RESERVED_AFTER_FOURTEEN_BITS, RESERVED_AFTER_NINE_FLAGS, RESERVED_AROUND_ONE_PICTURE,
  RESERVED_LAST_BIT, RESERVED_SUB_LAYERS, SET_INDICATION, UNLIMITED_LEVEL,
};
use super::names::{combination_specified, level_name, profile_known, profile_name};
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::agreement::{DeclaredValues, Named, SetFields, named};
use crate::details::parameter_sets::ProfileTierLevelValues;

/// The findings of a source, a parameter set or a configuration record, whose fields the specification forbids.
pub(super) struct IndicationFindings {
  /// `general_profile_space` is not 0.
  pub(super) space: CodecFinding,
  /// `general_profile_idc` and the constraint flags indicate no profile of Annex A.
  pub(super) profile: CodecFinding,
  /// `general_profile_compatibility_flag` of `general_profile_idc` is 0, or that of a reserved identifier, or of one of
  /// which the constraint flags indicate no profile, 1.
  pub(super) compatibility: CodecFinding,
  /// A constraint bit that the syntax reserves is not 0.
  pub(super) reserved: CodecFinding,
  /// `general_level_idc` names no level.
  pub(super) level: CodecFinding,
  /// `general_tier_flag` states a tier that the level does not have.
  pub(super) tier: CodecFinding,
}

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

/// What `values` indicate, each forbidden value withheld with its finding of `findings` given to `warn`, where the
/// compatibility flags `reserved` are 0: those of the identifiers that the source may not claim (section 7.4.4).
pub(super) fn indicated(
  values: &ProfileTierLevelValues,
  reserved: u32,
  findings: &IndicationFindings,
  warn: &mut dyn FnMut(CodecFinding),
) -> Indicated {
  match values.profile_space {
    Some(0) => {}
    None => return Indicated::default(),
    Some(_) => {
      warn(findings.space);
      return Indicated::default();
    }
  }
  let profile = profile(values, || warn(findings.profile));
  if let (Some(code), Some(flags)) = (values.profile_indication, values.profile_compatibility_flags) {
    let constraints = values.constraint_indicator_flags;
    let own = flags & compatibility_flag(code) != 0;
    let unindicated = |constraints| claims_unindicated(code, flags, constraints);
    if !own || flags & reserved != 0 || constraints.is_some_and(unindicated) {
      warn(findings.compatibility);
    }
    if constraints.is_some_and(|constraints| constraints & reserved_constraints(code, flags) != 0) {
      warn(findings.reserved);
    }
  }
  let level = values
    .level_indication
    .and_then(|code| named(code, level_name(code), || warn(findings.level)));
  let high_tier = values.tier_flag.filter(|&high| {
    let Some((level, _)) = level else { return true };
    if !conforms(level, high) {
      warn(findings.tier);
    }
    has_tier(level, high)
  });
  Indicated {
    profile,
    level,
    high_tier,
  }
}

/// What the `profile_tier_level( )` of a parameter set, `values`, indicates, where the compatibility flags `reserved`
/// are 0, with the finding of the bits that it states in the places of the sub-layers that it does not have, which
/// decoders ignore (section 7.4.4; the review of revision 252 of plan Phase 4, task 9).
pub(super) fn set_indicated(
  values: &ProfileTierLevelValues,
  reserved: u32,
  warn: &mut dyn FnMut(CodecFinding),
) -> Indicated {
  if values.sub_layer_reserved_bits.is_some_and(|bits| bits != 0) {
    warn(RESERVED_SUB_LAYERS);
  }
  indicated(values, reserved, &SET_INDICATION, warn)
}

/// Whether the `profile_tier_level( )` of `values`, as far as it was read, states a bit other than 0: a sub-layer's own
/// profile or level, which the reader passes over, stands only behind its flag.
pub(super) fn states_bits(values: &ProfileTierLevelValues) -> bool {
  [
    values.profile_space.map(u64::from),
    values.tier_flag.map(u64::from),
    values.profile_indication.map(u64::from),
    values.profile_compatibility_flags.map(u64::from),
    values.constraint_indicator_flags,
    values.level_indication.map(u64::from),
    values.sub_layer_profile_present_flags.map(u64::from),
    values.sub_layer_level_present_flags.map(u64::from),
    values.sub_layer_reserved_bits.map(u64::from),
  ]
  .into_iter()
  .flatten()
  .any(|bits| bits != 0)
}

/// The profile that `values` indicate: an identifier that Annex A reserves is given to `warn` though the set ends after
/// it, and one of a family of profiles waits for the flags that tell them apart.
fn profile(values: &ProfileTierLevelValues, warn: impl FnOnce()) -> Option<Named> {
  let code = values.profile_indication?;
  let name = if profile_known(code) {
    profile_name(code, values.constraint_indicator_flags?)
  } else {
    None
  };
  named(code, name, warn)
}

/// Whether `flags` hold the flag of an identifier, other than `profile`, whose own finding judges it, of which the
/// constraint flags of `constraints` indicate no profile (sections A.3.5 to A.3.8, G.11.1, H.11.1 and I.11.1), by the
/// flags that the syntax states there: beside an identifier of 4 to 11, and beside 2 the one flag of them that it
/// states without one, which alone can then judge a claim of 12, 13 or 14, while the bits in the places of the others
/// are reserved (section 7.3.3).
fn claims_unindicated(profile: u8, flags: u32, constraints: u64) -> bool {
  let (stated, _) = constraint_syntax(flags | compatibility_flag(profile));
  PROFILES_OF_CONSTRAINTS.into_iter().any(|claimed| {
    claimed != profile
      && flags & compatibility_flag(claimed) != 0
      && !combination_specified(claimed, constraints, stated)
  })
}

/// The place of `general_profile_compatibility_flag` of `profile` among the 32.
fn compatibility_flag(profile: u8) -> u32 {
  FIRST_COMPATIBILITY_FLAG.checked_shr(profile.into()).unwrap_or_default()
}

/// The branch that the syntax of the 43 bits after the first four constraint flags takes beside `indicated`, the flags
/// of the identifiers that a set indicates, its `general_profile_idc` among them, which section 7.3.3 asks alike: the
/// flags that it states, in the places of `PROFILES`, and the bits among the 48 that it reserves.
fn constraint_syntax(indicated: u32) -> (u16, u64) {
  let any_of = |profiles: u32| indicated & profiles != 0;
  if any_of(PROFILES_OF_FOURTEEN_BITS) {
    (u16::MAX, RESERVED_AFTER_FOURTEEN_BITS)
  } else if any_of(PROFILES_OF_NINE_FLAGS) {
    (NINE_FLAGS, RESERVED_AFTER_NINE_FLAGS)
  } else if any_of(PROFILE_OF_ONE_PICTURE) {
    (ONE_PICTURE_FLAG, RESERVED_AROUND_ONE_PICTURE)
  } else {
    (0, RESERVED_AFTER_FOUR_FLAGS)
  }
}

/// The bits that the syntax of the 48 constraint bits reserves, which are 0, beside `profile`, a
/// `general_profile_idc`, and `flags`, those of its compatibility.
fn reserved_constraints(profile: u8, flags: u32) -> u64 {
  let indicated = flags | compatibility_flag(profile);
  let (_, after) = constraint_syntax(indicated);
  let last = if indicated & PROFILES_OF_INDEPENDENT_LAYERS == 0 {
    RESERVED_LAST_BIT
  } else {
    0
  };
  after | last
}

/// Whether section A.4.1 allows a `general_tier_flag` of 1, where `high`, or else of 0 beside `level`, a
/// `general_level_idc`: 1 from level 4 on, and 0 at every level but 8.5.
fn conforms(level: u8, high: bool) -> bool {
  if high {
    level >= LOWEST_LEVEL_OF_HIGH_TIER
  } else {
    level != UNLIMITED_LEVEL
  }
}

/// Whether `level` has the High tier, where `high`, or else the Main tier; level 8.5 has neither, since decoders ignore
/// its flag (section A.4.1).
fn has_tier(level: u8, high: bool) -> bool {
  level != UNLIMITED_LEVEL && conforms(level, high)
}

/// `declared`, what the record declares, as it can stand beside `sets`, what the parameter sets give: without its tier
/// where the sets' level does not have it, as none has at level 8.5, and without its level where that does not have the
/// sets' tier. The sets' own tier and level, and the record's, were judged beside one another where they were read.
pub(super) fn beside(mut declared: DeclaredValues, sets: &SetFields) -> DeclaredValues {
  let level = sets.level.or(declared.level);
  let high_tier = sets.high_tier.or(declared.high_tier);
  if let (Some((level, _)), Some(high)) = (level, high_tier)
    && !has_tier(level, high)
  {
    (declared.level, declared.high_tier) = (None, None);
  }
  declared
}
