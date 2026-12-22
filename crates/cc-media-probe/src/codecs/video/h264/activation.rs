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

//! ITU-T H.264, sections 7.4.1.2.1 to 7.4.1.2.3 and D.2.2: what the walk of a stream's own data read of the first
//! picture's activation, in its access unit: the buffering-period message that the first SEI NAL unit starts with,
//! where the sets that the walk read before it stand, or the recovery-point message that it starts with instead, the
//! first slice header's `pic_parameter_set_id`, and whether the picture is an IDR picture, whose access unit alone lets
//! the message activate a set (`api.md` section 11.5; the reviews of revisions 224 and 227 of plan Phase 4, task 8). An
//! access unit delimiter, and in a byte stream a coded slice passed over, starts another access unit, whose message is
//! that of the first picture only where no other unit of either kind comes before its slice. A byte stream whose first
//! start code follows other bytes than zero bytes began within a unit, and its first access unit may lack its first
//! units, so that the rules of the message's presence are not judged there (section D.2.2; the review of revision 226),
//! nor where its first unit is one that section 7.4.1.2.3 places after another of its access unit, until, after the
//! first VCL NAL unit of the primary coded picture, the first unit that starts an access unit after a primary coded
//! picture (the reviews of revisions 231 and 232). A buffering-period message counts once its identifier is read, cut
//! until its payload is read whole, another message once its `payloadSize` is, and each of the slice header's fields
//! once a bit of 1 follows it, whatever bytes come after them, the byte that completes them among them (the reviews of
//! revisions 231 to 233). An access unit holds exactly one primary coded picture, after its SEI NAL units, an access
//! unit delimiter is the first unit of its access unit, and the end of a sequence or of the stream follows its primary
//! coded picture (definition 3.1; sections 7.4.1.2.2 and 7.4.1.2.3), so that a delimiter or such an end after the
//! access unit's first SEI NAL unit, with no unit that Table 7-1 classes VCL in some annex since that SEI NAL unit,
//! ends an access unit without a picture and is malformed, the message read standing beside it, while before that SEI
//! NAL unit the activation starts again after it (the maintainer's choices at the reviews of revisions 234 and 238; the
//! reviews of revisions 235 and 236). Where such a unit came since the access unit began, whether or not an SEI NAL
//! unit came before it, the first delimiter, parameter set, SEI NAL unit or unit of types 14 to 18 after it, the end of
//! a sequence or of the stream, and after a unit of types 20 to 23, or after a slice of an auxiliary coded picture that
//! follows such a unit, a coded slice, end the access unit, whose picture is one of those units, and the walk with it,
//! any message read standing, judged as the message of a walk that read no slice, so that no slice of another access
//! unit is judged beside it; a byte stream's walk before its first sequence parameter set, whose header starts after
//! that set, starts the activation again there instead (the maintainer's choices at the reviews of revisions 235, 237
//! and 238). A slice data partition B or C after that SEI NAL unit is malformed at its header, since the partition A of
//! its slice precedes it within its access unit, and the walk reads the first partition A as the first slice (sections
//! 7.4.1.2.5 and 7.4.2.9.2), while before it such a partition counts as a unit that may hold the picture, and each
//! sequence parameter set of the message's identifier read after it is compared with the activated set once, as the
//! walk reads it, so that the storage's bounds hide no damage that its bytes show, the RBSP of the first that the walk
//! does not keep standing for it beside a configuration record's activated set, which the walk never holds, and that of
//! the first read after it beside an activated set that the walk read and did not keep, kept in storage of its own
//! (section 7.4.1.2.1; the maintainer's choices at the reviews of revisions 236, 237 and 239; the review of revision
//! 238). After the access unit's first SEI NAL unit, with no unit that may hold the picture since, a unit that follows
//! the primary coded picture and holds none of it is malformed, as an end there is, while before it such a unit is
//! passed over (the review of revision 239; the maintainer's choice there), and a sample's walk judges where a unit
//! lies from its header alone, before its body (the review of revision 240).

