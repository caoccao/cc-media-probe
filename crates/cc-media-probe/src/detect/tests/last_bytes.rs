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

//! The validation checks over the last bytes before the largest offset, as the fourth review of plan Phase 3, task
//! 18's fourth part read them, through the public API too: a chain of boxes that reaches them asks whether the input
//! ends there before it takes the next box's header as cut, and at the largest offset asks for the byte before it; the
//! shortest of the IDs that remain at the root bounds the bytes asked for, so that a `Void` element's ID is read where
//! the `Segment`'s would pass the largest offset; and a field that the input can still hold, and that can make a box
//! smaller than its header, is asked for and rejects the candidate, as the maintainer chose, even where the header
//! passes the largest offset. As its fifth review read them, a type is asked for only while it can still be `uuid`,
//! the only type that can still reject a box that ends past the largest offset, and the input that holds the byte
//! before the largest offset ends there, which gives where reading stopped whether or not the source states the
//! input's length.

use std::io;

use super::deciding::{Placed, mp4_after_rejected, truncated};
use super::endings::{LIMIT, box_header, first_boxes, held};
use super::extents::{root_voids, state_at};
use super::probes::{Listed, listed};
use crate::detect::checks::{Check, Position, State};
use crate::detect::held::{Cut, Held};
use crate::error::CheckState;
use crate::model::Confidence;
use crate::source::PositionalSource;
use crate::{ErrorKind, Format, Prober};

/// A caller's positional source of the bytes that a placed source gives, which does not state its length.
struct Unmeasured(Placed);

impl PositionalSource for Unmeasured {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    self.0.read_at(position, buffer)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(None)
  }
}

/// The state of the ISO check over `store`, and the bytes that it lacked.
fn iso(store: &Held) -> (State, Option<(usize, usize)>) {
  let checked = Check::Iso.run(store, Position::default());
  (checked.state, checked.lacked)
}

/// MP4 and QuickTime at `MEDIUM`, both in `state`.
fn both(state: CheckState) -> Vec<Listed> {
  vec![
    (Format::Mp4, Confidence::MEDIUM, state.clone(), None),
    (Format::QuickTime, Confidence::MEDIUM, state, None),
  ]
}

#[test]
fn asks_whether_the_input_ends_where_a_chain_reaches_the_last_bytes_before_the_largest_offset() {
  // The first box ends `left` bytes before the largest offset, of an input whose length is not known. Where the next
  // size field would pass the largest offset, the check asks for the byte at the chain's end alone, as it does where
  // the field fits; where a read gave nothing there, for the byte before, and the chain ends there once the input
  // holds it. At the largest offset, at which every input ends or before, it asks for the byte before at once. A byte
  // at the chain's end starts a box, whose header holds the input's end where its size field passes the largest offset.
  let limited = State::NotCheckable(Some(LIMIT));
  for left in [4, 3, 2, 1, 0] {
    let end = usize::MAX - left;
    let mut store = held(&first_boxes(end), LIMIT);
    if left > 0 {
      assert_eq!(iso(&store), (limited, Some((end, end + 1))), "{left}");
      let mut started = held(&first_boxes(end), LIMIT);
      started.hold(end, &[0]);
      let next = if left == 4 {
        (limited, Some((end + 1, end + 2)))
      } else {
        (State::NotCheckable(Some(Cut::InputEnd)), None)
      };
      assert_eq!(iso(&started), next, "{left}");
      store.bound_at(end);
    }
    assert_eq!(iso(&store), (limited, Some((end - 1, end))), "{left}");
    store.hold(end - 1, &[0]);
    assert_eq!(iso(&store).0, State::Validated, "{left}");
  }
  // The review's case through the public API: the chain ends 2 bytes before the largest offset, where the input ends,
  // and the source does not state its length.
  let end = usize::MAX - 2;
  let source = Unmeasured(Placed {
    length: u64::try_from(end).unwrap(),
    parts: vec![(0, first_boxes(end))],
    failing: u64::MAX,
  });
  let error = Prober::new().probe_source(source).unwrap_err();
  let mut used = both(CheckState::Validated);
  used[1].2 = CheckState::Outranked;
  assert_eq!(
    (error.kind().clone(), listed(&error)),
    (ErrorKind::UnsupportedFormat, used)
  );
}

