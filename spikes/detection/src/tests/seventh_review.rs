/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The inputs of the seventh review of the proposal: the AVI check's main header and the room that the RIFF form
//! leaves, a movie box whose end passes the largest offset, a `uuid` box's `usertype` under a limit, the EBML IDs that
//! RFC 8794 forbids, the `Segment`'s element header, and the check and the rule that resume inside an EBML header.

use super::sixth_review::{box_header, matroska, probe, undetermined, uses};
use super::support::{LIMIT, entry};
use crate::{
  Check, Counter, Cut, Enclosing, Ending, Hints, Input, Kind, Level, Outcome, Position, Source, State, detect,
  probe_source,
};

/// The RIFF form whose size spells `moov`, which ties AVI with MP4 and QuickTime.
const RIFF: &[u8] = b"RIFFmoovAVI ";
/// The `Segment`'s ID.
const SEGMENT: [u8; 4] = [0x18, 0x53, 0x80, 0x67];

/// The ending that uses MP4 with `first` in the state `state` ahead of it and QuickTime outranked.
fn mp4_beside(first: &str, state: State, complete: bool) -> Ending {
  uses("MP4", &[(first, state), ("QuickTime", State::Outranked)], complete)
}

/// The state that `check` gives over `bytes`, the whole input.
fn checked(check: Check, bytes: &[u8]) -> State {
  check.run(&Input::new(bytes, Cut::InputEnd), Position::default()).state
}

#[test]
fn reads_the_main_header_chunk_whole() {
  let list = [&b"LIST"[..], &12_u32.to_le_bytes(), b"hdrl", b"avih"].concat();
  // The input ends after `avih`, or inside its size: AVI is not checkable, and MP4 is used.
  for size in [&[][..], &[56, 0, 0]] {
    let bytes = [RIFF, &list, size].concat();
    for cut in [Cut::InputEnd, LIMIT] {
      assert_eq!(
        probe(&bytes, cut),
        mp4_beside("AVI", State::NotCheckable(Some(cut)), false)
      );
    }
  }
  let whole = [RIFF, &list, &[56, 0, 0, 0]].concat();
  let outranked = [("MP4", State::Outranked), ("QuickTime", State::Outranked)];
  assert_eq!(probe(&whole, Cut::InputEnd), uses("AVI", &outranked, true));
}

#[test]
fn rejects_a_form_without_room_for_the_header_list() {
  // The form ends 1,987,014,517 bytes in; a `JUNK` chunk that leaves fewer than 20 bytes, the list's header, type and
  // `avih` header, leaves no room for it, and so does one whose pad byte leaves 19 of 20.
  let form_end: u32 = 1_987_014_517;
  let junk = |left: u32| [RIFF, b"JUNK", &(form_end - 20 - left).to_le_bytes()].concat();
  for left in [1, 19, 20] {
    assert_eq!(
      probe(&junk(left), Cut::InputEnd),
      mp4_beside("AVI", State::Rejected, true)
    );
  }
  let waiting = State::NotCheckable(Some(Cut::InputEnd));
  assert_eq!(probe(&junk(21), Cut::InputEnd), mp4_beside("AVI", waiting, false));
  // A form too small for the list rejects AVI before its first chunk is read.
  let form = |size: u32| [&b"RIFF"[..], &size.to_le_bytes(), b"AVI "].concat();
  assert_eq!(checked(Check::Avi, &form(23)), State::Rejected);
  assert_eq!(checked(Check::Avi, &form(24)), waiting);
}

#[test]
fn computes_a_movie_box_end_before_it_validates() {
  let media = box_header(8, b"mdat");
  for name in [&b"moov"[..], b"moof"] {
    let past = [media.clone(), box_header(1, name), u64::MAX.to_be_bytes().to_vec()].concat();
    for cut in [Cut::InputEnd, LIMIT] {
      assert_eq!(probe(&past, cut), undetermined(Cut::InputEnd));
    }
    let large = [media.clone(), box_header(1, name), 16_u64.to_be_bytes().to_vec()].concat();
    assert_eq!(
      probe(&large, Cut::InputEnd),
      uses("MP4", &[("QuickTime", State::Outranked)], true)
    );
  }
}