use super::contents::StandIn;
use super::identifiers::Identifiers;
use super::message::{BufferingPeriod, Message};
use super::storage::Sets;
use super::unit::{Kind, UnitHeader};
use crate::codecs::reading::Stop;

/// What the sequence parameter sets of the buffering-period message's identifier that the walk read after the message
/// showed, each compared with the activated set as the walk read it (`Activation::compare`), the later variants
/// outweighing the earlier.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Comparison {
  /// None was compared, or each has the activated set's RBSP.
  #[default]
  Agreed,
  /// One could not be compared, since the walk did not keep the activated set, which hides whether it differs, unless
  /// the set that stands for it shows it beside a configuration record's set (`Sets::stand_in`).
  Hidden,
  /// One has another RBSP than the activated set, or than another not kept.
  Differed,
}

/// What the walk passed over since its access unit began that may hold the access unit's primary coded picture: the
/// units other than a first slice that Table 7-1 classes VCL in some annex, whether or not an SEI NAL unit came before
/// them, the later variants outweighing the earlier (the review of revision 238 of plan Phase 4, task 8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Holder {
  /// No such unit.
  #[default]
  None,
  /// A slice data partition B or C, the walk's first slice its partition A.
  Partition,
  /// A unit of types 20 to 23, or a slice of an auxiliary coded picture after a unit that may hold the picture, which
  /// follows the primary coded picture and its redundant pictures, after which a coded slice begins another access
  /// unit's picture (section 7.4.1.2.3; the maintainer's choice at the review of revision 238; the review of revision
  /// 240).
  Completed,
}

/// What the walk read of the first picture's activation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Activation {
  /// The first message of the access unit's first SEI NAL unit, as far as the walk read it, after which it reads no
  /// other unit: a buffering-period message once its `seq_parameter_set_id` is read, with the bits of its payload after
  /// it, which hold its delay fields (section D.1.2), or a recovery-point message, whose access unit calls for a
  /// buffering-period message beside HRD parameters (section D.2.2).
  pub(super) message: Option<Message>,
  /// The sequence parameter sets kept before the message, which the message's link resolves among.
  pub(crate) sequences_before: u8,
  /// The identifiers of the sequence parameter sets read before the message and not kept.
  pub(crate) omitted_before: Identifiers,
  /// The first slice header's `pic_parameter_set_id`, once read: the walk read the first picture's activation.
  pub(crate) picture: Option<u32>,
  /// Whether the first picture is an IDR picture, so that its access unit's buffering-period message activates the set
  /// that it names: a message of another access unit refers to the set already active (section 7.4.1.2.1, NOTE 3).
  pub(crate) refresh: bool,
  /// The first slice header's `slice_type`, which holds once the identifier does.
  pub(crate) slice_type: Option<u32>,
  /// The first slice header's `first_mb_in_slice`, which holds once the identifier does.
  pub(crate) first_macroblock: Option<u32>,
  /// Whether the walk may have begun within the access unit, after its first units: a byte stream whose first start
  /// code follows other bytes than zero bytes, or whose first unit is one that section 7.4.1.2.3 places after another
  /// of its access unit, until an access unit delimiter or a coded slice passed over starts another access unit, or,
  /// after the first VCL NAL unit of the primary coded picture, a parameter set, an SEI NAL unit or a unit of types 14
  /// to 18 does.
  pub(crate) partial: bool,
  /// Whether the walk's first units are those that section 7.4.1.2.3 places after the first VCL NAL unit of the
  /// primary coded picture of the access unit that the walk began within, after which the first unit that starts an
  /// access unit after a primary coded picture starts another (the reviews of revisions 231 and 232 of plan Phase 4,
  /// task 8).
  pub(super) past_picture: bool,
  /// What the walk passed over since its access unit began that may hold its primary coded picture.
  pub(super) holder: Holder,
  /// What the sequence parameter sets of the message's identifier read after it showed, compared with the activated
  /// set where the walk kept it, and with the set that stands for it otherwise (`Sets::stand_in`), once each, as the
  /// walk read them (the review of revision 237 of plan Phase 4, task 8).
  pub(super) after: Comparison,
}

