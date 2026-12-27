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

//! The helpers that hold a reader to its limits: the same result however the bytes come under every header allowance
//! and every number of work units, no fault that more of either hides, and nothing of a text that they cut.

use std::collections::BTreeSet;

use super::deliveries::{assemble, offered};
use crate::codecs::reading::Fields;
use crate::codecs::{Assembled, Framing};
use crate::{Limit, Limits};

/// How a header ended and what its bytes established.
pub(crate) type Run<Header> = (Assembled<Header, ()>, Header);

/// The runs of `bytes` of `format` under a header allowance of `held` bytes, as a packet of known length, as a packet
/// whose length comes with its last byte and as a stream, each of which must end alike whether the bytes before the
/// last come at once or one by one, the two runs of the pair (plan section 7.4, "Bound on repeated work"; the review of
/// revision 253 of plan Phase 4, task 9).
pub(crate) fn alike_under_limits<Header: Fields + std::fmt::Debug>(
  format: Header::Format,
  bytes: &[u8],
  held: usize,
) -> [[Run<Header>; 2]; 3] {
  let limits = storage::<Header>(held);
  let (start, last) = bytes.split_at(bytes.len().saturating_sub(1));
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  let known = (Framing::Packet, Some(bytes.len()));
  [known, (Framing::Packet, None), (Framing::Stream, None)].map(|(framing, length)| {
    let run = |pieces: &[&[u8]]| {
      let (ending, fields, _) = offered::<Header>(format, framing, length, pieces, &limits);
      (ending.unwrap(), fields)
    };
    let pair = [run(&[start, last]), run(&singles)];
    assert_eq!(pair[0].0, pair[1].0, "{framing:?} {length:?} {held}");
    pair
  })
}

/// Asserts that `bytes` of `format`, a well-formed text or description that states no length of its own, are read whole
/// under the work units that one reading of them costs, and that fewer leave what `nothing` tells, as a cut does,
/// however they come (the maintainer's review of revision 274 of plan Phase 4, task 10).
pub(crate) fn gives_nothing_under_less_work<Header: Fields + std::fmt::Debug>(
  format: Header::Format,
  bytes: &[u8],
  nothing: impl Fn(&Header) -> bool,
) {
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  let known = (Framing::Packet, Some(bytes.len()));
  for (framing, length) in [known, (Framing::Packet, None), (Framing::Stream, None)] {
    for pieces in [&[bytes][..], &singles] {
      let run = |limits: &Limits| offered::<Header>(format, framing, length, pieces, limits);
      let (whole, _, work) = run(&Limits::new());
      assert!(matches!(whole, Some(Assembled::Parsed(_))), "{framing:?} {length:?}");
      for units in 1..work {
        let (ending, fields, _) = run(&Limits::new().with_work_units(units));
        assert!(matches!(ending, Some(Assembled::Ended { .. })), "{units} {ending:?}");
        assert!(nothing(&fields), "{framing:?} {length:?} {units} {fields:?}");
      }
    }
  }
}

/// The limits whose header allowance holds `held` bytes of a stream of `Header`.
pub(crate) fn storage<Header: Fields>(held: usize) -> Limits {
  let allowance = u64::try_from(Header::CHARGE.checked_add(held).unwrap()).unwrap();
  Limits::new().with_header_bytes_per_stream(allowance)
}

