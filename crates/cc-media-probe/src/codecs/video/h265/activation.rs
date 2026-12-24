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

//! ITU-T H.265, sections 7.4.2.4.2 and 7.4.7.1: the first picture's activation, which its first slice segment alone
//! makes (the maintainer's choice at plan Phase 4, task 9; `api.md` section 11.6): `slice_pic_parameter_set_id` names a
//! picture parameter set, which names a sequence parameter set, the primary one, which names a video parameter set.
//! Each link resolves among the sets that the picture could activate, those of the configuration record first and then
//! those of the stream's own data ahead of the slice, to the last of its identifier. A link that a set read and not
//! kept may answer cannot be followed and establishes nothing (the maintainer's choice at the review of revision 250).
//! With every candidate read, a link of the first two that no set answers damages the stream, while a video parameter
//! set that is missing warns, since decoders of the profiles of Annex A may ignore video parameter sets (section
//! 7.4.3.1; the maintainer's choice at part 9b); without every candidate they establish nothing. The `TemporalId` of
//! the picture parameter set must not lie above the picture's; the picture's is one of the sub-layers that the primary
//! set and its video parameter set state (sections 7.4.3.1 and 7.4.3.2.1; the review of revision 261); and the primary
//! set's `sps_temporal_id_nesting_flag` leaves a picture above the lowest sub-layer some types alone (section 7.4.2.2):
//! each warns where it does not hold, as soon as the link to its set is followed, whatever the links after it establish
//! (the review of revision 260). So does a primary set that states more sub-layers than its video parameter set, or no
//! temporal nesting beside that set's (section 7.4.3.2.1; the review of revision 262).
//!
//! The candidates are read where they lie, the record's in its bytes, so that what the activation establishes, on which
//! the state of the stream's header depends, never depends on what the retained data holds (plan section 7.4, "End of
//! input, limits"; the review of revision 243 of plan Phase 4, task 8).

use super::contents::{Entries, Entry};
use super::parser::{Binding, Format, H265Header};
use super::picture::Picture;
use super::sequence::Sequence;
use super::storage::{KeptSet, TakeSets, read_set};
use super::unit::UnitHeader;
use super::video::Video;
use crate::codecs::video::parameter_sets::identifiers::Identifiers;
use crate::codecs::video::parameter_sets::joined_from_sets;
use crate::codecs::video::parameter_sets::rbsp::Ending;
use crate::codecs::video::parameter_sets::source::{self, FromSets};
use crate::details::h265::constants::{MOST_PICTURE_SETS, MOST_SEQUENCE_SETS, MOST_VIDEO_SETS};

/// What an H.265 stream's header was read from.
pub(super) type Source<'source> = source::Source<'source, H265Header>;

/// What the walk read of the first picture's activation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Activation {
  /// `slice_pic_parameter_set_id` of the first slice segment's header, once it holds.
  pub(super) picture: Option<u32>,
  /// The header of the slice's unit, or of the last coded slice that a byte stream passed over before it.
  pub(super) slice: Option<UnitHeader>,
}

/// What breaks the rules of activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Damage {
  /// `slice_pic_parameter_set_id` names no picture parameter set before the slice.
  Slice(u32),
  /// The picture parameter set's `pps_seq_parameter_set_id` names no sequence parameter set before the slice.
  Picture(u32),
}

/// What the links of the first picture's activation established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Resolution {
  /// The place of the primary sequence parameter set among those that the details keep.
  pub(super) primary: Option<usize>,
  /// What damages the stream.
  pub(super) damage: Option<Damage>,
  /// Whether the primary set names a video parameter set that no set read has.
  pub(super) video_missing: bool,
  /// Whether the `TemporalId` of the picture parameter set lies above the picture's, or the picture's above the
  /// sub-layers of the primary set or of its video parameter set, or above 0 beside a type that the temporal nesting of
  /// the primary set excludes.
  pub(super) temporal_forbidden: bool,
  /// Whether the primary set states more sub-layers than its video parameter set, or no temporal nesting beside it.
  pub(super) video_disagrees: bool,
}

/// Where a link ends.
enum End<Set> {
  /// At the last set of its identifier, at this place among those of its kind.
  At(usize, Set),
  /// At a set that was not kept, or that a set not kept may have replaced.
  Hidden,
  /// Nowhere: no set has the identifier.
  Nowhere,
}

