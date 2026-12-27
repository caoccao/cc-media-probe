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

//! ITU-T H.265, sections 7.4.2.2 and 7.4.2.4.4: where the walk of a stream's own data is within an access unit, for the
//! two rules that hold among the units of one, each picture that the walk passes over with those around it. The first
//! is their order: an access unit delimiter is the first unit, the ends of a sequence and of the bitstream are the
//! last, and those and the other units that follow a picture do not precede it. A unit out of its order warns and
//! leaves the header as it is, since the sets and the slice that the walk reads are the same whatever the order (the
//! maintainer's choice at plan Phase 4, task 9, part 9b, over a malformed stream, as H.264's is, whose first SEI NAL
//! unit activates a set). The second is their `TemporalId`: a picture, a delimiter and filler data have that of the
//! access unit, a video or sequence parameter set stands in one of 0 alone, and any other unit has one that is no less,
//! while the ends state 0 by their type alone. So each unit bounds that of its access unit, and one whose bound leaves
//! none beside those before it warns, whether the picture came before it, is to come, or never comes, as where the
//! walk's bytes end or the walk began after it (the reviews of revisions 260 and 261). A unit out of its order is of
//! its access unit all the same: one that may only follow a picture starts none, so that it is of the one that a unit
//! before it started. The end of the bitstream alone ends it wherever it lies, and the unit after it is the first of
//! another (section 7.4.3.7; the review of revision 262).
//!
//! Both rules hold for the units of every layer (section F.7.4.2.2 takes section 7.4.2.2 over, and section F.7.4.2.4.4
//! repeats the order), though decoders remove those of the others (the reviews of revisions 261 and 262), but for what
//! section 7.4.2.4.4 states of `nuh_layer_id` 0 alone: units of that layer alone start an access unit, a delimiter of
//! it is the first unit, and the end of a sequence of it the last but one. So a VCL NAL unit of any layer ends what
//! comes ahead of a picture (NOTE 3 there), and one of another layer has the `TemporalId` of the base layer's picture
//! before it, of whose access unit it is. Two such units are not held to one another where no picture of the base layer
//! came before them: a stream whose base layer lies outside it holds those of one access unit after those of another
//! with nothing between them (section F.7.4.2.4.4). Nor is a unit of another layer that may come ahead of a picture
//! held to the picture before it, since it may start the next access unit there.

use super::constants::{ACCESS_UNIT_DELIMITER, END_OF_BITSTREAM, END_OF_SEQUENCE, FILLER_DATA};
use super::unit::UnitHeader;
use crate::details::h265::constants::{SEQUENCE_PARAMETER_SET, VIDEO_PARAMETER_SET};

/// Where the walk is within its access unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Place {
  /// Not known: the walk may have begun within an access unit, as in a byte stream before its first unit.
  #[default]
  Unknown,
  /// Before the first unit of an access unit, as at a sample's start and after the end of the bitstream.
  Start,
  /// After units of an access unit whose picture has not come.
  Ahead,
  /// After a VCL NAL unit of another layer, where no picture of the base layer came before it.
  Above,
  /// After a VCL NAL unit of the base layer.
  Picture,
  /// After the end of a sequence, which of the base layer's units only the end of the bitstream follows in its access
  /// unit.
  SequenceEnd,
  /// After the end of the bitstream, the last unit of its access unit.
  BitstreamEnd,
}

/// What a unit breaks of the rules of its access unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Breach {
  /// Whether the unit lies out of its order.
  pub(super) order: bool,
  /// Whether no `TemporalId` of the access unit fits both the unit and those before it.
  pub(super) temporal: bool,
}

/// What the walk read of its access unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct AccessUnit {
  place: Place,
  /// The least `TemporalId` that the units read allow the access unit.
  least: u8,
  /// The most `TemporalId` that they allow it, where one bounds it.
  most: Option<u8>,
}

impl AccessUnit {
  /// An access unit at `place`, whose units read bound nothing.
  fn at(place: Place) -> Self {
    let unbound = Self::default();
    Self { place, ..unbound }
  }

  /// The access unit that a sample starts.
  pub(super) fn started() -> Self {
    Self::at(Place::Start)
  }