impl Activation {
  /// Notes `message`, the first message of the access unit's first SEI NAL unit, read whole, or as far as the bytes
  /// read hold it, which a later note of more of it replaces: a buffering-period message, after the sets of `sets`
  /// read before it, or a recovery-point message.
  pub(super) fn note(&mut self, message: Message, sets: &Sets) {
    self.message = Some(message);
    if let Message::BufferingPeriod(_) = message {
      self.sequences_before = sets.sequence_count;
      self.omitted_before = sets.omitted_sequence_identifiers;
    }
  }

  /// Whether the walk read the first message of the access unit's first SEI NAL unit, after which it reads no other
  /// unit.
  pub(super) fn supplemental_read(&self) -> bool {
    self.message.is_some()
  }

  /// The buffering-period message that the first SEI NAL unit starts with, where it does.
  pub(super) fn buffering_period(&self) -> Option<BufferingPeriod> {
    match self.message {
      Some(Message::BufferingPeriod(period)) => Some(period),
      _ => None,
    }
  }

  /// Notes the unit of `unit_header`, whose header the walk read and which it reads or passes over, and says whether it
  /// ends the walk's access unit, which ends the walk there (`ended_by`). An access unit delimiter, which starts
  /// another access unit, or a unit that follows its access unit's primary coded picture and holds none of it, the end
  /// of a sequence or of the stream, filler data, a slice of an auxiliary coded picture or a unit of type 0 or 24 to
  /// 31, after the access unit's first SEI NAL unit is malformed where no unit that Table 7-1 classes VCL in some annex
  /// came since that unit, as the access unit then holds no primary coded picture before it, this activation standing
  /// (the review of revision 239 of plan Phase 4, task 8); before that SEI NAL unit, where none came, a delimiter or
  /// an end starts the access unit again, and the others are passed over, as the walk judges where a picture lies in
  /// the message's access unit alone (the maintainer's choice at the review of revision 239). Where such a unit came,
  /// whether or not an SEI NAL unit came before it, it may hold the access unit's picture, which the walk does not
  /// read, and counts (definition 3.1; sections 7.4.1.2.2 and 7.4.1.2.3; the maintainer's choices at the reviews of
  /// revisions 234, 235, 237 and 238). A slice data partition B or C after that SEI NAL unit is malformed: the walk
  /// reads the first partition A after it as the first slice, so that none came before the partition, which its
  /// partition A precedes (sections 7.4.1.2.5 and 7.4.2.9.2; the maintainer's choice at the review of revision 236);
  /// before that SEI NAL unit it counts (the maintainer's choice at the review of revision 238). A slice of an
  /// auxiliary coded picture after a unit that may hold the picture shows that picture ended, so that a coded slice
  /// after it begins another access unit's picture, as after a unit of types 20 to 23 (section 7.4.1.2.3; the review of
  /// revision 240).
  pub(super) fn pass(&mut self, unit_header: UnitHeader) -> Result<bool, Stop> {
    self.judge(unit_header)?;
    let bounding = unit_header.kind == Kind::Delimiter || unit_header.ending();
    match unit_header.kind {
      _ if self.ended_by(unit_header) => Ok(true),
      _ if bounding => {
        *self = Self::default();
        Ok(false)
      }
      Kind::FirstSlice => Ok(false),
      _ => {
        let holder = match unit_header {
          _ if unit_header.extension() => Holder::Completed,
          _ if unit_header.coded() => Holder::Partition,
          _ if unit_header.auxiliary() && self.holder > Holder::None => Holder::Completed,
          _ => Holder::None,
        };
        self.holder = self.holder.max(holder);
        Ok(false)
      }
    }
  }

  /// Judges where the unit of `unit_header` lies, as `pass` does before it notes the unit, from its header alone, so
  /// that a sample's walk refuses a unit misplaced so before its body, whose length the header storage or a limit may
  /// not hold (plan section 7.4, "Malformed"; the review of revision 240 of plan Phase 4, task 8).
  pub(super) fn judge(&self, unit_header: UnitHeader) -> Result<(), Stop> {
    let read = self.supplemental_read();
    let pictureless = read && self.holder == Holder::None;
    let misplaced = match unit_header.kind {
      Kind::Delimiter => pictureless,
      _ => (pictureless && unit_header.after_picture()) || (read && unit_header.later_partition()),
    };
    if misplaced { Err(Stop::Malformed) } else { Ok(()) }
  }

