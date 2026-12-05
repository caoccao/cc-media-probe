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

//! The inputs of the eighth review of the proposal: the levels of the candidates that a probe's error lists, a `uuid`
//! box whose end passes the largest offset, the least size of an EBML child held in part, and a `DocType` that a null
//! octet ends.

use super::sixth_review::{box_header, matroska, probe, undetermined, uses};
use super::support::{LIMIT, entry};
use crate::{
  Check, Counter, Cut, Ending, Format, Hints, Input, Kind, Level, Outcome, Position, Source, State, Unchecked,
  classify, probe_source,
};

/// The `Segment`'s ID with a size of 0.
const SEGMENT: [u8; 5] = [0x18, 0x53, 0x80, 0x67, 0x80];

/// The ending that uses MP4 with Matroska in the state `state` ahead of it and QuickTime outranked.
fn mp4_beside_matroska(state: State, complete: bool) -> Ending {
  uses("MP4", &[("Matroska", state), ("QuickTime", State::Outranked)], complete)
}

/// The state that `check` gives over `bytes`, the whole input.
fn checked(check: Check, bytes: &[u8]) -> State {
  check.run(&Input::new(bytes, Cut::InputEnd), Position::default()).state
}

/// An EBML header of the `DocType` whose value is `document`, with a size of one byte each.
fn header(document: &[u8]) -> Vec<u8> {
  let size = u8::try_from(document.len().saturating_add(3)).unwrap() | 0x80;
  let length = u8::try_from(document.len()).unwrap() | 0x80;
  [&[0x1A, 0x45, 0xDF, 0xA3, size, 0x42, 0x82, length][..], document].concat()
}

#[test]
fn keeps_the_level_of_a_candidate_whose_check_a_cut_stopped() {
  // `RIFFmdatAVI ` ties AVI at `CERTAIN` with MP4 and QuickTime at `MEDIUM`; a `JUNK` chunk of 65,536 bytes takes the
  // `hdrl` list past the pinned prefix, as the media data box's end is. Each candidate keeps the level at which
  // detection matched it, in the rank in which the probe checked it, whatever stopped its check, as the maintainer
  // chose at the eighth review.
  let mut bytes = [&b"RIFFmdatAVI JUNK"[..], &65_536_u32.to_le_bytes()].concat();
  bytes.extend(vec![0; 65_536]);
  bytes.extend(
    [
      &b"LIST"[..],
      &12_u32.to_le_bytes(),
      b"hdrl",
      b"avih",
      &56_u32.to_le_bytes(),
    ]
    .concat(),
  );
  let error = |cause: Cut| Ending::NotDetermined {
    candidates: [
      ("AVI", Level::Certain),
      ("MP4", Level::Medium),
      ("QuickTime", Level::Medium),
    ]
    .iter()
    .map(|(name, level)| Unchecked {
      format: Format::Entry(entry(name)),
      level: *level,
      cause: Some(cause),
    })
    .collect(),
    reason: None,
  };
  let mut source = Source::new(&bytes, Kind::ForwardOnly, usize::MAX);
  assert_eq!(probe_source(&mut source, &Hints::default()), error(Cut::PinnedPrefix));
  for cut in [Cut::InputEnd, LIMIT] {
    assert_eq!(probe(&bytes[..65_556], cut), error(cut));
  }
}

#[test]
fn carries_the_levels_of_the_candidates_that_every_check_rejected() {
  // Each rejected candidate keeps the level at which detection matched it, which the error's candidates hold.
  let bytes = [box_header(16, b"mdat"), vec![0; 8], box_header(3, b"free")].concat();
  let Outcome::Ambiguous(found) = classify(&Input::new(&bytes, Cut::InputEnd), &Hints::default()) else {
    panic!("not ambiguous");
  };
  let levels: Vec<(Format, Level)> = found
    .iter()
    .map(|candidate| (Format::Entry(candidate.entry), candidate.level))
    .collect();
  assert_eq!(
    levels,
    [
      (Format::Entry(entry("MP4")), Level::Medium),
      (Format::Entry(entry("QuickTime")), Level::Medium)
    ]
  );
  assert_eq!(
    probe(&bytes, Cut::InputEnd),
    Ending::Unknown {
      hint: None,
      rejected: levels
    }
  );
}

#[test]
fn decides_a_uuid_box_end_before_its_usertype() {
  // A media data box of 1,024 bytes, then a `uuid` box whose `largesize` is `u64::MAX`: its end passes the largest
  // offset once its `largesize` is held, its `usertype` unread, and once the seven bytes held of it give a least value
  // that passes, so every allowance from 110 bytes gives the input's end, 111 bytes spent at most.
  let bytes = [
    box_header(1_024, b"mdat"),
    vec![0; 1_016],
    box_header(1, b"uuid"),
    u64::MAX.to_be_bytes().to_vec(),
    vec![0; 16],
  ]
  .concat();
  let limit = undetermined(Cut::Limit(Counter::BytesRead));
  let ended = undetermined(Cut::InputEnd);
  for (allowance, ending, spent) in [
    (103, &limit, 103),
    (109, &limit, 109),
    (110, &ended, 110),
    (111, &ended, 111),
    (127, &ended, 111),
    (usize::MAX, &ended, 111),
  ] {
    let mut source = Source::new(&bytes, Kind::Memory, allowance);
    assert_eq!(&probe_source(&mut source, &Hints::default()), ending, "{allowance}");
    assert_eq!(source.spent(), spent, "{allowance}");
  }
}