/// The last set of an identifier among those of one kind, in decoding order, as they are taken.
struct Search<Set> {
  /// The identifier that the link names.
  named: u32,
  /// The sets of the kind taken.
  taken: usize,
  /// The most sets of the kind that the details keep.
  most: usize,
  /// The identifiers of the sets not kept.
  omitted: Identifiers,
  /// The last set kept of the identifier, with its place.
  found: Option<(usize, Set)>,
}

impl<Set> Search<Set> {
  /// The search for `named` among sets of which the details keep `most`.
  fn new(named: u32, most: usize) -> Self {
    Self {
      named,
      taken: 0,
      most,
      omitted: Identifiers::default(),
      found: None,
    }
  }

  /// Takes the next set, of `identifier`.
  fn take(&mut self, identifier: Option<u32>, set: Set) {
    let place = self.taken;
    self.taken = place.saturating_add(1);
    if place >= self.most {
      self.omitted.insert(identifier);
    } else if identifier == Some(self.named) {
      self.found = Some((place, set));
    }
  }

  /// Where the link ends, beside the identifiers `omitted` of the sets that the walk counted, which join those of the
  /// sets that it kept beyond the details' most, so that where the link ends does not depend on which of the record and
  /// the walk held each set (the review of revision 261 of plan Phase 4, task 9).
  fn end(mut self, omitted: &Identifiers) -> End<Set> {
    self.omitted.join(omitted);
    match self.found {
      _ if self.omitted.contains(self.named) => End::Hidden,
      Some((place, set)) => End::At(place, set),
      None => End::Nowhere,
    }
  }
}

/// The picture parameter sets of an identifier, each by the sequence parameter set that it names and its `TemporalId`.
impl TakeSets for Search<(Option<u32>, u8)> {
  fn video(&mut self, _set: &Video) {}
  fn sequence(&mut self, _set: &Sequence) {}

  fn picture(&mut self, set: &Picture, temporal: u8) {
    let names = set.sequence_parameter_set_identifier.map(|identifier| identifier.0);
    self.take(set.identifier(), (names, temporal));
  }
}

/// What a video or sequence parameter set states of the sub-layers of its pictures.
#[derive(Clone, Copy)]
struct SubLayers {
  /// `vps_max_sub_layers_minus1` or `sps_max_sub_layers_minus1`, the highest `TemporalId` of its pictures.
  highest: Option<u8>,
  /// Whether `vps_temporal_id_nesting_flag` or `sps_temporal_id_nesting_flag` is 1.
  nesting: bool,
}

impl SubLayers {
  /// What the fields of a set state.
  fn of(highest: Option<u8>, nesting: Option<bool>) -> Self {
    Self {
      highest,
      nesting: nesting == Some(true),
    }
  }

  /// Whether a picture of `temporal` lies above them.
  fn below(self, temporal: u8) -> bool {
    self.highest.is_some_and(|highest| temporal > highest)
  }

  /// Whether these, a video parameter set's, contradict `sequence`, those of a sequence parameter set that names it,
  /// which may state no more sub-layers, and states temporal nesting where these do (section 7.4.3.2.1).
  fn contradict(self, sequence: Self) -> bool {
    sequence.highest.is_some_and(|highest| self.below(highest)) || (self.nesting && !sequence.nesting)
  }
}

/// The sequence parameter sets of an identifier, each by the video parameter set that it names and its sub-layers.
impl TakeSets for Search<(Option<u32>, SubLayers)> {
  fn video(&mut self, _set: &Video) {}

  fn sequence(&mut self, set: &Sequence) {
    let names = set.video_parameter_set_identifier.map(|identifier| identifier.0);
    let layers = SubLayers::of(set.maximum_sub_layers_minus_one, set.temporal_identifier_nesting_flag);
    self.take(set.identifier(), (names, layers));
  }

  fn picture(&mut self, _set: &Picture, _temporal: u8) {}
}

/// The video parameter sets of an identifier, each by its sub-layers.
impl TakeSets for Search<SubLayers> {
  fn video(&mut self, set: &Video) {
    let layers = SubLayers::of(set.maximum_sub_layers_minus_one, set.temporal_identifier_nesting_flag);
    self.take(set.identifier(), layers);
  }

  fn sequence(&mut self, _set: &Sequence) {}
  fn picture(&mut self, _set: &Picture, _temporal: u8) {}
}

/// The identifiers of the sequence and of the picture parameter sets read.
impl TakeSets for (Identifiers, Identifiers) {
  fn video(&mut self, _set: &Video) {}

  fn sequence(&mut self, set: &Sequence) {
    self.0.insert(set.identifier());
  }

  fn picture(&mut self, set: &Picture, _temporal: u8) {
    self.1.insert(set.identifier());
  }
}