  /// Whether the unit of `unit_header` ends the walk's access unit, once the walk passed over a unit that Table 7-1
  /// classes VCL in some annex since that access unit began, which may hold its picture, whether or not an SEI NAL unit
  /// came before it: the first access unit delimiter, parameter set, SEI NAL unit or unit of types 14 to 18 after such
  /// a unit starts another access unit, and the end of a sequence or of the stream ends this one (sections 7.4.1.2.2
  /// and 7.4.1.2.3), and so does a coded slice after a unit of types 20 to 23, or after a slice of an auxiliary coded
  /// picture, which no unit of the primary coded picture follows, so that the walk, which reads no picture of the
  /// first, ends there, as at a delimiter, any message standing, judged as the message of a walk that read no slice,
  /// rather than beside a slice of another access unit, whose sets may differ (the maintainer's choices at the reviews
  /// of revisions 237 and 238 of plan Phase 4, task 8; the review of revision 240).
  pub(super) fn ended_by(&self, unit_header: UnitHeader) -> bool {
    match unit_header.kind {
      Kind::FirstSlice => self.holder == Holder::Completed,
      _ => self.holder > Holder::None && (unit_header.starts_access_unit() || unit_header.ending()),
    }
  }

  /// Notes a sequence parameter set read after the buffering-period message, of `identifier` where the walk read it,
  /// kept among `sets` where `kept` says so, whose RBSP `content` holds all of it, or its start alone where the flag
  /// beside it says so: one of the message's identifier, or of one not read, is compared with the activated set once,
  /// as the walk reads it, where the walk kept that set among `sets`, so that no later judgment compares it again and
  /// the storage's bounds, the 32 sets or the pool of `contents`, hide no damage that its bytes show (section
  /// 7.4.1.2.1; the maintainer's choice at the review of revision 236 of plan Phase 4, task 8; the review of revision
  /// 237). Where the walk kept no set of that identifier before the message, the activated set is a configuration
  /// record's, which the step of `combine` compares a set kept with, and the first set not kept, which `sets` keeps as
  /// the set that stands for it (`StandIn`), which a later one not kept with another RBSP shows changed (the
  /// maintainer's choice at the review of revision 237). Where the walk read the activated set and did not keep it,
  /// whose link the walk does not follow then, the first set read after the message stands for it, kept or not, and a
  /// later one with another RBSP shows that one of the two changed it (the review of revision 238), a later one cut
  /// among them, whose bytes held show it as far as the stand-in's do (the maintainer's choice at the review of
  /// revision 239).
  pub(super) fn compare(
    &mut self,
    identifier: Option<u32>,
    kept: bool,
    content: (impl Iterator<Item = u8>, bool),
    sets: &mut Sets,
  ) {
    let Some(period) = self.buffering_period() else {
      return;
    };
    if identifier.is_some_and(|identifier| identifier != period.identifier) {
      return;
    }
    let omitted = self.omitted_before.contains(period.identifier);
    let activated = identifier.and_then(|identifier| sets.activated(identifier, self.sequences_before));
    let comparison = match activated.filter(|_| !omitted) {
      Some(index) => {
        if sets.contents.may_hold(index, content) {
          Comparison::Agreed
        } else {
          Comparison::Differed
        }
      }
      None if kept && !omitted => return,
      // A set whose identifier the walk did not read may be of another identifier, and stands for none.
      None if identifier.is_none() => Comparison::Hidden,
      None => {
        if let Some(stand_in) = &sets.stand_in {
          if stand_in.may_be(content) {
            Comparison::Hidden
          } else {
            Comparison::Differed
          }
        } else {
          sets.stand_in = Some(StandIn::of(content));
          Comparison::Hidden
        }
      }
    };
    self.after = self.after.max(comparison);
  }
}
