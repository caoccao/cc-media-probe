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

//! The normalized fields that one sequence parameter set gives, and those on which the sets that the first picture
//! could activate agree while no observed activation names the primary set (ITU-T H.264, section 7.4.1.2.1; ITU-T
//! H.265, section 7.4.2.4.2; ITU-T H.266, section 7.4.3.4; `api.md` section 11.5; R36). A field comes from the sets only where every candidate gives
//! the same value, so that copies with the same content agree; candidates that disagree on a field rule the sets out as
//! its evidence, and the finding names it. A configuration record's declared values stand where the sets establish
//! none.

use super::constants::{DISAGREEING_FIELDS, HIGH_TIER, LIST_SEPARATOR, MAIN_TIER};
use crate::Limit;
use crate::codecs::{CodecFinding, Declared, DeclaredField, VideoHeader};
use crate::input::Budget;
use crate::model::{ChromaFormat, Level, Profile, Tier};

/// A profile or a level: its coded value and the name that the specification gives it.
pub(crate) type Named = (u8, Option<&'static str>);

/// `code`, that of a profile or a level, with `name`; or none, which `warn` is told, where the specification reserves
/// it and so names nothing by it.
pub(crate) fn named(code: u8, name: Option<&'static str>, warn: impl FnOnce()) -> Option<Named> {
  if name.is_none() {
    warn();
  }
  name.map(|name| (code, Some(name)))
}

/// A normalized field that the candidates can disagree on, in the order of the finding's names, `DISAGREEING_FIELDS`.
#[derive(Clone, Copy)]
enum Field {
  /// The profile.
  Profile,
  /// The level.
  Level,
  /// The coded size.
  CodedSize,
  /// The visible size.
  VisibleSize,
  /// The pixel aspect ratio.
  PixelAspectRatio,
  /// The common bit depth.
  BitDepth,
  /// The chroma format.
  ChromaFormat,
  /// The color.
  Color,
  /// The frame rate.
  FrameRate,
  /// The tier.
  Tier,
  /// Whether the pictures are progressive or interlaced.
  ScanType,
}

impl Field {
  /// The bit of the field in the set of the fields that the candidates disagree on.
  fn bit(self) -> u16 {
    1_u16.wrapping_shl(self as u32)
  }
}

/// The normalized fields that one sequence parameter set gives, each that a forbidden value would give withheld.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct SetFields {
  /// `profile_idc` with the name of the profile that it and the constraint set flags indicate, as the normalized
  /// profile gives them, so that sets whose flags differ and indicate the same profile agree on it (the review of
  /// revision 223 of plan Phase 4, task 8).
  pub(crate) profile: Option<Named>,
  /// `level_idc` with the level that it names, absent where it names none of a known profile's levels.
  pub(crate) level: Option<Named>,
  /// Whether the set states the High tier, where its codec has tiers.
  pub(crate) high_tier: Option<bool>,
  /// Whether the set states two bit depths that differ, so that the stream has no common bit depth.
  pub(crate) separate_depths: bool,
  /// The other fields: those that `agreed` compares, and no more, since a set that disagrees on another would give it
  /// unseen (the review of revision 247 of plan Phase 4, task 9).
  pub(crate) video: VideoHeader,
}

/// The fields on which every set of `sets` agrees, beside the bits of those that they disagree on, which the sets give
/// none of; none without a set.
fn agreed(mut sets: impl Iterator<Item = SetFields>) -> Option<(SetFields, u16)> {
  let mut agreed = sets.next()?;
  let mut disagreeing = 0_u16;
  for set in sets {
    disagreeing |= settle(&mut agreed.profile, set.profile.as_ref(), Field::Profile);
    disagreeing |= settle(&mut agreed.level, set.level.as_ref(), Field::Level);
    disagreeing |= settle(&mut agreed.high_tier, set.high_tier.as_ref(), Field::Tier);
    let (own, other) = (&mut agreed.video, &set.video);
    disagreeing |= settle(&mut own.coded_size, other.coded_size.as_ref(), Field::CodedSize);
    disagreeing |= settle(&mut own.visible_size, other.visible_size.as_ref(), Field::VisibleSize);
    disagreeing |= settle(
      &mut own.pixel_aspect_ratio,
      other.pixel_aspect_ratio.as_ref(),
      Field::PixelAspectRatio,
    );
    disagreeing |= settle(
      &mut own.chroma_format,
      other.chroma_format.as_ref(),
      Field::ChromaFormat,
    );
    disagreeing |= settle(&mut own.scan_type, other.scan_type.as_ref(), Field::ScanType);
    disagreeing |= settle(&mut own.color, other.color.as_ref(), Field::Color);
    disagreeing |= settle(&mut own.frame_rate, other.frame_rate.as_ref(), Field::FrameRate);
    if (own.bit_depth, agreed.separate_depths) != (other.bit_depth, set.separate_depths) {
      (own.bit_depth, agreed.separate_depths) = (None, false);
      disagreeing |= Field::BitDepth.bit();
    }
  }
  Some((agreed, disagreeing))
}