#[test]
fn reads_the_byte_that_tells_the_elements_at_the_root_apart_where_the_longest_passes_the_largest_offset() {
  // At the root, a `Void` element's ID is 1 byte and the `Segment`'s 4: where the `Segment`'s would pass the largest
  // offset, the byte that tells them apart is asked for, and the ID that it leaves is judged whole. A `Void` element
  // of unknown size, which RFC 8794 forbids, rejects the candidate; one of size 0 leaves the next ID's first byte.
  let truncated_now = State::NotCheckable(Some(Cut::InputEnd));
  let limited = State::NotCheckable(Some(LIMIT));
  for (left, element, state) in [
    (3, &[][..], limited),
    (3, &[0xEC, 0xFF], State::Rejected),
    (3, &[0xEC, 0x80], limited),
    (3, &[0x18], truncated_now),
    (1, &[], limited),
    (0, &[], truncated_now),
  ] {
    let at = usize::MAX - left;
    assert_eq!(
      state_at(Check::Matroska, element, at, LIMIT),
      state,
      "{left} {element:02X?}"
    );
  }
  // The review's case through the public API: `Void` elements at the root up to one of unknown size 3 bytes before
  // the largest offset of an input of `u64::MAX` bytes.
  let target = u64::MAX - 3;
  let mut parts = root_voids(target);
  parts.push((target, vec![0xEC, 0xFF]));
  let source = Placed {
    length: u64::MAX,
    parts,
    failing: u64::MAX,
  };
  let error = Prober::new().probe_source(source).unwrap_err();
  assert_eq!(
    (error.kind().clone(), listed(&error)),
    (ErrorKind::UnsupportedFormat, mp4_after_rejected(Format::Matroska))
  );
}

#[test]
fn rejects_a_box_smaller_than_its_header_before_its_end_passes_the_largest_offset() {
  // A box `left` bytes before the largest offset whose header passes it: a `largesize` or a type that can still make
  // the box smaller than its header is asked for, as the maintainer chose, and rejects the candidate where it does,
  // each a byte at a time; a size that no header the bytes held allow can exceed holds the input's end.
  let user_type = |large: &[u8]| [box_header(1, b"uuid"), large.to_vec()].concat();
  let limited = State::NotCheckable(Some(LIMIT));
  let truncated_now = State::NotCheckable(Some(Cut::InputEnd));
  for (left, header, state, lacked) in [
    (24, user_type(&[]), limited, Some((8, 9))),
    (24, user_type(&[0]), limited, Some((9, 10))),
    (24, user_type(&[1]), truncated_now, None),
    (24, user_type(&20_u64.to_be_bytes()), State::Rejected, None),
    (24, user_type(&32_u64.to_be_bytes()), truncated_now, None),
    (16, user_type(&31_u64.to_be_bytes()), State::Rejected, None),
    (
      16,
      [box_header(1, b"mdat"), 20_u64.to_be_bytes().to_vec()].concat(),
      truncated_now,
      None,
    ),
    (10, box_header(16, b"uuid"), State::Rejected, None),
    (10, box_header(16, b"free"), truncated_now, None),
    (10, 16_u32.to_be_bytes().to_vec(), limited, Some((4, 5))),
    (10, 24_u32.to_be_bytes().to_vec(), truncated_now, None),
  ] {
    let near = usize::MAX - left;
    let mut store = held(&first_boxes(near), LIMIT);
    store.hold(near, &header);
    let lacked = lacked.map(|(from, to)| (near + from, near + to));
    assert_eq!(iso(&store), (state, lacked), "{left} {header:02X?}");
  }
  // Through the public API: a `uuid` box with a size field of 1, 24 bytes before the largest offset, whose `largesize`
  // the review read fail, ends the probe with the failure of that read, which could reject the box; 16 bytes before
  // it, a `largesize` of 20 rejects the box.
  for (left, large) in [(24, None), (16, Some(20_u64))] {
    let at = usize::MAX - left;
    let start = u64::try_from(at).unwrap();
    let mut header = box_header(1, b"uuid");
    if let Some(large) = large {
      header.extend(large.to_be_bytes());
    }
    let source = Placed {
      length: u64::MAX,
      parts: vec![(0, first_boxes(at)), (start, header)],
      failing: large.map_or(start + 8, |_| u64::MAX),
    };
    let error = Prober::new().probe_source(source).unwrap_err();
    let ending = (error.kind().clone(), error.offset(), listed(&error));
    let expected = if large.is_some() {
      (ErrorKind::UnknownFormat, None, both(CheckState::Rejected))
    } else {
      (ErrorKind::SourceFailed, Some(start + 8), Vec::new())
    };
    assert_eq!(ending, expected, "{left}");
  }
}

