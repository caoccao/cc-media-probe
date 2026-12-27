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

//! The skip over a leading ID3v2 tag from its header alone (plan Phase 3, task 15): `leading_id3v2` reads the bytes
//! of a header, at most 10, and gives the tag's extent, which the header bounds, without a read of the tag's body, so
//! that the skip costs those bytes on any input whatever the tag's size; and `id3v2_ending`, which a caller asks only where
//! a read at the extent's end found nothing, reads the tag's last byte to tell an input that ends inside the tag from
//! one that ends with it, as the maintainer chose at the task. A caller moves past the extent as it moves past any
//! range that it does not read: a positional input reads nothing for it, and a forward-only input reads through it
//! within the read limit, which counts the bytes read only to skip forward (plan section 7.5).
//!
//! The header's bytes are read one at a time, and the first that breaks the pattern ends the check, so that no byte
//! past the one that decides it is read, as the maintainer chose at the review of plan revision 115, which read a
//! check that an input's first byte decides use the read allowance that detection needed for the format's signature,
//! and the failure of a later read end the probe.

use std::cmp::Ordering;

use super::constants::HEADER_LENGTH;
use super::header::Id3v2Header;
use crate::input::{Budget, Failure, Filled, InternalSource, Refused, Room, fill};
use crate::utilities::widen;

/// Where a leading ID3v2 tag lies: from its header's position to the end that its header states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Id3v2Extent {
  /// The position of the tag's header.
  start: u64,
  /// The tag's header.
  header: Id3v2Header,
}

impl Id3v2Extent {
  /// The position just past the tag, where what follows it starts, or none where the tag ends past the last position
  /// that an offset can name, so that no input holds it whole, as the review of plan revision 115 asked, which read
  /// such an end taken for the last position.
  pub(crate) fn end(&self) -> Option<u64> {
    self.start.checked_add(self.header.tag_length())
  }

  /// The tag's header.
  pub(crate) fn header(&self) -> Id3v2Header {
    self.header
  }
}

/// What the bytes at a position say of a leading ID3v2 tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LeadingId3v2 {
  /// No ID3v2 header starts there: a byte breaks its pattern, and none after it was read. What follows starts there.
  Absent,
  /// A tag, which its header bounds; what follows starts at its end.
  Present(Id3v2Extent),
  /// The header's read stopped short, as the fill says, after bytes that can still begin a header: the input ended,
  /// the rest cannot be read, such as beyond a forward-only input's pinned prefix while detection reads, or a limit
  /// kept the rest from being read. It is never `Filled::Complete`.
  Short(Filled),
}

/// Where the input ended, where a read at the end of a tag gave nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Id3v2Ending {
  /// Exactly at the tag's end: its last byte is there.
  Exactly,
  /// Inside the tag, whose last byte is not there: the input cut the tag short.
  Inside,
  /// Nowhere that the reads can tell: the tag's last byte can no longer be read, as it lies behind a forward-only
  /// input's window or beyond its pinned prefix while detection reads, as the review of plan revision 115 asked,
  /// which read such a byte taken for one that is not there.
  Unavailable,
  /// Nowhere that the reads can tell: a limit refused the read of the tag's last byte, at the position of the input's
  /// read that it refused, where reading stopped, as the review of plan revision 115 asked.
  Limited(Refused),
}

/// Reads the header at `position` of `source`, a byte at a time, under `budget`, where `room` gives back optional
/// memory for a buffer that a read requires, and says whether a leading ID3v2 tag starts there, and where it ends.
/// The first byte that breaks the header's pattern ends the reads.
///
/// # Errors
///
/// The failure of a read of `source`.
pub(crate) async fn leading_id3v2<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  room: &mut dyn Room,
  position: u64,
) -> Result<LeadingId3v2, Failure> {
  let mut bytes = [0_u8; HEADER_LENGTH];
  for read in 0..HEADER_LENGTH {
    let (at, byte) = (
      position.saturating_add(widen(read)),
      bytes.get_mut(read..=read).unwrap_or_default(),
    );
    let stopped = match fill!(source, budget, room, at, byte)? {
      Filled::Complete => None,
      Filled::End(_) => Some(Filled::End(read)),
      Filled::Unavailable(_) => Some(Filled::Unavailable(read)),
      Filled::Limited(_, refused) => Some(Filled::Limited(read, refused)),
    };
    if let Some(filled) = stopped {
      return Ok(LeadingId3v2::Short(filled));
    }
    if !bytes.get(..=read).is_some_and(Id3v2Header::can_begin) {
      return Ok(LeadingId3v2::Absent);
    }
  }
  let found = Id3v2Header::read(&bytes).map(|header| Id3v2Extent {
    start: position,
    header,
  });
  Ok(found.map_or(LeadingId3v2::Absent, LeadingId3v2::Present))
}

/// Where the input of `source` ended, where a read at the end of the tag of `extent` gave nothing: a tag that ends
/// past the last position is cut short; a length that the source knows already settles it without a read where it
/// agrees with that read, since every byte before it is there, as one that ends before the tag's end does, while one
/// that a read found nothing within, which the input contradicted, settles nothing, as the review of plan revision
/// 115 asked; a delivered byte just before the end says that the input ends there; and otherwise the read of the
/// tag's last byte, under `budget`, where `room` gives back optional memory, tells, as a walk tells where the input
/// ended past a range that it skipped.
///
/// # Errors
///
/// The failure of a read of `source`.
pub(crate) async fn id3v2_ending<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  room: &mut dyn Room,
  extent: &Id3v2Extent,
) -> Result<Id3v2Ending, Failure> {
  let Some(end) = extent.end() else {
    return Ok(Id3v2Ending::Inside);
  };
  match source.known_length().map(|length| end.cmp(&length)) {
    Some(Ordering::Greater) => return Ok(Id3v2Ending::Inside),
    Some(Ordering::Equal) => return Ok(Id3v2Ending::Exactly),
    Some(Ordering::Less) | None => {}
  }
  if source.delivered_before(end) {
    return Ok(Id3v2Ending::Exactly);
  }
  let (last, mut byte) = (end.saturating_sub(1), [0_u8; 1]);
  Ok(match fill!(source, budget, room, last, &mut byte)? {
    Filled::Complete => Id3v2Ending::Exactly,
    Filled::End(_) => Id3v2Ending::Inside,
    Filled::Unavailable(_) => Id3v2Ending::Unavailable,
    Filled::Limited(_, refused) => Id3v2Ending::Limited(refused),
  })
}