/// Asserts that neither more header storage nor more work units hide a fault of `bytes` of `format`: a delivery that
/// ends malformed under one of the header allowances `held` and one of `work`, both in order, does so under each after
/// them, as a packet of known length, as one whose length comes last and as a stream, whether the bytes come at once or
/// one by one. Gives the most of these that ended malformed for one delivery (plan section 7.4, "Bound on repeated
/// work"; the review of revision 254 of plan Phase 4, task 9).
pub(crate) fn never_hidden<Header: Fields>(
  format: Header::Format,
  bytes: &[u8],
  held: &[usize],
  work: &[u64],
) -> usize {
  let (start, last) = bytes.split_at(bytes.len().saturating_sub(1));
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  let known = (Framing::Packet, Some(bytes.len()));
  let mut found = 0;
  for (framing, length) in [known, (Framing::Packet, None), (Framing::Stream, None)] {
    for pieces in [&[start, last][..], &singles] {
      let malformed = |&room: &usize, &units: &u64| {
        let limits = storage::<Header>(room).with_work_units(units);
        offered::<Header>(format, framing, length, pieces, &limits).0 == Some(Assembled::Malformed)
      };
      let rows: Vec<Vec<bool>> = held
        .iter()
        .map(|room| work.iter().map(|units| malformed(room, units)).collect())
        .collect();
      for (row, next) in rows.iter().zip(rows.iter().skip(1)) {
        let hidden = row.iter().zip(next).position(|(less, more)| *less && !more);
        assert_eq!(
          hidden,
          None,
          "{framing:?} {length:?} {} {held:?} {work:?} {rows:?}",
          pieces.len()
        );
      }
      for (row, room) in rows.iter().zip(held) {
        assert!(
          row.is_sorted(),
          "{framing:?} {length:?} {} {room} {work:?} {row:?}",
          pieces.len()
        );
      }
      found = rows.iter().flatten().filter(|&&malformed| malformed).count().max(found);
    }
  }
  found
}

/// Asserts that `bytes` of `format`, whose first `read` bytes show them malformed, end so with the same fields under
/// every header limit that holds those bytes and under the work units that they cost without one, however they come, a
/// packet whose length comes with its last byte and a stream among them, and, in a packet, at the header limit under
/// one that holds a byte less, a stream releasing the bytes that it finished; and that no more of the two limits
/// together hides the fault that less shows (plan section 7.4, "Bound on repeated work"; the reviews of revisions 253
/// and 254 of plan Phase 4, task 9). Gives the most work units that a delivery cost.
pub(crate) fn faulty_from<Header: Fields + std::fmt::Debug>(format: Header::Format, bytes: &[u8], read: usize) -> u64 {
  let whole = assemble::<Header>(format, Framing::Packet, bytes, &[bytes], &Limits::new());
  assert_eq!(whole.0, Assembled::Malformed, "{read}");
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  let (head, tail) = bytes.split_at(read);
  let (next, rest) = tail.split_at(1);
  let most = bytes.len();
  let known = (Framing::Packet, Some(most));
  let rooms = [
    read.saturating_sub(1),
    read,
    read.saturating_add(1),
    usize::midpoint(read, most),
    most,
  ];
  let mut costs = BTreeSet::new();
  let mut dearest = 0;
  for (framing, length) in [known, (Framing::Packet, None), (Framing::Stream, None)] {
    for pieces in [&[bytes][..], &[head, next, rest], &singles] {
      let run = |limits: &Limits| {
        let (ending, fields, _) = offered::<Header>(format, framing, length, pieces, limits);
        (ending.unwrap(), fields)
      };
      let (_, _, work) = offered::<Header>(format, framing, length, pieces, &Limits::new());
      dearest = dearest.max(work);
      let case = format!("{read} {framing:?} {length:?} {}", pieces.len());
      for held in rooms.into_iter().skip(1) {
        assert_eq!(run(&storage::<Header>(held)), whole, "{case} {held}");
      }
      for held in rooms {
        let (_, _, cost) = offered::<Header>(format, framing, length, pieces, &storage::<Header>(held));
        costs.extend([cost.saturating_sub(1), cost, cost.saturating_add(1)]);
      }
      assert_eq!(run(&Limits::new().with_work_units(work)), whole, "{case}");
      if framing == Framing::Stream {
        continue;
      }
      let ending = run(&storage::<Header>(read.saturating_sub(1))).0;
      assert!(
        matches!(&ending, Assembled::Ended { reason, .. } if reason.limit() == Some(&Limit::HeaderBytesPerStream)),
        "{case} {ending:?}"
      );
    }
  }
  let costs: Vec<u64> = costs.into_iter().collect();
  assert_ne!(never_hidden::<Header>(format, bytes, &rooms, &costs), 0, "{read}");
  dearest
}
