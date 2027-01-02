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

//! The numbers by which the blocks of a segment name its tracks (RFC 9559 sections 5.1.4.1.1 and 10).
//!
//! A block names its track by the `TrackNumber` and by nothing else, so one that several entries have names none of
//! them. Each of their streams is damaged for it, and the number stands as the file stores it (plan Phase 5, task 1;
//! the gate review of plan revision 368). The entries are compared once, those of the copy that the report takes. Nor
//! does a block name a track whose number is beyond what its header can hold, which damages that stream alone (the
//! review of revision 369).

use super::constants::TRACK_NUMBER;
use super::ebml::{Value, ValueFault};
use super::schema::Definition;
use super::staging::{Group, Track};
use crate::utilities::ebml::BLOCK_TRACK_NUMBERS;

/// A `TrackNumber` by which a block can name a track, and where its element starts.
pub(super) struct Number {
  value: u64,
  pub(super) position: u64,
  /// Whether an entry ahead of its own has it.
  pub(super) is_repeated: bool,
}

/// The `value` of the element of `definition`, or the fault of a `TrackNumber` that its row allows and no block can
/// hold.
pub(super) fn named_by_blocks<'data>(definition: &Definition, value: Value<'data>) -> Result<Value<'data>, ValueFault> {
  match value {
    Value::Unsigned(number) if definition.identifier == TRACK_NUMBER && !BLOCK_TRACK_NUMBERS.contains(&number) => {
      Err(ValueFault::Name)
    }
    _ => Ok(value),
  }
}

impl Group {
  /// Takes `value` for the number of the last entry, whatever the storage keeps of its text. One that no block can hold,
  /// as the 0 that no track can have, has a fault of its own and names nothing.
  pub(super) fn take_number(&mut self, value: u64, position: u64) {
    if let Some(track) = self.entries.last_mut() {
      track.number = BLOCK_TRACK_NUMBERS.contains(&value).then_some(Number {
        value,
        position,
        is_repeated: false,
      });
    }
  }

  /// Takes each entry whose number another one has for damaged, and has each of them but the first in the file warn of
  /// it. Sorting the entries in their place takes no memory, and no more work than their own number allows.
  pub(super) fn compare_numbers(&mut self) {
    let value = |track: &Track| track.number.as_ref().map(|number| number.value);
    let place = |track: &Track| track.details.stream_index();
    self.entries.sort_unstable_by_key(|track| (value(track), place(track)));
    let mut previous: Option<&mut Track> = None;
    for track in &mut self.entries {
      if let Some(previous) = previous
        && value(previous) == value(track)
        && let Some(number) = &mut track.number
      {
        number.is_repeated = true;
        track.damaged = true;
        previous.damaged = true;
      }
      previous = Some(track);
    }
    self.entries.sort_unstable_by_key(place);
  }
}