  /// Whether the walk is before the picture of an access unit whose units it read from the first.
  fn before_picture(self) -> bool {
    matches!(self.place, Place::Start | Place::Ahead)
  }

  /// Notes the unit of `header`, and says what it breaks. The unit after the end of the bitstream is the first of the
  /// first access unit of another, whatever it is, so that one that may only follow a picture is of the access unit of
  /// the units after it (the review of revision 263).
  pub(super) fn pass(&mut self, header: UnitHeader) -> Breach {
    let ended = self.place == Place::BitstreamEnd;
    if ended {
      *self = Self::started();
    }
    if header.coded() {
      self.coded(header, ended)
    } else if header.follows_picture() {
      self.follower(header)
    } else {
      self.leader(header)
    }
  }

  /// Notes a VCL NAL unit: of the access unit whose units ahead of a picture came before it, or, one of another layer,
  /// of that of the base layer's picture before it. Any other may start an access unit of its own, so that nothing
  /// before it bounds it. One of another layer right after the end of the bitstream, which `ended` tells, lies out of
  /// its order, since the first picture of a bitstream is of its base layer or comes after units ahead of it.
  fn coded(&mut self, header: UnitHeader, ended: bool) -> Breach {
    let above = !header.base();
    let beside = above && matches!(self.place, Place::Picture | Place::SequenceEnd);
    let temporal = (beside || self.before_picture()) && !self.allows(header);
    if !beside {
      *self = Self::at(if above { Place::Above } else { Place::Picture });
      self.allows(header);
    }
    Breach {
      order: above && ended,
      temporal,
    }
  }

  /// Notes a unit that may only follow a picture: of the picture before it, or, ahead of one, of that to come. The end
  /// of a sequence of another layer precedes no picture either: a picture of its layer lies in its access unit
  /// (section F.7.4.2.2), whose last unit of that layer it is (section F.7.4.2.4.4; the review of revision 264).
  fn follower(&mut self, header: UnitHeader) -> Breach {
    let early = self.before_picture();
    let order = match self.place {
      Place::SequenceEnd => header.base() && header.unit_type != END_OF_BITSTREAM,
      _ => early,
    };
    let temporal = !self.allows(header);
    match header.unit_type {
      _ if header.ends_bitstream() => *self = Self::at(Place::BitstreamEnd),
      END_OF_SEQUENCE if header.base() && !early => self.place = Place::SequenceEnd,
      _ if early => self.place = Place::Ahead,
      _ => {}
    }
    Breach { order, temporal }
  }

  /// Notes a unit that comes ahead of a picture, the first of which starts the access unit where it is of the base
  /// layer.
  fn leader(&mut self, header: UnitHeader) -> Breach {
    if !self.before_picture() {
      if !header.base() {
        return Breach::default();
      }
      *self = Self::default();
    }
    let delimiter = header.base() && header.unit_type == ACCESS_UNIT_DELIMITER;
    let order = delimiter && self.place == Place::Ahead;
    self.place = Place::Ahead;
    let temporal = !self.allows(header);
    Breach { order, temporal }
  }

  /// Notes what the unit of `header` allows the `TemporalId` of its access unit, by its own and its type, and says
  /// whether that leaves one beside the units before it.
  fn allows(&mut self, header: UnitHeader) -> bool {
    match header.unit_type {
      END_OF_SEQUENCE | END_OF_BITSTREAM => true,
      _ if !header.identified() => true,
      VIDEO_PARAMETER_SET | SEQUENCE_PARAMETER_SET => self.bound(0, true),
      unit_type => {
        let equal = header.coded() || matches!(unit_type, ACCESS_UNIT_DELIMITER | FILLER_DATA);
        self.bound(header.temporal, equal)
      }
    }
  }

  /// Notes that a unit allows its access unit a `TemporalId` of `temporal` alone, where `equal` says so, or at most
  /// that, and says whether that leaves one beside the units before it; where it leaves none, theirs stand.
  fn bound(&mut self, temporal: u8, equal: bool) -> bool {
    let least = if equal { self.least.max(temporal) } else { self.least };
    let most = self.most.map_or(temporal, |most| most.min(temporal));
    let allowed = least <= most;
    if allowed {
      (self.least, self.most) = (least, Some(most));
    }
    allowed
  }
}
