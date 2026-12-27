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

//! The parameter sets that the walk of an H.265 stream's own data keeps, the first 16 video, 16 sequence and 64 picture
//! parameter sets, as many as the details list, the others counted (`parameter_sets::kept`); and the reading of a set by
//! its kind, once
//! for the configuration record, for the details that read the record again and for the walk (R36).

use super::constants::WALK_FINDINGS;
use super::normalized::{picture_findings, set_fields, video_findings};
use super::picture::{Picture, picture};
use super::sequence::{Sequence, sequence};
use super::unit::{Kind, UnitHeader};
use super::video::{Video, video};
use crate::codecs::CodecFinding;
use crate::codecs::video::parameter_sets::kept::{self, KeptSet, SetKinds};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp};
use crate::codecs::video::parameter_sets::reading::read_fields;
use crate::details::h265::constants::{MOST_PICTURE_SETS, MOST_SEQUENCE_SETS, MOST_VIDEO_SETS};

impl KeptSet for Video {
  fn identifier(&self) -> Option<u32> {
    self.video_parameter_set_identifier.map(|identifier| identifier.0)
  }

  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    video_findings(self, warn);
  }
}

impl KeptSet for Sequence {
  fn identifier(&self) -> Option<u32> {
    self.sequence_parameter_set_identifier.map(|identifier| identifier.0)
  }

  /// The findings alone of the set's normalized fields: the mapping derives them again, one set at a time, so that no
  /// list of them takes memory that the budget does not see (the review of revision 247 of plan Phase 4, task 9).
  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    set_fields(self, warn);
  }
}

impl KeptSet for Picture {
  fn identifier(&self) -> Option<u32> {
    self.picture_parameter_set_identifier.map(|identifier| identifier.0)
  }

  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    picture_findings(self, warn);
  }
}

impl KeptSet for KeptPicture {
  fn identifier(&self) -> Option<u32> {
    self.set.identifier()
  }

  fn findings(&self, warn: &mut dyn FnMut(CodecFinding)) {
    self.set.findings(warn);
  }
}

/// What takes a parameter set as its reading gave it, whole or as far as its bytes or its fault let it.
pub(super) trait TakeSets {
  /// Takes a video parameter set.
  fn video(&mut self, set: &Video);
  /// Takes a sequence parameter set.
  fn sequence(&mut self, set: &Sequence);
  /// Takes a picture parameter set of a unit of `TemporalId` `temporal`.
  fn picture(&mut self, set: &Picture, temporal: u8);
}

/// Reads the unit of `header` whose payload is `payload`, whose bytes end as `ending` says, and gives the set that it
/// holds to `taker`; nothing where it holds none.
pub(super) fn read_set(
  header: UnitHeader,
  payload: &[u8],
  ending: Ending,
  taker: &mut impl TakeSets,
) -> Result<(), Halt> {
  let rbsp = Rbsp::new(payload, ending);
  match header.kind() {
    Kind::Video => read_fields(rbsp, video, |set| taker.video(&set)),
    Kind::Sequence => read_fields(rbsp, sequence, |set| taker.sequence(&set)),
    Kind::Picture => read_fields(rbsp, picture, |set| taker.picture(&set, header.temporal)),
    Kind::Slice | Kind::Supplemental | Kind::Other => Ok(()),
  }
}

/// A picture parameter set as the walk keeps it, with the `TemporalId` of its unit, which the first picture's must not
/// lie below (section 7.4.7.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KeptPicture {
  pub(super) set: Picture,
  pub(super) temporal: u8,
}

/// The kinds of H.265's parameter sets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kinds;

impl SetKinds for Kinds {
  type Video = Video;
  type Sequence = Sequence;
  type Picture = KeptPicture;
  const MOST_VIDEO: usize = MOST_VIDEO_SETS;
  const MOST_SEQUENCE: usize = MOST_SEQUENCE_SETS;
  const MOST_PICTURE: usize = MOST_PICTURE_SETS;
  const FINDINGS: &'static [CodecFinding] = &WALK_FINDINGS;
}

/// The parameter sets that the walk keeps and counts.
pub(crate) type Sets = kept::Sets<Kinds>;

/// The walk keeps each set while its kind's room has a place, whose findings the mapping gives, and counts it with its
/// findings otherwise.
impl TakeSets for Sets {
  fn video(&mut self, set: &Video) {
    self.keep_video(*set);
  }

  fn sequence(&mut self, set: &Sequence) {
    self.keep_sequence(*set);
  }

  fn picture(&mut self, set: &Picture, temporal: u8) {
    self.keep_picture(KeptPicture { set: *set, temporal });
  }
}

/// The record's walk reads each set for its syntax alone, since the details read it again.
impl TakeSets for () {
  fn video(&mut self, _set: &Video) {}
  fn sequence(&mut self, _set: &Sequence) {}
  fn picture(&mut self, _set: &Picture, _temporal: u8) {}
}