#[test]
fn asks_for_the_type_only_while_it_can_still_reject_a_box_that_ends_past_the_largest_offset() {
  // A box whose size ends it past the largest offset, which only a `uuid` type can still make smaller than its header:
  // the type is asked for a byte at a time, and the first byte that differs from `uuid`'s holds the input's end, as
  // the fifth review asked, which read the check ask for the other three after an `f`. After such a byte, a size field
  // of 1 asks for the `largesize`, which can still reject the box. A `largesize` held without the type decides where
  // every type decides alike: under 16 bytes it rejects the box, and from 32 it ends the box; between them, the type
  // is asked for a byte at a time where the box ends past the largest offset, and whole where it does not.
  let limited = State::NotCheckable(Some(LIMIT));
  let truncated_now = State::NotCheckable(Some(Cut::InputEnd));
  let compact = |name: &[u8]| [&16_u32.to_be_bytes()[..], name].concat();
  let large = 1_u32.to_be_bytes();
  for (left, header, large_size, state, lacked) in [
    (10, compact(b"f"), None, truncated_now, None),
    (10, compact(b"u"), None, limited, Some((5, 6))),
    (10, compact(b"uui"), None, limited, Some((7, 8))),
    (10, compact(b"uuif"), None, truncated_now, None),
    (24, [&large[..], b"f"].concat(), None, limited, Some((8, 9))),
    (24, large.to_vec(), Some(32_u64), truncated_now, None),
    (24, large.to_vec(), Some(15), State::Rejected, None),
    (16, large.to_vec(), Some(20), limited, Some((4, 5))),
    (24, large.to_vec(), Some(20), limited, Some((4, 8))),
  ] {
    let near = usize::MAX - left;
    let mut store = held(&first_boxes(near), LIMIT);
    store.hold(near, &header);
    if let Some(size) = large_size {
      store.hold(near + 8, &size.to_be_bytes());
    }
    let lacked = lacked.map(|(from, to)| (near + from, near + to));
    assert_eq!(iso(&store), (state, lacked), "{left} {header:02X?} {large_size:?}");
  }
  // The review's case through the public API: a size of 16 and an `f`, 10 bytes before the largest offset, whose
  // reads fail after it, leave MP4 and QuickTime cut by the input's end, where a `u` ends the probe with the failure
  // of the read after it, which could reject the box.
  let at = usize::MAX - 10;
  let start = u64::try_from(at).unwrap();
  for (name, failed) in [(b"f", false), (b"u", true)] {
    let source = Placed {
      length: u64::MAX,
      parts: vec![(0, first_boxes(at)), (start, compact(name))],
      failing: start + 5,
    };
    let error = Prober::new().probe_source(source).unwrap_err();
    let ending = (error.kind().clone(), error.offset(), listed(&error));
    let expected = if failed {
      (ErrorKind::SourceFailed, Some(start + 5), Vec::new())
    } else {
      let cut = [Format::Mp4, Format::QuickTime].map(|format| truncated(format, Confidence::MEDIUM));
      (ErrorKind::FormatNotDetermined, Some(u64::MAX), cut.to_vec())
    };
    assert_eq!(ending, expected, "{name:02X?}");
  }
}

#[test]
fn gives_the_largest_offset_as_where_reading_stopped_once_the_byte_before_it_is_held() {
  // Every input ends at the largest offset or before, so one that holds the byte before it ends there: the store
  // gives it as the input's end, where a read bounded the input nowhere before it, whether or not the source states
  // the input's length, as the fifth review asked, which read a box at the last 4 bytes give it only where it does.
  let mut store = held(&first_boxes(usize::MAX - 4), LIMIT);
  assert_eq!((store.stop(Cut::InputEnd), store.reason(usize::MAX)), (None, LIMIT));
  store.hold(usize::MAX - 4, &24_u32.to_be_bytes());
  assert_eq!(
    (store.stop(Cut::InputEnd), store.reason(usize::MAX)),
    (Some(u64::MAX), Cut::InputEnd)
  );
  store.bound_at(usize::MAX - 2);
  assert_eq!(store.stop(Cut::InputEnd), Some(u64::MAX - 2));
  // The review's case through the public API: a size of 24 at the last 4 bytes of an input of `u64::MAX` bytes.
  let placed = || Placed {
    length: u64::MAX,
    parts: vec![
      (0, first_boxes(usize::MAX - 4)),
      (u64::MAX - 4, 24_u32.to_be_bytes().to_vec()),
    ],
    failing: u64::MAX,
  };
  let cut = [Format::Mp4, Format::QuickTime].map(|format| truncated(format, Confidence::MEDIUM));
  let expected = (ErrorKind::FormatNotDetermined, Some(u64::MAX), cut.to_vec());
  for error in [
    Prober::new().probe_source(placed()).unwrap_err(),
    Prober::new().probe_source(Unmeasured(placed())).unwrap_err(),
  ] {
    assert_eq!((error.kind().clone(), error.offset(), listed(&error)), expected);
  }
}