/// The identifiers of the sequence and of the picture parameter sets of `source`, kept or not, which the finding of a
/// damaged activation names, in decoding order, those that the walk counted after those kept, so that they are the same
/// whichever of the record and the walk held each set (the review of revision 262 of plan Phase 4, task 9).
pub(super) fn read_identifiers(source: &Source<'_>) -> (Identifiers, Identifiers) {
  let mut read = <(Identifiers, Identifiers)>::default();
  candidates(source, &mut read);
  if let Some(walk) = source.walk {
    read.0.join(&walk.sets.sequences.omitted_identifiers);
    read.1.join(&walk.sets.pictures.omitted_identifiers);
  }
  read
}

/// Gives every candidate of `source` to `taker`, in decoding order: the record's sets, read again from its bytes, then
/// those that the walk kept.
fn candidates(source: &Source<'_>, taker: &mut impl TakeSets) {
  let entries = source
    .record
    .into_iter()
    .flat_map(|(header, bytes)| Entries::of(header, bytes));
  for entry in entries {
    if let Entry::Unit(unit, payload) = entry {
      let _ = read_set(unit, payload, Ending::Whole, taker);
    }
  }
  if let Some(walk) = source.walk {
    let sets = &walk.sets;
    sets.videos.sets().iter().for_each(|set| taker.video(set));
    sets.sequences.sets().iter().for_each(|set| taker.sequence(set));
    sets
      .pictures
      .sets()
      .iter()
      .for_each(|kept| taker.picture(&kept.set, kept.temporal));
  }
}

/// The resolution of the first picture's activation among the candidates of `source`.
pub(super) fn resolve(source: &Source<'_>) -> Resolution {
  let named = source
    .walk
    .and_then(|walk| Some((walk, walk.activation.picture?, walk.activation.slice?)));
  let Some((walk, picture, slice)) = named else {
    return Resolution::default();
  };
  let every_candidate = source.every_candidate();
  let damage = |damage| every_candidate.then_some(damage);
  let mut resolution = Resolution::default();
  let mut pictures = Search::<(Option<u32>, u8)>::new(picture, MOST_PICTURE_SETS);
  candidates(source, &mut pictures);
  let sequence = match pictures.end(&walk.sets.pictures.omitted_identifiers) {
    End::At(_, (sequence, temporal)) => {
      resolution.temporal_forbidden = temporal > slice.temporal;
      sequence
    }
    End::Hidden => None,
    End::Nowhere => {
      resolution.damage = damage(Damage::Slice(picture));
      None
    }
  };
  let Some(sequence) = sequence else {
    return resolution;
  };
  let mut sequences = Search::<(Option<u32>, SubLayers)>::new(sequence, MOST_SEQUENCE_SETS);
  candidates(source, &mut sequences);
  let link = match sequences.end(&walk.sets.sequences.omitted_identifiers) {
    End::At(place, (video, layers)) => {
      resolution.primary = Some(place);
      resolution.temporal_forbidden |= layers.below(slice.temporal) || (layers.nesting && !slice.nested());
      video.map(|video| (video, layers))
    }
    End::Hidden => None,
    End::Nowhere => {
      resolution.damage = damage(Damage::Picture(sequence));
      None
    }
  };
  let Some((video, sequence)) = link else {
    return resolution;
  };
  let mut videos = Search::<SubLayers>::new(video, MOST_VIDEO_SETS);
  candidates(source, &mut videos);
  match videos.end(&walk.sets.videos.omitted_identifiers) {
    End::At(_, layers) => {
      resolution.temporal_forbidden |= layers.below(slice.temporal);
      resolution.video_disagrees = layers.contradict(sequence);
    }
    End::Hidden => {}
    End::Nowhere => resolution.video_missing = every_candidate,
  }
  resolution
}

impl FromSets for H265Header {
  type Resolution = Resolution;

  joined_from_sets!(super::map::source_mapped);

  fn record_only(&self) -> bool {
    self.format == Some(Format::ConfigurationRecord(Binding::RecordOnly))
  }

  fn reached_first_slice(&self) -> bool {
    self.activation.picture.is_some() && !self.beginning.within && self.slices == 0
  }

  fn read_no_set(&self) -> bool {
    !(self.sets.videos.any() || self.sets.sequences.any() || self.sets.pictures.any())
  }

  fn resolution(source: &Source<'_>) -> Resolution {
    resolve(source)
  }

  fn damaged(resolution: &Resolution) -> bool {
    resolution.damage.is_some()
  }
}
