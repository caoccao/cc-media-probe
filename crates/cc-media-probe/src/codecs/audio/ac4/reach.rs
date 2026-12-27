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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.6 and E.7, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 and
//! E.4a: the lengths that the decoder specific information can still take as its fields read show them, of which a
//! packet's known length must be one, and whose most the bytes that it holds must not exceed, malformed at the field
//! that shows it, before the fields that would take those bytes (plan section 7.4; the reviews of plan Phase 4, task
//! 5, part 5d). In `ac4_dsi_v1()` each field that states more bytes makes them due against the packet's end once
//! `n_presentations` is read, so the box takes only the lengths that its fields can reach exactly: a header of 12, 14
//! or 30 bytes, and presentations whose `pres_bytes` takes 2 to 256 bytes with their head or, with `add_pres_bytes`,
//! 259 to 65,794. In TS 103 190-1's `ac4_dsi()` the box's end only cuts a presentation, which states no size, so the
//! box takes every length from the fewest bytes that `n_presentations` makes due to the most that its presentations
//! take. A known end that cuts `n_presentations` contradicts none of the fields before it.

use super::constants::{
  ADDITIONAL_PRESENTATION_BYTES_BITS, EXTENDED_PRESENTATION_BYTES, HEADER_FORMS, PART_ONE_PRESENTATION_BITS,
  PRESENTATION_HEAD_BYTES, PROGRAM_IDENTIFIER_DUE_BITS,
};
use super::most;
use crate::codecs::reading::{Record, Stop};
use crate::details::ac4::constants::{
  BIT_RATE_INFORMATION_BITS, BITSTREAM_VERSION_BITS, DSI_VERSION_BITS, FRAME_RATE_INDEX_BITS, PRESENTATION_COUNT_BITS,
  PROGRAM_UNIQUE_IDENTIFIER_BITS,
};
use crate::utilities::widen;
use std::ops::RangeInclusive;

/// The lengths of a range in bytes, from its fewest to its most.
#[derive(Clone, Copy)]
struct Span {
  least: u64,
  most: u64,
}

impl Span {
  /// Whether `length` is a length of this range and one of `other` together.
  fn sums(self, other: Span, length: u64) -> bool {
    (self.least.saturating_add(other.least)..=self.most.saturating_add(other.most)).contains(&length)
  }
}

/// The lengths in bytes that a record can take: two ranges, the second starting past the first's start by no more than
/// one length beyond its own span, so that the lengths of any count of records are two ranges too (`times`); a single
/// range is both.
#[derive(Clone, Copy)]
pub(super) struct Lengths {
  first: Span,
  second: Span,
}

impl Lengths {
  /// Every length from `least` to `most`.
  pub(super) fn range(least: u64, most: u64) -> Lengths {
    let span = Span { least, most };
    Lengths {
      first: span,
      second: span,
    }
  }

  /// The lengths of a presentation of `ac4_dsi_v1()` whose fields take `least` bytes at least: its version and a
  /// `pres_bytes` below 255 that holds them, or its version and `pres_bytes` of 255 with `add_pres_bytes`, and the
  /// size that they state (TS 103 190-2 section E.6).
  pub(super) fn presentation(least: u64) -> Lengths {
    let head = widen(PRESENTATION_HEAD_BYTES);
    let extended = u64::from(EXTENDED_PRESENTATION_BYTES);
    let additional = u64::from(ADDITIONAL_PRESENTATION_BYTES_BITS.div_ceil(u8::BITS));
    Lengths {
      first: Span {
        least: head.saturating_add(least),
        most: head.saturating_add(extended).saturating_sub(1),
      },
      second: Span {
        least: head.saturating_add(additional).saturating_add(extended),
        most: widen(most::presentation_bytes()),
      },
    }
  }

  /// The lengths of a presentation of TS 103 190-1's `ac4_dsi()`, which the box's end may cut: from the bytes that
  /// `n_presentations` makes due for it to its most (TS 103 190-1 section E.4a.1).
  pub(super) fn part_one() -> Lengths {
    let least = u64::from(PART_ONE_PRESENTATION_BITS.div_ceil(u8::BITS));
    Lengths::range(least, widen(most::part_one_bytes()))
  }

  /// The lengths of `count` records: all of the first range, or one or more of the second with the rest of the first.
  /// Each record more of the second range moves the fewest on by as much as the second starts past the first, which
  /// the span of that record's lengths covers, so the lengths with one or more of the second leave no gap.
  fn times(self, count: u64) -> Lengths {
    let Some(fewer) = count.checked_sub(1) else {
      return Lengths::range(0, 0);
    };
    Lengths {
      first: Span {
        least: self.first.least.saturating_mul(count),
        most: self.first.most.saturating_mul(count),
      },
      second: Span {
        least: self.first.least.saturating_mul(fewer).saturating_add(self.second.least),
        most: self.second.most.saturating_mul(count),
      },
    }
  }