#[test]
fn reads_a_uuid_box_usertype_whatever_its_size_field_says() {
  // A media data box of 1,024 bytes, then a last `uuid` box of 24 bytes, its size stated or extending to the end: the
  // check reads its whole header, 24 bytes beside detection's 95, either way.
  let none = Hints::default();
  let used = uses("MP4", &[("QuickTime", State::Outranked)], true);
  let limit = undetermined(Cut::Limit(Counter::BytesRead));
  for size in [24, 0] {
    let bytes = [
      box_header(1_024, b"mdat"),
      vec![0; 1_016],
      box_header(size, b"uuid"),
      vec![0; 16],
    ]
    .concat();
    for (allowance, ending) in [(103, limit.clone()), (118, limit.clone()), (119, used.clone())] {
      let mut source = Source::new(&bytes, Kind::Memory, allowance);
      assert_eq!(probe_source(&mut source, &none), ending, "{size} {allowance}");
      assert_eq!(source.spent(), allowance.min(119));
    }
  }
}

#[test]
fn rejects_the_element_identifiers_that_rfc_8794_forbids() {
  // The reserved ID 0xFF in place of the `Void` element inside the header rejects Matroska, and MP4 is used.
  let mut reserved = matroska(&[&SEGMENT[..], &[0x80]].concat());
  reserved[20] = 0xFF;
  assert_eq!(
    probe(&reserved, Cut::InputEnd),
    mp4_beside("Matroska", State::Rejected, true)
  );
  // A child whose ID has all of its bits after the marker set, or that a shorter encoding holds, rejects it; 0x80,
  // which RFC 9559 made legal, and the ends of each length's range do not.
  let header = |identifier: &[u8]| {
    let size = u8::try_from(identifier.len() + 12).unwrap() | 0x80;
    let document = [0x42, 0x82, 0x88, b'm', b'a', b't', b'r', b'o', b's', b'k', b'a'];
    [
      &[0x1A, 0x45, 0xDF, 0xA3, size][..],
      &document,
      identifier,
      &[0x80],
      &SEGMENT,
      &[0x80],
    ]
    .concat()
  };
  for identifier in [
    &[0xFF][..],
    &[0x7F, 0xFF],
    &[0x3F, 0xFF, 0xFF],
    &[0x1F, 0xFF, 0xFF, 0xFF],
    &[0x40, 0x00],
    &[0x40, 0x01],
    &[0x40, 0x7E],
    &[0x20, 0x3F, 0xFE],
    &[0x10, 0x1F, 0xFF, 0xFE],
  ] {
    assert_eq!(
      checked(Check::Matroska, &header(identifier)),
      State::Rejected,
      "{identifier:02X?}"
    );
  }
  for identifier in [
    &[0x80][..],
    &[0xFE],
    &[0x40, 0x7F],
    &[0x7F, 0xFE],
    &[0x20, 0x3F, 0xFF],
    &[0x3F, 0xFF, 0xFE],
    &[0x10, 0x1F, 0xFF, 0xFF],
    &[0x1F, 0xFF, 0xFF, 0xFE],
  ] {
    assert_eq!(
      checked(Check::Matroska, &header(identifier)),
      State::Validated,
      "{identifier:02X?}"
    );
  }
}

#[test]
fn validates_at_the_segment_element_header_whole() {
  // The input's end or a limit after the `Segment`'s ID, or inside its size, leaves Matroska not checkable.
  for size in [&[][..], &[0x01, 0xFF]] {
    let bytes = matroska(&[&SEGMENT[..], size].concat());
    for cut in [Cut::InputEnd, LIMIT] {
      assert_eq!(
        probe(&bytes, cut),
        mp4_beside("Matroska", State::NotCheckable(Some(cut)), false)
      );
    }
  }
  // Its size held whole validates it, a known size or an unknown one of any length.
  let outranked = [("MP4", State::Outranked), ("QuickTime", State::Outranked)];
  for size in [&[0x81][..], &[0xFF], &[0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]] {
    let bytes = matroska(&[&SEGMENT[..], size].concat());
    assert_eq!(probe(&bytes, Cut::InputEnd), uses("Matroska", &outranked, true));
  }
  // A size longer than eight bytes rejects it.
  let long = matroska(&[&SEGMENT[..], &[0x00]].concat());
  assert_eq!(
    probe(&long, Cut::InputEnd),
    mp4_beside("Matroska", State::Rejected, true)
  );
}