#[test]
fn rejects_a_child_whose_least_size_passes_the_header() {
  // The header's `Void` element after the `DocType` with a size of two bytes: the first, 0x6D, allows 11,520 bytes of
  // the 11,614 left, so Matroska waits; 0x6E allows no fewer than 11,776, and 0x3F, a size of three bytes, no fewer
  // than 2,031,616, so each rejects it whether the input ends there or the size's other bytes follow.
  let start = &matroska(&[])[..20];
  let cut = [start, &[0xEC, 0x6D]].concat();
  for ending in [Cut::InputEnd, LIMIT] {
    assert_eq!(
      probe(&cut, ending),
      mp4_beside_matroska(State::NotCheckable(Some(ending)), false)
    );
  }
  for size in [&[0x6E][..], &[0x6E, 0x00], &[0x3F], &[0x3F, 0x00, 0x00]] {
    let bytes = [start, &[0xEC], size].concat();
    for ending in [Cut::InputEnd, LIMIT] {
      assert_eq!(
        probe(&bytes, ending),
        mp4_beside_matroska(State::Rejected, true),
        "{size:02X?}"
      );
    }
  }
  let document = [0x42, 0x82, 0x88, b'm', b'a', b't', b'r', b'o', b's', b'k', b'a'];
  let magic = [0x1A, 0x45, 0xDF, 0xA3];
  // Four bytes left after the `DocType` hold no child whose ID's first byte gives four bytes, which leaves no size.
  let four = [&magic[..], &[0x8F], &document, &[0x10]].concat();
  assert_eq!(checked(Check::Matroska, &four), State::Rejected);
  let three = [&magic[..], &[0x8F], &document, &[0x20]].concat();
  assert_eq!(
    checked(Check::Matroska, &three),
    State::NotCheckable(Some(Cut::InputEnd))
  );
  // Before the `DocType` came, a child that its ID shows is not the `DocType` needs room for it after its least
  // extent, its ID and a size of one byte; one whose ID's first byte agrees with the `DocType`'s may be it.
  assert_eq!(
    checked(Check::Matroska, &[&magic[..], &[0x8C, 0xEC]].concat()),
    State::Rejected
  );
  assert_eq!(
    checked(Check::Matroska, &[&magic[..], &[0x8C, 0x42]].concat()),
    State::NotCheckable(Some(Cut::InputEnd))
  );
}

#[test]
fn rejects_an_avi_chunk_whose_least_size_passes_the_form() {
  // A form of 100 bytes, which ends at 108: a `JUNK` chunk whose size's first bytes give at least 65,535 bytes passes
  // its end, and one whose first byte gives 69, which leaves 19 bytes for the list, passes the list's room, while 68
  // waits for the rest of its size; a list chunk whose size's first byte gives 89 passes the form, while 88 waits.
  let form = |chunk: &[u8], size: &[u8]| [&b"RIFF"[..], &100_u32.to_le_bytes(), b"AVI ", chunk, size].concat();
  let waits = State::NotCheckable(Some(Cut::InputEnd));
  for (chunk, size, state) in [
    (&b"JUNK"[..], &[0xFF, 0xFF][..], State::Rejected),
    (b"JUNK", &[69], State::Rejected),
    (b"JUNK", &[68], waits),
    (b"LIST", &[89], State::Rejected),
    (b"LIST", &[88], waits),
  ] {
    assert_eq!(checked(Check::Avi, &form(chunk, size)), state, "{size:?}");
  }
}

#[test]
fn ends_a_document_type_at_its_first_null_octet() {
  // RFC 8794, section 13, has the bytes from the first null octet ignored, so "webm" followed by a null octet and any
  // byte is WebM, decided at the null octet; another byte after the name, or a null octet inside it, is not.
  let webm = Outcome::Identified {
    entry: entry("WebM"),
    level: Level::Certain,
  };
  let none = Hints::default();
  for document in [&b"webm"[..], b"webm\0", b"webm\0X", b"webm\0\0"] {
    assert_eq!(classify(&Input::new(&header(document), Cut::InputEnd), &none), webm);
  }
  for document in [&b"webmX"[..], b"web\0", b"\0webm"] {
    assert_eq!(
      classify(&Input::new(&header(document), Cut::InputEnd), &none),
      Outcome::Unknown
    );
  }
  let padded = header(b"webm\0\0\0\0");
  assert_eq!(classify(&Input::new(&padded[..13], Cut::InputEnd), &none), webm);
  assert_eq!(
    classify(&Input::new(&padded[..12], Cut::InputEnd), &none),
    Outcome::InsufficientData {
      needed: Some(13),
      reason: Some(crate::Reason::TruncatedInput)
    }
  );
  // A `DocType` whose size of two bytes is cut after its first, which gives at least 256: WebM decides at the byte
  // after its name, 15 bytes in, where the staged rule asked for the whole element, 266.
  let cut = [0x1A, 0x45, 0xDF, 0xA3, 0x41, 0x10, 0x42, 0x82, 0x41];
  assert_eq!(
    classify(&Input::new(&cut, Cut::InputEnd), &none),
    Outcome::InsufficientData {
      needed: Some(15),
      reason: Some(crate::Reason::TruncatedInput)
    }
  );
  // The check reads the `DocType` likewise.
  for document in [&b"matroska\0X"[..], b"matroska\0\0", b"matroska"] {
    let bytes = [header(document), SEGMENT.to_vec()].concat();
    assert_eq!(checked(Check::Matroska, &bytes), State::Validated, "{document:?}");
  }
  let other = [header(b"matroskaX"), SEGMENT.to_vec()].concat();
  assert_eq!(checked(Check::Matroska, &other), State::Rejected);
}
