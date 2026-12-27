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

//! The validation checks as the third review of plan Phase 3, task 18's fourth part read them: a structure that the
//! bytes held already give no room is decided before the bytes after them are asked for, through the public API too: a
//! `JUNK` chunk's ID whose first byte is held where the RIFF form leaves the header list no room after the chunk, a
//! box's header that a size field of 1 extends past the largest offset, and a field of an element at the root that
//! passes the largest offset, which holds the input's end, where a field that passes the end of the element that
//! encloses it still rejects the candidate.

use super::deciding::{HEADER_END, MAGIC, MATROSKA, Placed, matroska, mp4_after_rejected, truncated};
use super::endings::{LIMIT, first_boxes, held};
use super::probes::listed;
use crate::detect::checks::{Check, Position, State};
use crate::detect::held::Cut;
use crate::error::CheckState;
use crate::model::Confidence;
use crate::{ErrorKind, Format, Prober};

/// The state of `check` over `bytes` from the structure at `at` at the root, which `cut` ends.
pub(super) fn state_at(check: Check, bytes: &[u8], at: usize, cut: Cut) -> State {
  let mut store = held(&[], cut);
  store.hold(at, bytes);
  check.run(&store, Position { at, enclosing: None }).state
}

/// The EBML header whose size spells `oo`, then `Void` elements at the root, each as large as a size of eight bytes
/// allows, up to `target`: the parts of a placed source.
pub(super) fn root_voids(target: u64) -> Vec<(u64, Vec<u8>)> {
  let mut bytes = matroska(&MATROSKA);
  bytes.truncate(HEADER_END);
  let largest = (1_u64 << 56) - 2;
  let mut at = u64::try_from(HEADER_END).unwrap();
  let mut parts = vec![(0, bytes)];
  while at < target {
    let rest = target.saturating_sub(at);
    let mut step = rest.min(9 + largest);
    if rest.saturating_sub(step) < 9 && rest != step {
      step = step.saturating_sub(9);
    }
    let size = step.saturating_sub(9).to_be_bytes();
    parts.push((at, [&[0xEC, 0x01][..], &size[1..]].concat()));
    at = at.saturating_add(step);
  }
  parts
}

#[test]
fn rejects_a_junk_chunk_s_identifier_where_the_list_has_no_room_after_the_chunk() {
  // A form whose first chunk has `room` bytes of it left: a `JUNK` chunk needs 8 of them, its header, before the 20
  // that the list needs, so its first byte held rejects the candidate where fewer are left.
  let form = |room: u32, chunk: &[u8]| [&b"RIFF"[..], &(room + 4).to_le_bytes(), b"AVI ", chunk].concat();
  for cut in [Cut::InputEnd, LIMIT, Cut::PinnedPrefix] {
    let waiting = State::NotCheckable(Some(cut));
    for (room, chunk, state) in [
      (21, &b"J"[..], State::Rejected),
      (27, b"J", State::Rejected),
      (27, b"JUNK", State::Rejected),
      (28, b"J", waiting),
      (28, b"JUNK", waiting),
      (20, b"L", waiting),
      (20, b"LIST", waiting),
      (19, b"L", State::Rejected),
    ] {
      let state_now = Check::Avi
        .run(&held(&form(room, chunk), cut), Position::default())
        .state;
      assert_eq!(state_now, state, "{room} {chunk:?} {cut:?}");
    }
  }
  // The review's case through the public API: a `JUNK` chunk leaves 21 bytes of the form whose size spells `moov`,
  // and the input ends after the next chunk's first byte, `J`; 29 bytes leave a `JUNK` chunk room.
  let form_end = 8 + u64::from(u32::from_le_bytes(*b"moov"));
  for (room, avi) in [
    (21, (Format::Avi, Confidence::CERTAIN, CheckState::Rejected, None)),
    (29, truncated(Format::Avi, Confidence::CERTAIN)),
  ] {
    let at = form_end - room;
    let junk = u32::try_from(at - 20).unwrap();
    let source = Placed {
      length: at + 1,
      parts: vec![
        (0, [&b"RIFFmoovAVI JUNK"[..], &junk.to_le_bytes()].concat()),
        (at, b"J".to_vec()),
      ],
      failing: u64::MAX,
    };
    let error = Prober::new().probe_source(source).unwrap_err();
    let mut expected = mp4_after_rejected(Format::Avi);
    expected[0] = avi;
    assert_eq!(
      (error.kind().clone(), listed(&error)),
      (ErrorKind::UnsupportedFormat, expected),
      "{room}"
    );
  }
}

