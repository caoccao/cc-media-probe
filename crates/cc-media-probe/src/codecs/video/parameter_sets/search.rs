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

//! ITU-T H.265, sections 7.4.2.4.2 and 7.4.7.1, and ITU-T H.266, sections 7.4.3.4, 7.4.3.5 and 7.4.3.8: the links of a
//! first picture's activation, each of which names the last parameter set of an identifier read before it (R36), and
//! what damages the stream where no set answers one.

use super::identifiers::Identifiers;

/// What breaks the rules of activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Damage {
  /// The picture's `slice_pic_parameter_set_id` or `ph_pic_parameter_set_id` names no picture parameter set before it.
  Slice(u32),
  /// The picture parameter set's `pps_seq_parameter_set_id` names no sequence parameter set before the
  /// picture.
  Picture(u32),
}

/// Where a link ends.
pub(crate) enum End<Set> {
  /// At the last set of its identifier, at this place among those of its kind.
  At(usize, Set),
  /// At a set that was not kept, or that a set not kept may have replaced.
  Hidden,
  /// Nowhere: no set has the identifier.
  Nowhere,
}

/// The last set of an identifier among those of one kind, in decoding order, as they are taken.
pub(crate) struct Search<Set> {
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
  pub(crate) fn new(named: u32, most: usize) -> Self {
    Self {
      named,
      taken: 0,
      most,
      omitted: Identifiers::default(),
      found: None,
    }
  }

  /// Takes the next set, of `identifier`.
  pub(crate) fn take(&mut self, identifier: Option<u32>, set: Set) {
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
  pub(crate) fn end(mut self, omitted: &Identifiers) -> End<Set> {
    self.omitted.join(omitted);
    match self.found {
      _ if self.omitted.contains(self.named) => End::Hidden,
      Some((place, set)) => End::At(place, set),
      None => End::Nowhere,
    }
  }
}
