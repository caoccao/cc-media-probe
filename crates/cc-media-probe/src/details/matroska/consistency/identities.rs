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

//! The identities that every `TrackEntry` must have and the values that none of them can have (RFC 9559 section
//! 5.1.4.1), among them a number that another track has or that no block can hold, since a block names its track by
//! nothing else (section 10).

use std::collections::HashMap;

use super::constants::NUMBERS;
use crate::details::{MatroskaDetails, MatroskaTrackDetails};
use crate::model::Identifier;
use crate::utilities::ebml::BLOCK_TRACK_NUMBERS;

impl MatroskaDetails {
  /// The streams whose number another one has, each with whether an entry ahead of its own has it, which is what the
  /// probe warns of (the gate review of plan revision 368).
  pub(super) fn shared_numbers(&self) -> HashMap<usize, bool> {
    let (mut last, mut shared) = (HashMap::new(), HashMap::new());
    for track in self.tracks() {
      let number = track
        .track_number()
        .filter(|number| BLOCK_TRACK_NUMBERS.contains(number));
      if let Some(earlier) = number.and_then(|number| last.insert(number, track.stream_index())) {
        shared.entry(earlier).or_insert(false);
        shared.insert(track.stream_index(), true);
      }
    }
    shared
  }
}

impl MatroskaTrackDetails {
  /// Whether the entry gives no value of an identity, each of which it must have (RFC 9559 section 5.1.4.1).
  pub(super) fn lacks_an_identity(&self) -> bool {
    self.track_number.is_none()
      || self.track_unique_identifier.is_none()
      || self.track_type.is_none()
      || self.codec_identifier.is_none()
  }

  /// What the entry stores of each identity that is a number, where it cannot have that one: the `TrackNumber`, the
  /// `TrackUID` and the `TrackType`.
  pub(super) fn forbidden_numbers(&self) -> [Option<u64>; NUMBERS] {
    let unique = self.track_unique_identifier.as_ref();
    [
      self
        .track_number()
        .filter(|number| !BLOCK_TRACK_NUMBERS.contains(number)),
      unique.filter(|stored| Identifier::is_zero(stored)).map(|_| 0),
      self.track_type.filter(|stored| *stored == 0),
    ]
  }

  /// Whether the entry stores an identity with a value that it cannot have.
  pub(super) fn has_a_forbidden_identity(&self) -> bool {
    self.codec_identifier_data.is_some() || self.forbidden_numbers().iter().any(Option::is_some)
  }
}
