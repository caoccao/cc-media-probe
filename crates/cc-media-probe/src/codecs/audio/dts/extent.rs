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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2 and 7.5.2, annex E section E.2.2.3.3: the bytes that a structure states, a
//! core frame's by `FSIZE`, an extension substream's by `nuExtSSHeaderSize` and `nuExtSSFsize` and a `ReservedBox`'s
//! by its size, against what a packet shows of its end. A structure must fit the packet's known length, and one that
//! ends the packet, the extension substream of the highest index, which no structure of its frame can follow, or the
//! `ReservedBox`, which ends the `ddts` box, must reach the bytes that the packet holds, so a size that disagrees with
//! the packet's end is malformed where it is read (the reviews of plan Phase 4, task 5, part 5c).

use super::constants::HIGHEST_SUBSTREAM_INDEX;
use crate::codecs::reading::Record;

/// What a structure's header states of its bytes, as its fields are read, and what its packet shows of its end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Extent {
  /// The structure's bytes once its header states them, an extension substream's least before `nuExtSSFsize` does.
  pub(super) size: Option<usize>,
  /// Whether the structure ends its packet: an extension substream of the highest index whose size is read, or a
  /// `ReservedBox` whose size is.
  pub(super) last: bool,
  /// A packet's known length from the bits' first byte.
  room: Option<usize>,
  /// The bytes that a packet holds at least from the bits' first byte, those to its known end or those held.
  least: Option<usize>,
}

impl Extent {
  /// The extent of a structure whose bits start at `record`'s next byte, before its header states its bytes.
  pub(super) fn of(record: &Record<'_>) -> Self {
    Self {
      room: record.packet_room(),
      least: record.packet_least(),
      ..Self::default()
    }
  }

  /// The bytes of the extension substream of `nExtSSIndex` `index`, which `nuExtSSFsize` states: the substream of the
  /// highest index ends its frame, since a frame's indices ascend (section 7.5.2), and so its packet.
  pub(super) fn substream(&mut self, index: u8, bytes: usize) {
    (self.size, self.last) = (Some(bytes), index >= HIGHEST_SUBSTREAM_INDEX);
  }

  /// Whether the structure fits its packet after `start` bytes from the bits' first byte: it does not run past the
  /// packet's known end, and where it ends the packet, the packet holds no byte after it. A structure whose size is not
  /// read yet fits, and so does one in a stream, which shows no end.
  pub(super) fn fits(&self, start: usize) -> bool {
    let Some(size) = self.size else {
      return true;
    };
    let end = start.saturating_add(size);
    let within = self.room.is_none_or(|room| end <= room);
    let reaches = !self.last || self.least.is_none_or(|least| end >= least);
    within && reaches
  }
}