#[test]
fn rejects_a_header_without_room_for_its_next_element() {
  let magic = [0x1A, 0x45, 0xDF, 0xA3];
  let document = [0x42, 0x82, 0x88, b'm', b'a', b't', b'r', b'o', b's', b'k', b'a'];
  // Eight bytes left before the `DocType` came hold no "matroska" element, but may hold a "webm" one.
  let version = [&magic[..], &[0x8C, 0x42, 0x86, 0x81, 0x01]].concat();
  assert_eq!(checked(Check::Matroska, &version), State::Rejected);
  assert_eq!(checked(Check::WebM, &version), State::NotCheckable(Some(Cut::InputEnd)));
  // One byte left after it holds no element; two may.
  assert_eq!(
    checked(Check::Matroska, &[&magic[..], &[0x8C], &document].concat()),
    State::Rejected
  );
  assert_eq!(
    checked(Check::Matroska, &[&magic[..], &[0x8D], &document].concat()),
    State::NotCheckable(Some(Cut::InputEnd))
  );
}

/// The EBML header whose size spells `oo`, with the child 0x6F76 and the `DocType` "matroska", filled with 5,808
/// `Void` elements, all empty but the last, which holds a byte, followed by `after`.
fn many_children(after: &[u8]) -> Vec<u8> {
  let mut bytes = matroska(&[]);
  bytes.truncate(20);
  for _ in 0..5_807 {
    bytes.extend([0xEC, 0x80]);
  }
  bytes.extend([0xEC, 0x81, 0x00]);
  assert_eq!(bytes.len(), 11_637);
  bytes.extend(after);
  bytes
}

#[test]
fn resumes_the_check_at_the_child_where_it_stopped() {
  // The check stops at the child that the bytes held cut, with the header's end and its `DocType` found, and resumes
  // there.
  let bytes = many_children(&[&SEGMENT[..], &[0x80]].concat());
  let stopped = Check::Matroska.run(&Input::new(&bytes[..1_001], LIMIT), Position::default());
  assert_eq!(stopped.state, State::NotCheckable(Some(LIMIT)));
  assert_eq!(
    stopped.position(),
    Position {
      at: 1_000,
      enclosing: Some(Enclosing {
        end: 11_637,
        found: true
      })
    }
  );
  let resumed = Check::Matroska.run(&Input::new(&bytes, Cut::InputEnd), stopped.position());
  assert_eq!(resumed.state, State::Validated);
  // A forward-only source delivers each child as the check asks for it, in 11,549 reads: the check visits each child
  // about three times, its ID and its size each read apart, 17,379 visits in all, where the staged check parsed
  // 33,766,120 children again from the first.
  let outranked = [("MP4", State::Outranked), ("QuickTime", State::Outranked)];
  let mut source = Source::new(&bytes, Kind::ForwardOnly, usize::MAX);
  assert_eq!(
    probe_source(&mut source, &Hints::default()),
    uses("Matroska", &outranked, true)
  );
  assert_eq!((source.reads().len(), source.progress().visits()), (11_549, 17_379));
}

#[test]
fn resumes_detection_walk_of_the_ebml_header() {
  // Empty children before the `DocType`, from a forward-only source that delivers each as the rules ask for it: the
  // walks of Matroska's rule and WebM's resume, so their visits grow by six for each child, three for each walk, where
  // the staged walk took 78 milliseconds over 2,000 children, 286 over 4,000 and 1,133 over 8,000.
  let visits = |children: usize| {
    let size = children * 2 + 11;
    let mut bytes = vec![
      0x1A,
      0x45,
      0xDF,
      0xA3,
      0x40 | u8::try_from(size >> 8).unwrap(),
      u8::try_from(size & 0xFF).unwrap(),
    ];
    for _ in 0..children {
      bytes.extend([0xEC, 0x80]);
    }
    bytes.extend([0x42, 0x82, 0x88]);
    bytes.extend(b"matroska");
    let mut source = Source::new(&bytes, Kind::ForwardOnly, usize::MAX);
    let identified = Outcome::Identified {
      entry: entry("Matroska"),
      level: Level::Certain,
    };
    assert_eq!(detect(&mut source, &Hints::default()), identified);
    source.progress().visits()
  };
  assert_eq!((visits(2_000), visits(4_000), visits(8_000)), (11_845, 23_845, 47_845));
}