  /// Whether `length` is a length of these and one of `other` together.
  fn sums(self, other: Lengths, length: u64) -> bool {
    [self.first, self.second].into_iter().any(|span| {
      [other.first, other.second]
        .into_iter()
        .any(|with| span.sums(with, length))
    })
  }

  /// The most length.
  fn most(self) -> u64 {
    self.first.most.max(self.second.most)
  }
}

/// What the fields read state of the program identifier of `ac4_dsi_v1()`: whether the bitstream version reads it,
/// whether `b_program_id` is set, and whether `b_uuid` is, each none until read.
#[derive(Clone, Copy, Default)]
pub(super) struct Program {
  pub(super) read: Option<bool>,
  pub(super) identified: Option<bool>,
  pub(super) unique: Option<bool>,
}

impl Program {
  /// The lengths in bytes of the header of `ac4_dsi_v1()` that the fields read leave, each through `ac4_bitrate_dsi()`
  /// and its byte alignment: without the program identifier, with `b_program_id` clear, with `short_program_id` and a
  /// clear `b_uuid`, and with `program_uuid` too (TS 103 190-2 sections E.6 and E.7); none for each that they rule out.
  pub(super) fn lengths(self) -> [Option<u64>; HEADER_FORMS] {
    let clear = 1;
    let short = PROGRAM_IDENTIFIER_DUE_BITS.saturating_add(clear);
    let unique = short.saturating_add(PROGRAM_UNIQUE_IDENTIFIER_BITS);
    [
      (false, None, None, 0),
      (true, Some(false), None, clear),
      (true, Some(true), Some(false), short),
      (true, Some(true), Some(true), unique),
    ]
    .map(|(read, identified, unique_identifier, width)| {
      let agrees = self.read.is_none_or(|known| known == read)
        && agrees(self.identified, identified)
        && agrees(self.unique, unique_identifier);
      let bits = lead_bits()
        .saturating_add(width)
        .saturating_add(BIT_RATE_INFORMATION_BITS);
      agrees.then(|| u64::from(bits.div_ceil(u8::BITS)))
    })
  }
}

/// Whether a flag of the program identifier, where the fields read state it, is that of a form of the header that
/// reads it.
fn agrees(known: Option<bool>, form: Option<bool>) -> bool {
  known.is_none_or(|known| Some(known) == form)
}

/// The bits of the header through `n_presentations`, which both versions read (TS 103 190-2 section E.6; TS 103 190-1
/// section E.4), 24.
pub(super) fn lead_bits() -> u32 {
  DSI_VERSION_BITS
    .saturating_add(BITSTREAM_VERSION_BITS)
    .saturating_add(1)
    .saturating_add(FRAME_RATE_INDEX_BITS)
    .saturating_add(PRESENTATION_COUNT_BITS)
}

/// A packet's known length and the bytes that it holds at least, from a place in the box; none of a stream, which
/// keeps every field before its end (plan section 7.4).
#[derive(Clone, Copy)]
pub(super) struct Held {
  room: Option<u64>,
  least: Option<u64>,
}

impl Held {
  /// The packet of `record` from its next byte.
  pub(super) fn of(record: &Record<'_>) -> Held {
    Held {
      room: record.packet_room().map(widen),
      least: record.packet_least().map(widen),
    }
  }

  /// The packet as the fields before `n_presentations` see it: a known end before its `end` bytes cuts
  /// `n_presentations`, which contradicts none of them.
  pub(super) fn before(self, end: u64) -> Held {
    if self.room.is_some_and(|room| room < end) {
      Held {
        room: None,
        least: None,
      }
    } else {
      self
    }
  }

  /// Malformed where the box from here, a header of one of the lengths `header`, a record of the lengths `current`,
  /// and `later` records more of the lengths `each`, can take no length that the packet's known length is, or the
  /// most of them falls short of the bytes that it holds.
  pub(super) fn settle(
    self,
    header: &[Option<u64>],
    current: Lengths,
    later: RangeInclusive<u32>,
    each: Lengths,
  ) -> Result<(), Stop> {
    let headers = header.iter().flatten().copied();
    let fits = if let Some(room) = self.room {
      headers.into_iter().any(|length| {
        room.checked_sub(length).is_some_and(|rest| {
          later
            .clone()
            .any(|count| current.sums(each.times(u64::from(count)), rest))
        })
      })
    } else {
      let most = headers
        .max()
        .unwrap_or_default()
        .saturating_add(current.most())
        .saturating_add(each.most().saturating_mul(u64::from(*later.end())));
      self.least.is_none_or(|least| least <= most)
    };
    if fits { Ok(()) } else { Err(Stop::Malformed) }
  }
}
