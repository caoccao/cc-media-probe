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

//! ITU-T H.264, sections 7.4.1.2.1 and D.2.2: the links of the first picture's activation, resolved among the sets that
//! it could activate (`api.md` section 11.5). Each link resolves where its activation happens, to the last set of its
//! identifier before it, those of the configuration record first: the buffering-period message's at the message, and
//! the slice's, through its picture parameter set, at the slice. A link that resolves to a set read and not kept, or to
//! a picture parameter set cut before the identifier that it names, cannot be followed and establishes nothing, the
//! other link's resolution among them, since the probe cannot tell whether the two agree (the maintainer's choice at
//! the review of revision 223 of plan Phase 4, task 8). With every candidate read, a link that resolves to nothing and
//! a message and a slice that name different sequence parameter sets damage the stream; without every candidate they
//! establish nothing either. The message's link, and its payload beside the set that it names, which the message's
//! syntax reads whatever slice follows, are judged whether or not the walk read a slice after it (the review of
//! revision 227), and damage the stream once every set before the message was read, which alone its link resolves
//! among, whether or not every candidate of the slice's was (the review of revision 228), and so does a set of the
//! activated identifier read after the message whose RBSP differs from the activated set's, which no slice can make
//! conform (section 7.4.1.2.1; the review of revision 233), a byte stream's set that the end of the data cut only where
//! the bytes that it holds already differ (`contents`; the review of revision 234), each compared once, as the walk
//! read it, where the walk kept the activated set, one that the storage could not keep among them
//! (`Activation::compare`; the maintainer's choice at the review of revision 236; the review of revision 237), and
//! beside a configuration record's activated set those that the walk kept, and the first that it did not keep, which
//! the walk keeps as the set that stands for the others, through its RBSP, which shows a change where it differs, and
//! hides the comparison otherwise (the maintainer's choices at the reviews of revisions 237 and 239), as two that
//! differ show one beside an activated set that the walk read and did not keep, whose link it does not follow (the
//! review of revision 238). Beside a linked parameter-set track that the probe did not read, whose sets may replace the
//! record's or answer a link that none read answers, a link that ends at the record's sets or nowhere establishes
//! nothing, while one that ends at the sample's own sets stands, and so does what those sets show of one another (the
//! review of revision 241). The primary set is the one that the message activated, in an IDR access unit alone, or else
//! the one that the slice's chain names: a message of another access unit refers to the set already active, which
//! activates nothing (section 7.4.1.2.1, NOTE 3; the review of revision 224). The slice's picture parameter set, where
//! its link finds one, is the first picture's, which a recovery-point message's fields are judged beside, whether or
//! not the primary set is known (section D.2.8; the reviews of revisions 229 and 230).

use super::activation::{Activation, Comparison};
use super::contents::StandIn;
use super::delays::{Delays, Fit, delays, fit};
use super::identifiers::Identifiers;
use super::storage::Sets;

/// The parameter sets that the first picture could activate and that were kept, in decoding order: those of the
/// configuration record first, then those of the stream's own data.
pub(super) trait Candidates {
  /// The sequence parameter sets.
  fn sequence_count(&self) -> usize;
  /// The `seq_parameter_set_id` of the sequence parameter set at `index`.
  fn sequence_identifier(&self, index: usize) -> Option<u32>;
  /// Whether the sequence parameter sets at `first` and `second` may have the same RBSP: the same bytes, or, where the
  /// walk holds the start of one alone, bytes that start the other's (`contents`).
  fn may_agree(&self, first: usize, second: usize) -> bool;
  /// Whether the sequence parameter set at `index` may have the RBSP of `stand_in`, as `StandIn::may_be` says.
  fn may_match(&self, index: usize, stand_in: &StandIn<'_>) -> bool;
  /// The picture parameter sets.
  fn picture_count(&self) -> usize;
  /// The `pic_parameter_set_id` and the `seq_parameter_set_id` of the picture parameter set at `index`.
  fn picture_identifiers(&self, index: usize) -> (Option<u32>, Option<u32>);
  /// What the HRD parameters of the sequence parameter set at `index` call for in a buffering-period message, where
  /// its fields tell it.
  fn delays(&self, index: usize) -> Option<Delays>;
}

/// What the walk of the stream's own data read beside the candidates.
pub(super) struct Walk<'walk> {
  /// The sequence parameter sets of the configuration record, which come before the walk's.
  pub(super) record_sequences: usize,
  /// The picture parameter sets of the configuration record, which come before the walk's.
  pub(super) record_pictures: usize,
  /// The first picture's activation.
  pub(super) activation: &'walk Activation,
  /// The identifiers of the sequence parameter sets read and not kept, which come after those kept.
  pub(super) omitted_sequences: &'walk Identifiers,
  /// The identifiers of the picture parameter sets read and not kept.
  pub(super) omitted_pictures: &'walk Identifiers,
  /// The sequence parameter set that stands for an activated set that the walk holds no bytes of, where one does.
  pub(super) stand_in: Option<StandIn<'walk>>,
}