#[test]
fn ends_a_box_whose_extended_header_passes_the_largest_offset_before_its_type_is_asked_for() {
  // A box whose size field of 1 gives it a header of 16 bytes, `left` bytes before the largest offset: where fewer
  // than 16 are left, the header passes it, which holds the input's end whatever the type; 16 leave the header room,
  // so the check asks for the type's first byte, which a limit kept, since a `largesize` can still end the box past
  // the largest offset, where only a `uuid` type can reject it. A size field of 0 gives a header of 8 bytes, whose type
  // the check asks for whole.
  for (left, size, state, lacked) in [
    (12, 1, State::NotCheckable(Some(Cut::InputEnd)), None),
    (15, 1, State::NotCheckable(Some(Cut::InputEnd)), None),
    (16, 1, State::NotCheckable(Some(LIMIT)), Some((4, 5))),
    (7, 0, State::NotCheckable(Some(Cut::InputEnd)), None),
    (8, 0, State::NotCheckable(Some(LIMIT)), Some((4, 8))),
  ] {
    let near = usize::MAX - left;
    let mut store = held(&first_boxes(near), LIMIT);
    store.hold(near, &u32::to_be_bytes(size));
    let checked = Check::Iso.run(&store, Position::default());
    let lacked = lacked.map(|(from, to)| (near + from, near + to));
    assert_eq!((checked.state, checked.lacked), (state, lacked), "{left} {size}");
  }
  // The review's case through the public API: the size field of 1 lies 12 bytes before the largest offset of a
  // sparse source of `u64::MAX` bytes, whose reads stop after it and fail from there on.
  let at = u64::MAX - 12;
  let first = first_boxes(usize::try_from(at).unwrap());
  let source = Placed {
    length: u64::MAX,
    parts: vec![(0, first), (at, 1_u32.to_be_bytes().to_vec())],
    failing: at + 4,
  };
  let error = Prober::new().probe_source(source).unwrap_err();
  let candidates = vec![
    truncated(Format::Mp4, Confidence::MEDIUM),
    truncated(Format::QuickTime, Confidence::MEDIUM),
  ];
  let ending = (error.kind().clone(), error.offset(), listed(&error));
  assert_eq!(ending, (ErrorKind::FormatNotDetermined, Some(u64::MAX), candidates));
}

#[test]
fn ends_an_element_at_the_root_whose_field_passes_the_largest_offset() {
  // At the root, which no element encloses, a field that passes the largest offset holds the input's end: a `Void`
  // element's size of eight bytes 4 bytes before it, as the review read, or that starts at it, and a `Segment`'s; one
  // that fits asks for its bytes, which a limit kept.
  let truncated_now = State::NotCheckable(Some(Cut::InputEnd));
  let limited = State::NotCheckable(Some(LIMIT));
  for (left, element, state) in [
    (5, &[0xEC, 0x01][..], truncated_now),
    (1, &[0xEC], truncated_now),
    (9, &[0xEC, 0x01], limited),
    (8, &[0x18, 0x53, 0x80, 0x67, 0x01], truncated_now),
    (4, &[0x18, 0x53, 0x80, 0x67], truncated_now),
    (12, &[0x18, 0x53, 0x80, 0x67, 0x01], limited),
  ] {
    let at = usize::MAX - left;
    assert_eq!(
      state_at(Check::Matroska, element, at, LIMIT),
      state,
      "{left} {element:02X?}"
    );
  }
  // Inside the EBML header, a size field that passes the header's end still rejects the candidate.
  let header = [&MAGIC[..], &[0x8D], &MATROSKA, &[0xEC, 0x01]].concat();
  let state = Check::Matroska.run(&held(&header, LIMIT), Position::default()).state;
  assert_eq!(state, State::Rejected);
  // The review's case through the public API: `Void` elements at the root up to one whose size of eight bytes begins
  // 4 bytes before the largest offset of an input of `u64::MAX` bytes.
  let target = u64::MAX - 5;
  let mut parts = root_voids(target);
  parts.push((target, vec![0xEC, 0x01]));
  let source = Placed {
    length: u64::MAX,
    parts,
    failing: u64::MAX,
  };
  let error = Prober::new().probe_source(source).unwrap_err();
  let mut expected = mp4_after_rejected(Format::Matroska);
  expected[0] = truncated(Format::Matroska, Confidence::CERTAIN);
  assert_eq!(
    (error.kind().clone(), listed(&error)),
    (ErrorKind::UnsupportedFormat, expected)
  );
}