/// The fields on which every set of `sets` agrees, with the finding that `disagreement` makes of those that they
/// disagree on given once.
pub(crate) fn agreed_fields(
  sets: impl Iterator<Item = SetFields>,
  findings: &mut Vec<CodecFinding>,
  disagreement: fn(u16) -> CodecFinding,
) -> Option<SetFields> {
  let (fields, disagreeing) = agreed(sets)?;
  if disagreeing != 0 {
    findings.push(disagreement(disagreeing));
  }
  Some(fields)
}

/// The bit of `field` where `value` differs from `agreed`, which then holds none; none otherwise.
fn settle<Value: PartialEq>(agreed: &mut Option<Value>, value: Option<&Value>, field: Field) -> u16 {
  if agreed.as_ref() == value {
    0
  } else {
    *agreed = None;
    field.bit()
  }
}

/// The names of the fields of `disagreeing`, one bit for each, separated by commas.
pub(crate) fn disagreeing_fields(disagreeing: u16) -> String {
  let names: Vec<&str> = DISAGREEING_FIELDS
    .iter()
    .enumerate()
    .filter(|&(index, _)| u32::try_from(index).is_ok_and(|bit| disagreeing & 1_u16.wrapping_shl(bit) != 0))
    .map(|(_, name)| *name)
    .collect();
  names.join(LIST_SEPARATOR)
}

/// The values that a configuration record declares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeclaredValues {
  /// The profile, by its coded value and its name.
  pub(crate) profile: Option<Named>,
  /// The level, by its coded value and its name.
  pub(crate) level: Option<Named>,
  /// Whether the record states the High tier, where its codec has tiers.
  pub(crate) high_tier: Option<bool>,
  /// The common bit depth.
  pub(crate) bit_depth: Option<u64>,
  /// The chroma format.
  pub(crate) chroma_format: Option<ChromaFormat>,
}

/// The header of the fields that the sets give, `sets`, each that a record declares taken from `declared` where the
/// sets establish none, and marked so; the profile, the level and the tier retained.
pub(crate) fn joined(sets: SetFields, declared: DeclaredValues, budget: &mut Budget) -> Result<VideoHeader, Limit> {
  let mut marks = Declared::default();
  let profile = or_declared(sets.profile, declared.profile, DeclaredField::Profile, &mut marks);
  let level = or_declared(sets.level, declared.level, DeclaredField::Level, &mut marks);
  let tier = or_declared(sets.high_tier, declared.high_tier, DeclaredField::Tier, &mut marks);
  let mut video = sets.video;
  if !sets.separate_depths {
    video.bit_depth = or_declared(video.bit_depth, declared.bit_depth, DeclaredField::BitDepth, &mut marks);
  }
  video.chroma_format = or_declared(
    video.chroma_format,
    declared.chroma_format,
    DeclaredField::ChromaFormat,
    &mut marks,
  );
  video.profile = profile
    .map(|(code, name)| Profile::retained(name, Some(u64::from(code)), budget))
    .transpose()?;
  video.level = level
    .map(|(code, name)| Level::retained(name, Some(u64::from(code)), budget))
    .transpose()?;
  video.tier = tier
    .map(|high| {
      let name = if high { HIGH_TIER } else { MAIN_TIER };
      Tier::retained(Some(name), Some(u64::from(high)), budget)
    })
    .transpose()?;
  video.declared = marks;
  Ok(video)
}

/// Adds `finding` once.
pub(crate) fn add(findings: &mut Vec<CodecFinding>, finding: CodecFinding) {
  if !findings.contains(&finding) {
    findings.push(finding);
  }
}

/// `own`, the value that the sets give, or else `record`'s declared value, which `marks` then marks as `field`.
fn or_declared<Value>(
  own: Option<Value>,
  record: Option<Value>,
  field: DeclaredField,
  marks: &mut Declared,
) -> Option<Value> {
  own.or_else(|| record.inspect(|_| marks.insert(field)))
}