impl Walk<'_> {
  /// The sequence parameter sets kept before the buffering-period message, the configuration record's among them.
  fn kept_before_message(&self) -> usize {
    self
      .record_sequences
      .saturating_add(usize::from(self.activation.sequences_before))
  }
}

/// What breaks the rules of activation (`api.md` section 11.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Damage {
  /// The slice's `pic_parameter_set_id` names no picture parameter set before the slice.
  Slice(u32),
  /// The picture parameter set's `seq_parameter_set_id` names no sequence parameter set before the slice.
  Picture(u32),
  /// The buffering-period message's `seq_parameter_set_id` names no sequence parameter set before the message.
  Message(u32),
  /// The message names one sequence parameter set and the slice's picture parameter set another (section D.2.2).
  Disagreement {
    /// The identifier that the message names.
    message: u32,
    /// The identifier that the picture parameter set names.
    picture: u32,
  },
  /// A sequence parameter set of the identifier that the message activated, between the message and the slice, has
  /// another RBSP than the activated set (section 7.4.1.2.1).
  Changed(u32),
  /// The message's payload does not end with its alignment bits after the delay fields that the HRD parameters of the
  /// set that it names call for (sections D.1.1 and D.1.2; the reviews of revisions 226 and 227 of plan Phase 4, task
  /// 8).
  Delays(u32),
}

/// What the links of the first picture's activation established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Resolution {
  /// The candidate index of the primary sequence parameter set.
  pub(crate) primary: Option<usize>,
  /// The candidate index of the first slice's picture parameter set, where its link finds one, whether or not the
  /// primary sequence parameter set is known (the review of revision 230 of plan Phase 4, task 8).
  pub(crate) picture: Option<usize>,
  /// What damages the stream, with every candidate read.
  pub(crate) damage: Option<Damage>,
  /// The candidate index of the sequence parameter set that the buffering-period message names, where its link is
  /// followed.
  pub(crate) named: Option<usize>,
}

/// Where one link ends.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
  /// At the candidate of this index.
  Followed(usize),
  /// Nowhere that the probe can follow.
  Unfollowable,
  /// Nowhere: no candidate holds the set.
  Unresolved(Damage),
}

/// What the probe read of the candidates: every set before the buffering-period message, among which alone its link
/// resolves, and every set that the first picture could activate.
#[derive(Clone, Copy)]
pub(super) struct Read {
  /// Whether every set before the message was read.
  pub(super) before_message: bool,
  /// Whether every candidate was read.
  pub(super) every_candidate: bool,
  /// Whether a linked parameter-set track that the probe did not read may hold sets of the stream: a link that ends at
  /// a set of the configuration record, which a linked set may replace, or at none, which a linked set may answer,
  /// cannot be followed then, while one that ends at a set of the sample can, since the sample's units follow one
  /// another in decoding order (`api.md` section 11.5; the review of revision 241 of plan Phase 4, task 8).
  pub(super) linked: bool,
}

