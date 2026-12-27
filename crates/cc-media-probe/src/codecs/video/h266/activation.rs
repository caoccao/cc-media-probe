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

//! ITU-T H.266, sections 7.4.3.4, 7.4.3.5 and 7.4.3.8: the first picture's activation, which its picture header makes
//! (`api.md` section 11.7): `ph_pic_parameter_set_id` names a picture parameter set, which names a sequence parameter
//! set, the primary one, which can name a video parameter set. Each link resolves among the sets ahead of the picture,
//! of whatever layer, since the sets of every layer share their identifiers, to the last of its identifier; one that a
//! set read and not kept may answer cannot be followed and establishes nothing. With every candidate read, a link of
//! the first two that no set answers damages the stream, while a video parameter set that is missing warns, as H.265's
//! does; without every candidate they establish nothing.

use super::parser::H266Header;
use crate::codecs::video::parameter_sets::kept::{Kept, KeptSet};
use crate::codecs::video::parameter_sets::search::{Damage, End, Search};
use crate::codecs::video::parameter_sets::source::{self, FromSets, Representation};

/// What an H.266 stream's header was read from.
pub(super) type Source<'source> = source::Source<'source, H266Header>;

/// What the links of the first picture's activation established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Resolution {
  /// The place of the primary sequence parameter set among those that the details keep.
  pub(super) primary: Option<usize>,
  /// What damages the stream.
  pub(super) damage: Option<Damage>,
  /// Whether the primary set names a video parameter set that no set read has.
  pub(super) video_missing: bool,
}

/// Where the link that names `identifier` ends among `sets`, with what `names` takes of the set there.
fn follow<Set: KeptSet, Name>(sets: &Kept<Set>, identifier: u32, names: impl Fn(&Set) -> Name) -> End<Name> {
  let mut search = Search::new(identifier, sets.sets().len());
  for set in sets.sets() {
    search.take(set.identifier(), names(set));
  }
  search.end(&sets.omitted_identifiers)
}

/// The resolution of the first picture's activation among the candidates of `source`.
pub(super) fn resolve(source: &Source<'_>) -> Resolution {
  let named = source.walk.and_then(|walk| Some((&walk.sets, walk.picture?)));
  let Some((sets, picture)) = named else {
    return Resolution::default();
  };
  let every_candidate = source.every_candidate();
  let damaged = |damage| Resolution {
    damage: every_candidate.then_some(damage),
    ..Resolution::default()
  };
  let sequence = match follow(&sets.pictures, picture, |set| set.sequence_parameter_set_identifier) {
    End::At(_, Some(sequence)) => sequence.0,
    End::Nowhere => return damaged(Damage::Slice(picture)),
    End::At(_, None) | End::Hidden => return Resolution::default(),
  };
  let (primary, video) = match follow(&sets.sequences, sequence, |set| set.video_parameter_set_identifier) {
    End::At(place, video) => (place, video),
    End::Nowhere => return damaged(Damage::Picture(sequence)),
    End::Hidden => return Resolution::default(),
  };
  // sps_video_parameter_set_id 0 names no set (section 7.4.3.4).
  let video = video.map(|video| video.0).filter(|&video| video > 0);
  let missing = video.is_some_and(|video| matches!(follow(&sets.videos, video, |_| ()), End::Nowhere));
  Resolution {
    primary: Some(primary),
    damage: None,
    video_missing: every_candidate && missing,
  }
}

impl FromSets for H266Header {
  type Resolution = Resolution;

  fn representation(&self) -> Option<Representation> {
    self.format.map(|_| Representation::Stream)
  }

  fn record_only(&self) -> bool {
    false
  }

  fn reached_first_slice(&self) -> bool {
    self.picture.is_some() && !self.beginning.within && self.slices == 0
  }

  fn read_no_set(&self) -> bool {
    !self.sets.any()
  }

  fn resolution(source: &Source<'_>) -> Resolution {
    resolve(source)
  }

  fn damaged(resolution: &Resolution) -> bool {
    resolution.damage.is_some()
  }

  fn source_mapped(
    source: &Source<'_>,
    resolution: &Resolution,
    ending: &crate::codecs::Assembled<Self, ()>,
    budget: &mut crate::input::Budget,
  ) -> Result<crate::codecs::reading::Mapped, crate::Limit> {
    super::map::source_mapped(source, resolution, ending, budget)
  }
}
