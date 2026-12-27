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

//! What the details show of the first picture's activation, whose links the reader resolves and a reader of the details
//! can follow again (ITU-T H.265, sections 7.4.2.4.2 and 7.4.7.1; ITU-T H.266, section 7.4.3.8; `api.md` sections 11.6
//! and 11.7; R36). The primary set is the last of its identifier in its list, the one that the last picture parameter
//! set of the picture's identifier names, both kept. Where the details lack one, a set omitted may hide it: one of the
//! picture's kind of link, or of the next once the first is followed. Without such a set, two links that end at sets
//! establish a primary set, whatever else was read, so that the details cannot lack it; and one that no set answers
//! damages the stream where every candidate was read.

/// What the details show of the first picture's activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Links {
  /// What no reader gives together.
  Contradictory,
  /// A link that no set answers, with every candidate read, which damages the stream.
  Damaged,
  /// What a reader gives together, or no activation.
  Standing,
}

impl Links {
  /// Standing where `stand` says so, and contradictory otherwise.
  pub(crate) fn of(stand: bool) -> Self {
    if stand { Self::Standing } else { Self::Contradictory }
  }
}

/// The picture that an activation names, beside the sets that the details list.
pub(crate) struct Linked<Pictures, Sequences> {
  /// The identifier of the picture parameter set that the picture names.
  pub(crate) picture: u32,
  /// The picture parameter sets, each by its identifier and that of the sequence parameter set that it names.
  pub(crate) pictures: Pictures,
  /// The identifiers of the sequence parameter sets.
  pub(crate) sequences: Sequences,
  /// Whether a picture or a sequence parameter set was omitted.
  pub(crate) omitted: (bool, bool),
  /// Whether something else that the details hold may hide a link.
  pub(crate) hidden: bool,
  /// Whether the details show that every candidate was read.
  pub(crate) every_candidate: bool,
}

impl<Pictures, Sequences> Linked<Pictures, Sequences>
where
  Pictures: DoubleEndedIterator<Item = (Option<u32>, Option<u32>)>,
  Sequences: ExactSizeIterator<Item = Option<u32>> + DoubleEndedIterator,
{
  /// What the links show beside `primary`, the place of the primary set where the details state one.
  pub(crate) fn links(mut self, primary: Option<u32>) -> Links {
    let picture = Some(self.picture);
    let named = self
      .pictures
      .rfind(|(identifier, _)| *identifier == picture)
      .and_then(|(_, sequence)| sequence);
    let last = self
      .sequences
      .rposition(|identifier| named.is_some() && identifier == named);
    if let Some(index) = primary {
      return Links::of(last.is_some() && last == usize::try_from(index).ok());
    }
    let (pictures, sequences) = self.omitted;
    let hidden = self.hidden || pictures || (named.is_some() && sequences);
    if !hidden && last.is_none() && self.every_candidate {
      return Links::Damaged;
    }
    Links::of(hidden || last.is_none())
  }
}