/// The resolution of the first picture's activation that `walk` read among `candidates`, of which `read` says what
/// was read: a damage stands where the candidates that it depends on were read, the message's own beside every set
/// before it (the review of revision 228).
pub(super) fn resolve(candidates: &impl Candidates, walk: &Walk<'_>, read: Read) -> Resolution {
  let activation = walk.activation;
  let period = activation.buffering_period();
  let message = period.map(|period| message_end(candidates, walk, read, period.identifier));
  let slice = activation
    .picture
    .map(|picture| slice_end(candidates, walk, read, picture));
  let picture = slice.and_then(|(.., picture)| picture);
  let ends = [message, slice.map(|(end, ..)| end)];
  let unresolved = ends.into_iter().flatten().filter_map(|end| match end {
    End::Unresolved(damage) => Some(damage),
    _ => None,
  });
  let disagreement = match (period, slice) {
    (Some(period), Some((_, Some(picture), _))) if period.identifier != picture => Some(Damage::Disagreement {
      message: period.identifier,
      picture,
    }),
    _ => None,
  };
  // A link that cannot be followed hides what it would show: the slice's, beside a message that resolved, whether the
  // two disagree (the maintainer's choice at the review of revision 223).
  let mut unfollowable = ends.contains(&Some(End::Unfollowable));
  let (mut changed, mut delays) = (None, None);
  let differed = activation.after == Comparison::Differed;
  if let (Some(End::Unfollowable), Some(period)) = (message, period) {
    // The walk read the activated set and did not keep it, or a linked track that was not read may hold it: two sets of
    // its identifier read after the message whose RBSPs differ, as far as the bytes held show, show that one of them
    // changed it, whatever it was (the reviews of revisions 238 and 241; the maintainer's choice at the review of
    // revision 239).
    let identifier = period.identifier;
    let before = walk.kept_before_message();
    let mut after =
      (before..candidates.sequence_count()).filter(|&index| candidates.sequence_identifier(index) == Some(identifier));
    let differing = after.next().is_some_and(|first| {
      after.any(|index| !candidates.may_agree(first, index))
        || walk
          .stand_in
          .is_some_and(|stand_in| !candidates.may_match(first, &stand_in))
    });
    changed = (differed || differing).then_some(Damage::Changed(identifier));
  } else if let (Some(End::Followed(activated)), Some(period)) = (message, period) {
    let identifier = period.identifier;
    let before = walk.kept_before_message();
    // The walk compared each set of the identifier read after the message with the activated set as it read it, once,
    // where it kept that set (the maintainer's choice at the review of revision 236; the review of revision 237); beside
    // a configuration record's set, the sets that it kept are compared here, and the first that it did not keep, which
    // stands for the others, through its RBSP (the maintainer's choices at the reviews of revisions 237 and 239).
    let record = activated < walk.record_sequences;
    let other = record
      && ((before..candidates.sequence_count()).any(|index| {
        candidates.sequence_identifier(index) == Some(identifier) && !candidates.may_agree(activated, index)
      }) || walk
        .stand_in
        .is_some_and(|stand_in| !candidates.may_match(activated, &stand_in)));
    changed = (other || differed).then_some(Damage::Changed(identifier));
    unfollowable |= activation.after == Comparison::Hidden;
    // The message's syntax holds the delay fields that the set's HRD parameters call for, then its alignment bits, in a
    // count that leaves the rest of the payload room in its unit (sections 7.4.1, D.1.1 and D.1.2; the review of
    // revision 233).
    let malformed = fit(candidates.delays(activated), period.room, period.alignments) == Fit::Malformed;
    delays = malformed.then_some(Damage::Delays(identifier));
  }
  let named = match message {
    Some(End::Followed(index)) => Some(index),
    _ => None,
  };
  let mut problems = unresolved.chain(disagreement).chain(changed).chain(delays);
  if problems.clone().next().is_some() {
    // The message's own damages, and a set of its identifier read after it with another RBSP, which no slice can
    // undo, stand beside every set before it (the reviews of revisions 228 and 233). Beside a linked track that was not
    // read, every problem left rests on the sample's own sets, which no set of that track can undo, since the links to
    // the record's sets and to none are not followed (the review of revision 241).
    let established = |damage: &Damage| match damage {
      _ if read.linked => true,
      Damage::Message(_) | Damage::Delays(_) | Damage::Changed(_) => read.before_message,
      _ => read.every_candidate,
    };
    return Resolution {
      primary: None,
      picture,
      damage: problems.find(established),
      named,
    };
  }
  let primary = match ends {
    _ if unfollowable => None,
    [Some(End::Followed(index)), Some(_)] if activation.refresh => Some(index),
    [_, Some(End::Followed(index))] => Some(index),
    _ => None,
  };
  Resolution {
    primary,
    picture,
    damage: None,
    named,
  }
}

/// The last sequence parameter set of `identifier` among the first `count` candidates.
fn last_sequence(candidates: &impl Candidates, identifier: u32, count: usize) -> Option<usize> {
  (0..count.min(candidates.sequence_count()))
    .rev()
    .find(|&index| candidates.sequence_identifier(index) == Some(identifier))
}

/// Where the buffering-period message's link to `identifier` ends: at the last sequence parameter set of it before the
/// message, which a set of it read before the message and not kept, the last of them, hides, and so does a linked track
/// that was not read where that set is the record's.
fn message_end(candidates: &impl Candidates, walk: &Walk<'_>, read: Read, identifier: u32) -> End {
  if walk.activation.omitted_before.contains(identifier) {
    return End::Unfollowable;
  }
  let last = last_sequence(candidates, identifier, walk.kept_before_message());
  followed(last, walk, read, Damage::Message(identifier))
}

