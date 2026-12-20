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

//! ITU-T H.264, section 7.4.1.2.1: the normalized fields that one sequence parameter set gives, and those on which the
//! sets that the first picture could activate agree while no observed activation names the primary set (`api.md`
//! section 11.5). A field comes from the sets only where every candidate gives the same value, so that copies with the
//! same content agree; candidates that disagree on a field rule the sets out as its evidence, and the finding names it.

use super::constants::{LARGEST_DEPTH_MINUS_EIGHT, MONOCHROME};
use super::names::profile_name;
use super::normalized::sequence_fields;
use super::warnings::Warnings;
use crate::codecs::VideoHeader;
use crate::details::h264::H264SequenceParameterSetFields;
use crate::details::h264::constants::CHROMA_PROFILES;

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
}

impl Field {
  /// The bit of the field in the set of the fields that the candidates disagree on.
  fn bit(self) -> u16 {
    1_u16.wrapping_shl(self as u32)
  }
}

/// The normalized fields that one sequence parameter set gives, each that a forbidden value would give withheld.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SetFields {
  /// `profile_idc` with the name of the profile that it and the constraint set flags indicate, as the normalized
  /// profile gives them, so that sets whose flags differ and indicate the same profile agree on it (the review of
  /// revision 223 of plan Phase 4, task 8).
  pub(super) profile: Option<(u8, Option<&'static str>)>,
  /// `level_idc` with the level that it names, absent where it names none of a known profile's levels.
  pub(super) level: Option<(u8, Option<&'static str>)>,
  /// Whether the set states two bit depths that differ, so that the stream has no common bit depth.
  pub(super) separate_depths: bool,
  /// The other fields.
  pub(super) video: VideoHeader,
}

impl SetFields {
  /// The fields that `set` gives.
  pub(super) fn of<Origin>(set: &H264SequenceParameterSetFields<Origin>) -> Self {
    let (video, level) = sequence_fields(set, &mut Warnings::default());
    let profile = set.profile_indication.map(|profile| {
      (
        profile,
        profile_name(profile, set.constraint_set_flags.unwrap_or_default()),
      )
    });
    let reads_depths = set
      .profile_indication
      .is_some_and(|profile| CHROMA_PROFILES.contains(&profile));
    let depths = [set.bit_depth_luma_minus_eight, set.bit_depth_chroma_minus_eight];
    let separate_depths = reads_depths
      && video.bit_depth.is_none()
      && set.chroma_format_indication != Some(MONOCHROME)
      && matches!(depths, [Some(luma), Some(chroma)] if luma != chroma);
    Self {
      profile,
      level,
      separate_depths: separate_depths && depths.iter().flatten().all(|depth| sequence_depth(*depth)),
      video,
    }
  }
}

/// Whether `depth`, a `bit_depth_luma_minus8` or `bit_depth_chroma_minus8`, gives a bit depth (section 7.4.2.1.1).
fn sequence_depth(depth: u32) -> bool {
  depth <= LARGEST_DEPTH_MINUS_EIGHT
}

/// The fields on which every set of `sets` agrees, beside the bits of those that they disagree on, which the sets give
/// none of; none without a set.
pub(super) fn agreed(mut sets: impl Iterator<Item = SetFields>) -> Option<(SetFields, u16)> {
  let mut agreed = sets.next()?;
  let mut disagreeing = 0_u16;
  for set in sets {
    disagreeing |= settle(&mut agreed.profile, set.profile.as_ref(), Field::Profile);
    disagreeing |= settle(&mut agreed.level, set.level.as_ref(), Field::Level);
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
    disagreeing |= settle(&mut own.color, other.color.as_ref(), Field::Color);
    disagreeing |= settle(&mut own.frame_rate, other.frame_rate.as_ref(), Field::FrameRate);
    if (own.bit_depth, agreed.separate_depths) != (other.bit_depth, set.separate_depths) {
      (own.bit_depth, agreed.separate_depths) = (None, false);
      disagreeing |= Field::BitDepth.bit();
    }
  }
  Some((agreed, disagreeing))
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