/// Where a link ends whose identifier the sequence parameter set at `found` answers, or none, which is `damage`: at
/// that set, or nowhere, unless a linked track that was not read may hold a set that replaces the record's or answers
/// the link.
fn followed(found: Option<usize>, walk: &Walk<'_>, read: Read, damage: Damage) -> End {
  match found {
    Some(index) if !read.linked || index >= walk.record_sequences => End::Followed(index),
    None if !read.linked => End::Unresolved(damage),
    _ => End::Unfollowable,
  }
}

/// Where the slice's link to the picture parameter set `picture` ends, through the sequence parameter set that the
/// picture parameter set names, with that identifier where the set holds it, and the candidate index of the picture
/// parameter set where the link finds it; a linked track that was not read hides a picture parameter set of the record,
/// with whatever it names, and one that the link does not find.
fn slice_end(
  candidates: &impl Candidates,
  walk: &Walk<'_>,
  read: Read,
  picture: u32,
) -> (End, Option<u32>, Option<usize>) {
  let found = (0..candidates.picture_count())
    .rev()
    .find(|&index| candidates.picture_identifiers(index).0 == Some(picture));
  let replaceable = read.linked && found.is_none_or(|index| index < walk.record_pictures);
  if walk.omitted_pictures.contains(picture) || replaceable {
    return (End::Unfollowable, None, None);
  }
  let Some(index) = found else {
    return (End::Unresolved(Damage::Slice(picture)), None, None);
  };
  let Some(sequence) = candidates.picture_identifiers(index).1 else {
    return (End::Unfollowable, None, found);
  };
  if walk.omitted_sequences.contains(sequence) {
    return (End::Unfollowable, Some(sequence), found);
  }
  let last = last_sequence(candidates, sequence, candidates.sequence_count());
  let end = followed(last, walk, read, Damage::Picture(sequence));
  (end, Some(sequence), found)
}

/// The walk's own sets, alone the candidates of a byte stream, which has no configuration record.
impl Candidates for Sets {
  fn sequence_count(&self) -> usize {
    usize::from(self.sequence_count)
  }

  fn sequence_identifier(&self, index: usize) -> Option<u32> {
    let set = self.sequences().get(index)?;
    set.sequence_parameter_set_identifier.map(|identifier| identifier.0)
  }

  fn may_agree(&self, first: usize, second: usize) -> bool {
    self.contents().may_agree(first, second)
  }

  fn may_match(&self, index: usize, stand_in: &StandIn<'_>) -> bool {
    self.contents().may_match(index, stand_in)
  }

  fn picture_count(&self) -> usize {
    usize::from(self.picture_count)
  }

  fn picture_identifiers(&self, index: usize) -> (Option<u32>, Option<u32>) {
    self.pictures().get(index).map_or((None, None), |set| {
      (
        set.picture_parameter_set_identifier.map(|identifier| identifier.0),
        set.sequence_parameter_set_identifier.map(|identifier| identifier.0),
      )
    })
  }

  fn delays(&self, index: usize) -> Option<Delays> {
    self.sequences().get(index).and_then(delays)
  }
}

impl Sets {
  /// The resolution of `activation` among these sets alone, every candidate read where `every_candidate` says so, and
  /// every set before the message with them.
  pub(super) fn resolution(&self, activation: &Activation, every_candidate: bool) -> Resolution {
    let walk = Walk {
      record_sequences: 0,
      record_pictures: 0,
      activation,
      omitted_sequences: &self.omitted_sequence_identifiers,
      omitted_pictures: &self.omitted_picture_identifiers,
      stand_in: self.stand_in(),
    };
    let read = Read {
      before_message: every_candidate,
      every_candidate,
      linked: false,
    };
    resolve(self, &walk, read)
  }

  /// The index of the set that a buffering-period message read now names among these sets alone: the last kept of
  /// `identifier`, where no set of it was read and not kept, which would hide it.
  pub(super) fn named(&self, identifier: u32) -> Option<usize> {
    if self.omitted_sequence_identifiers.contains(identifier) {
      return None;
    }
    last_sequence(self, identifier, self.sequence_count())
  }

  /// The index of the set that a buffering-period message of `identifier`, read after the first `before` sets kept,
  /// activated among these sets alone: the last of `identifier` among those.
  pub(super) fn activated(&self, identifier: u32, before: u8) -> Option<usize> {
    last_sequence(self, identifier, usize::from(before))
  }
}
