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

//! The validation checks of `docs/design/detection.md` section 10 over a prefix of each class, as the spike's sixth,
//! seventh and eighth reviews read them: AVI and Matroska where their detection ties with MP4 and QuickTime, the
//! filler that they skip, the structures at which they validate, the IDs and sizes that reject, a size field held in
//! part judged by its least value, a second of a child that the EBML header holds at most once, which the maintainer
//! chose at G3.6 to reject, and box headers that cannot hold their fields.

use super::endings::{Ended, LIMIT, Seen, box_header, held, medium, mp4_used, probe, rejected, undetermined};
use crate::Format;
use crate::detect::checks::{Check, Position, State};
use crate::detect::held::Cut;
use crate::detect::inventory::INVENTORY;
use crate::detect::level::Level;
use crate::model::SupportLevel;

/// The RIFF form whose size spells `moov`, which ties AVI with MP4 and QuickTime.
const RIFF: &[u8] = b"RIFFmoovAVI ";
/// The `Segment`'s ID.
const SEGMENT: [u8; 4] = [0x18, 0x53, 0x80, 0x67];
/// The `DocType` "matroska" as an element.
const MATROSKA: [u8; 11] = [0x42, 0x82, 0x88, b'm', b'a', b't', b'r', b'o', b's', b'k', b'a'];
/// The EBML header's magic.
const MAGIC: [u8; 4] = [0x1A, 0x45, 0xDF, 0xA3];

/// The state that `check` gives over `bytes`, the whole input.
fn checked(check: Check, bytes: &[u8]) -> State {
  check.run(&held(bytes, Cut::InputEnd), Position::default()).state
}

/// The ending that uses MP4 with `first` in `state` ahead of it, at `level`, and QuickTime outranked.
fn mp4_beside(first: Format, level: Level, state: State) -> Ended {
  let listed = vec![
    (first, level, state),
    medium(Format::Mp4, State::Validated),
    medium(Format::QuickTime, State::Outranked),
  ];
  Ended::Uses(Format::Mp4, listed)
}

/// The ending that uses `format` at `CERTAIN`, MP4 and QuickTime outranked.
fn used_ahead(format: Format) -> Ended {
  let listed: Vec<Seen> = vec![
    (format.clone(), Level::Certain, State::Validated),
    medium(Format::Mp4, State::Outranked),
    medium(Format::QuickTime, State::Outranked),
  ];
  Ended::Uses(format, listed)
}

/// The `hdrl` list of `size` and type `kind`, with the header of the `avih` chunk.
fn list(size: u32, kind: &[u8]) -> Vec<u8> {
  [&b"LIST"[..], &size.to_le_bytes(), kind, b"avih", &56_u32.to_le_bytes()].concat()
}

/// An EBML header whose size spells `oo`, as the movie box's type does after the magic, with a child, the `DocType`
/// "matroska" and a `Void` element that fill it, followed by `after`.
fn matroska(after: &[u8]) -> Vec<u8> {
  // The size, 0x6D6F, leaves 11,631 bytes; the child 0x6F76, whose ID is the type's last bytes, is empty.
  let mut bytes = [&MAGIC[..], b"moov", &[0x80], &MATROSKA, &[0xEC, 0x6D, 0x5E]].concat();
  bytes.resize(11_637, 0);
  bytes.extend(after);
  bytes
}

#[test]
fn gives_every_probed_entry_a_check() {
  for entry in &INVENTORY {
    let probed = entry.format.support() == Some(SupportLevel::Probed);
    assert_eq!(probed, Check::of(&entry.format).is_some(), "{}", entry.format);
  }
}

#[test]
fn checks_avi_where_its_detection_ties_with_mp4() {
  // The input ends before the `hdrl` list: AVI is not checkable, and MP4 validates at the movie box that its size spells.
  for cut in [Cut::InputEnd, LIMIT] {
    let ended = probe(RIFF, cut);
    assert_eq!(
      ended,
      mp4_beside(Format::Avi, Level::Certain, State::NotCheckable(Some(cut)))
    );
  }
  assert_eq!(
    probe(&[RIFF, &list(12, b"hdrl")].concat(), Cut::InputEnd),
    used_ahead(Format::Avi)
  );
  // `JUNK` chunks before the list are skipped, an odd one with its pad byte.
  let junk = [
    RIFF,
    b"JUNK",
    &3_u32.to_le_bytes(),
    &[0; 4],
    b"JUNK",
    &0_u32.to_le_bytes(),
    &list(12, b"hdrl"),
  ]
  .concat();
  assert_eq!(probe(&junk, Cut::InputEnd), used_ahead(Format::Avi));
  // Another list, a list too small for the main header's chunk, and another chunk, which its first byte shows, reject
  // AVI, and MP4 is used.
  for bytes in [
    [RIFF, &list(12, b"INFO")].concat(),
    [RIFF, &list(11, b"hdrl")].concat(),
    [RIFF, b"i"].concat(),
  ] {
    let ended = probe(&bytes, Cut::InputEnd);
    assert_eq!(ended, mp4_beside(Format::Avi, Level::Certain, State::Rejected));
  }
  // The list, or a `JUNK` chunk before it, must lie inside the RIFF size, which must leave room for the list.
  let form = |size: u32, chunks: &[u8]| [&b"RIFF"[..], &size.to_le_bytes(), b"AVI ", chunks].concat();
  assert_eq!(checked(Check::Avi, &form(24, &list(12, b"hdrl"))), State::Validated);
  assert_eq!(checked(Check::Avi, &form(23, &list(12, b"hdrl"))), State::Rejected);
  let junk = [&b"JUNK"[..], &8_u32.to_le_bytes()].concat();
  assert_eq!(checked(Check::Avi, &form(12, &junk)), State::Rejected);
  assert_eq!(checked(Check::Avi, &form(23, &[])), State::Rejected);
  assert_eq!(
    checked(Check::Avi, &form(24, &[])),
    State::NotCheckable(Some(Cut::InputEnd))
  );
}

#[test]
fn reads_the_main_header_chunk_whole() {
  let header = [&b"LIST"[..], &12_u32.to_le_bytes(), b"hdrl", b"avih"].concat();
  for size in [&[][..], &[56, 0, 0]] {
    for cut in [Cut::InputEnd, LIMIT] {
      let ended = probe(&[RIFF, &header, size].concat(), cut);
      assert_eq!(
        ended,
        mp4_beside(Format::Avi, Level::Certain, State::NotCheckable(Some(cut)))
      );
    }
  }
  assert_eq!(
    probe(&[RIFF, &header, &[56, 0, 0, 0]].concat(), Cut::InputEnd),
    used_ahead(Format::Avi)
  );
}

#[test]
fn rejects_a_chunk_that_leaves_the_form_no_room_for_the_header_list() {
  // The form ends 1,987,014,517 bytes in; a `JUNK` chunk that leaves fewer than 20 bytes, the list's header, type and
  // `avih` header, leaves no room for it, and so does one whose pad byte leaves 19 of 20.
  let form_end: u32 = 1_987_014_517;
  let junk = |left: u32| [RIFF, b"JUNK", &(form_end - 20 - left).to_le_bytes()].concat();
  for left in [1, 19, 20] {
    assert_eq!(
      probe(&junk(left), Cut::InputEnd),
      mp4_beside(Format::Avi, Level::Certain, State::Rejected)
    );
  }
  let waiting = State::NotCheckable(Some(Cut::InputEnd));
  assert_eq!(
    probe(&junk(21), Cut::InputEnd),
    mp4_beside(Format::Avi, Level::Certain, waiting)
  );
  // A form of 100 bytes, which ends at 108: a size whose first bytes already pass the form, or a `JUNK` chunk's the
  // list's room, rejects AVI, where the bytes lacked taken as zeros wait.
  let form = |chunk: &[u8], size: &[u8]| [&b"RIFF"[..], &100_u32.to_le_bytes(), b"AVI ", chunk, size].concat();
  for (chunk, size, state) in [
    (&b"JUNK"[..], &[0xFF, 0xFF][..], State::Rejected),
    (b"JUNK", &[69], State::Rejected),
    (b"JUNK", &[68], waiting),
    (b"LIST", &[89], State::Rejected),
    (b"LIST", &[88], waiting),
  ] {
    assert_eq!(checked(Check::Avi, &form(chunk, size)), state, "{size:?}");
  }
}

#[test]
fn checks_matroska_where_its_detection_ties_with_mp4() {
  let segment = [&SEGMENT[..], &[0x80]].concat();
  assert_eq!(probe(&matroska(&segment), Cut::InputEnd), used_ahead(Format::Matroska));
  // A `Void` element at the root, before the `Segment`, is skipped.
  let voided = matroska(&[&[0xEC, 0x82, 0, 0][..], &segment].concat());
  assert_eq!(probe(&voided, Cut::InputEnd), used_ahead(Format::Matroska));
  // The input's end or a limit after the header leaves Matroska not checkable, and MP4 is used.
  for cut in [Cut::InputEnd, LIMIT] {
    let state = State::NotCheckable(Some(cut));
    assert_eq!(
      probe(&matroska(&[]), cut),
      mp4_beside(Format::Matroska, Level::Certain, state)
    );
  }
  // Another element at the root, and a `Void` element of unknown size, reject Matroska from their first byte.
  for after in [&[0x1F][..], &[0xEC, 0xFF]] {
    let ended = probe(&matroska(after), LIMIT);
    assert_eq!(ended, mp4_beside(Format::Matroska, Level::Certain, State::Rejected));
  }
  // The reserved ID 0xFF in place of the `Void` element inside the header rejects it too.
  let mut reserved = matroska(&segment);
  reserved[20] = 0xFF;
  let ended = probe(&reserved, Cut::InputEnd);
  assert_eq!(ended, mp4_beside(Format::Matroska, Level::Certain, State::Rejected));
  // A child that passes the header's end, and a header without a `DocType`, reject Matroska; WebM wants another.
  let header = |size: u8, children: &[u8]| [&MAGIC[..], &[size], children, &segment].concat();
  assert_eq!(checked(Check::Matroska, &header(0x8B, &MATROSKA)), State::Validated);
  assert_eq!(checked(Check::Matroska, &header(0x8A, &MATROSKA)), State::Rejected);
  assert_eq!(
    checked(Check::Matroska, &header(0x83, &[0x42, 0x86, 0x80])),
    State::Rejected
  );
  assert_eq!(checked(Check::WebM, &header(0x8B, &MATROSKA)), State::Rejected);
}

#[test]
fn validates_at_the_segment_element_header_whole() {
  // The input's end or a limit after the `Segment`'s ID, or inside its size, leaves Matroska not checkable.
  for size in [&[][..], &[0x01, 0xFF]] {
    let bytes = matroska(&[&SEGMENT[..], size].concat());
    for cut in [Cut::InputEnd, LIMIT] {
      let state = State::NotCheckable(Some(cut));
      assert_eq!(probe(&bytes, cut), mp4_beside(Format::Matroska, Level::Certain, state));
    }
  }
  // Its size held whole validates it, a known size or an unknown one of any length; one longer than eight bytes
  // rejects it.
  for size in [&[0x81][..], &[0xFF], &[0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]] {
    let bytes = matroska(&[&SEGMENT[..], size].concat());
    assert_eq!(probe(&bytes, Cut::InputEnd), used_ahead(Format::Matroska));
  }
  let long = matroska(&[&SEGMENT[..], &[0x00]].concat());
  assert_eq!(
    probe(&long, Cut::InputEnd),
    mp4_beside(Format::Matroska, Level::Certain, State::Rejected)
  );
}

#[test]
fn rejects_the_element_identifiers_that_rfc_8794_forbids() {
  // A child whose ID has all of its bits after the marker set, or that a shorter encoding holds, rejects Matroska;
  // 0x80, which RFC 9559, section 4.2, made legal, and the ends of each length's range do not.
  let header = |identifier: &[u8]| {
    let size = u8::try_from(identifier.len() + 12).unwrap() | 0x80;
    [&MAGIC[..], &[size], &MATROSKA, identifier, &[0x80], &SEGMENT, &[0x80]].concat()
  };
  let forbidden: [&[u8]; 9] = [
    &[0xFF],
    &[0x7F, 0xFF],
    &[0x3F, 0xFF, 0xFF],
    &[0x1F, 0xFF, 0xFF, 0xFF],
    &[0x40, 0x00],
    &[0x40, 0x01],
    &[0x40, 0x7E],
    &[0x20, 0x3F, 0xFE],
    &[0x10, 0x1F, 0xFF, 0xFE],
  ];
  for identifier in forbidden {
    assert_eq!(
      checked(Check::Matroska, &header(identifier)),
      State::Rejected,
      "{identifier:02X?}"
    );
  }
  let allowed: [&[u8]; 8] = [
    &[0x80],
    &[0xFE],
    &[0x40, 0x7F],
    &[0x7F, 0xFE],
    &[0x20, 0x3F, 0xFF],
    &[0x3F, 0xFF, 0xFE],
    &[0x10, 0x1F, 0xFF, 0xFF],
    &[0x1F, 0xFF, 0xFF, 0xFE],
  ];
  for identifier in allowed {
    assert_eq!(
      checked(Check::Matroska, &header(identifier)),
      State::Validated,
      "{identifier:02X?}"
    );
  }
}

#[test]
fn rejects_a_header_without_room_for_its_next_element() {
  // Eight bytes left before the `DocType` came hold no "matroska" element, but may hold a "webm" one.
  let version = [&MAGIC[..], &[0x8C, 0x42, 0x86, 0x81, 0x01]].concat();
  assert_eq!(checked(Check::Matroska, &version), State::Rejected);
  assert_eq!(checked(Check::WebM, &version), State::NotCheckable(Some(Cut::InputEnd)));
  // One byte left after it holds no element; two may.
  assert_eq!(
    checked(Check::Matroska, &[&MAGIC[..], &[0x8C], &MATROSKA].concat()),
    State::Rejected
  );
  let two = [&MAGIC[..], &[0x8D], &MATROSKA].concat();
  assert_eq!(checked(Check::Matroska, &two), State::NotCheckable(Some(Cut::InputEnd)));
  // Four bytes left after the `DocType` hold no child whose ID's first byte gives four bytes, which leaves no size.
  let four = [&MAGIC[..], &[0x8F], &MATROSKA, &[0x10]].concat();
  assert_eq!(checked(Check::Matroska, &four), State::Rejected);
  let three = [&MAGIC[..], &[0x8F], &MATROSKA, &[0x20]].concat();
  assert_eq!(
    checked(Check::Matroska, &three),
    State::NotCheckable(Some(Cut::InputEnd))
  );
  // Before the `DocType` came, a child that its ID shows is not the `DocType` needs room for it after its least extent;
  // one whose ID's first byte agrees with the `DocType`'s may be it.
  assert_eq!(
    checked(Check::Matroska, &[&MAGIC[..], &[0x8C, 0xEC]].concat()),
    State::Rejected
  );
  let agreeing = [&MAGIC[..], &[0x8C, 0x42]].concat();
  assert_eq!(
    checked(Check::Matroska, &agreeing),
    State::NotCheckable(Some(Cut::InputEnd))
  );
}

#[test]
fn rejects_a_child_whose_least_size_passes_the_header() {
  // The header's `Void` element after the `DocType` with a size of two bytes: its first, 0x6D, allows 11,520 bytes of
  // the 11,614 left, so Matroska waits; 0x6E allows no fewer than 11,776, and 0x3F, a size of three bytes, no fewer
  // than 2,031,616, so each rejects it whether the input ends there or the size's other bytes follow.
  let start = &matroska(&[])[..20];
  for cut in [Cut::InputEnd, LIMIT] {
    let state = State::NotCheckable(Some(cut));
    assert_eq!(
      probe(&[start, &[0xEC, 0x6D]].concat(), cut),
      mp4_beside(Format::Matroska, Level::Certain, state)
    );
  }
  for size in [&[0x6E][..], &[0x6E, 0x00], &[0x3F], &[0x3F, 0x00, 0x00]] {
    for cut in [Cut::InputEnd, LIMIT] {
      let ended = probe(&[start, &[0xEC], size].concat(), cut);
      assert_eq!(
        ended,
        mp4_beside(Format::Matroska, Level::Certain, State::Rejected),
        "{size:02X?}"
      );
    }
  }
}

#[test]
fn ends_a_document_type_at_its_first_null_octet() {
  // RFC 8794, section 13, has the bytes from the first null octet ignored, in the check as in detection.
  let header = |document: &[u8]| {
    let size = u8::try_from(document.len() + 3).unwrap() | 0x80;
    let length = u8::try_from(document.len()).unwrap() | 0x80;
    [&MAGIC[..], &[size, 0x42, 0x82, length], document, &SEGMENT, &[0x80]].concat()
  };
  for document in [&b"matroska\0X"[..], b"matroska\0\0", b"matroska"] {
    assert_eq!(
      checked(Check::Matroska, &header(document)),
      State::Validated,
      "{document:?}"
    );
  }
  assert_eq!(checked(Check::Matroska, &header(b"matroskaX")), State::Rejected);
}

#[test]
fn resumes_at_the_child_of_the_header_where_it_stopped() {
  // The header whose size spells `oo`, filled with 5,808 `Void` elements: the check stops at the child that the
  // bytes held cut, with the header's end and its `DocType` found, and resumes there.
  let mut bytes = matroska(&[]);
  bytes.truncate(20);
  for _ in 0..5_807 {
    bytes.extend([0xEC, 0x80]);
  }
  bytes.extend([0xEC, 0x81, 0x00]);
  bytes.extend([&SEGMENT[..], &[0x80]].concat());
  let stopped = Check::Matroska.run(&held(&bytes[..1_001], LIMIT), Position::default());
  assert_eq!(stopped.state, State::NotCheckable(Some(LIMIT)));
  let position = stopped.position();
  assert_eq!(position.at, 1_000);
  assert_eq!(
    position.enclosing.map(|enclosing| (enclosing.end, enclosing.found)),
    Some((11_637, true))
  );
  let resumed = Check::Matroska.run(&held(&bytes, Cut::InputEnd), position);
  assert_eq!(resumed.state, State::Validated);
}

#[test]
fn rejects_a_second_of_each_child_that_the_header_holds_at_most_once() {
  // G3.6: `EBMLVersion`, `EBMLReadVersion`, `EBMLMaxIDLength`, `EBMLMaxSizeLength`, `DocTypeVersion` and
  // `DocTypeReadVersion`, each of one byte, once beside the `DocType` and then twice; a `Void` element may recur.
  let header = |children: &[u8]| {
    let size = u8::try_from(MATROSKA.len() + children.len()).unwrap() | 0x80;
    [&MAGIC[..], &[size], &MATROSKA, children, &SEGMENT, &[0x80]].concat()
  };
  for identifier in [
    [0x42, 0x86],
    [0x42, 0xF7],
    [0x42, 0xF2],
    [0x42, 0xF3],
    [0x42, 0x87],
    [0x42, 0x85],
  ] {
    let child = [&identifier[..], &[0x81, 0x01]].concat();
    assert_eq!(checked(Check::Matroska, &header(&child)), State::Validated);
    let twice = [&child[..], &[0xEC, 0x80], &child].concat();
    assert_eq!(checked(Check::Matroska, &header(&twice)), State::Rejected);
  }
  assert_eq!(
    checked(Check::Matroska, &header(&[0xEC, 0x80, 0xEC, 0x80])),
    State::Validated
  );
  // The check that stops between the two keeps the first, and rejects the second when it resumes.
  let bytes = header(&[0x42, 0x86, 0x81, 0x01, 0x42, 0x86, 0x81, 0x01]);
  let stopped = Check::Matroska.run(&held(&bytes[..21], LIMIT), Position::default());
  assert_eq!(stopped.state, State::NotCheckable(Some(LIMIT)));
  let resumed = Check::Matroska.run(&held(&bytes, Cut::InputEnd), stopped.position());
  assert_eq!(resumed.state, State::Rejected);
}

#[test]
fn rejects_a_box_whose_header_cannot_hold_its_fields() {
  // A `largesize` of `u64::MAX` ends the first box at the largest offset, at which every input ends or before: where
  // the input ends before it, the next header holds the input's end; where a limit kept the bytes after those held,
  // the byte before the largest offset, which shows whether the input ends there, is asked for.
  let large = [box_header(1, b"mdat"), u64::MAX.to_be_bytes().to_vec()].concat();
  for cut in [Cut::InputEnd, LIMIT] {
    assert_eq!(probe(&large, cut), undetermined(cut));
  }
  // A `uuid` box holds its 16-byte `usertype`: 24 bytes at least, or 32 with a `largesize`.
  let media = box_header(8, b"mdat");
  for size in [8, 23] {
    assert_eq!(
      probe(&[media.clone(), box_header(size, b"uuid")].concat(), Cut::InputEnd),
      rejected()
    );
  }
  let user_type = vec![0; 16];
  let small = [media.clone(), box_header(24, b"uuid"), user_type.clone()].concat();
  assert_eq!(probe(&small, Cut::InputEnd), mp4_used());
  for (size, ending) in [(31_u64, rejected()), (32, mp4_used())] {
    let large = [
      media.clone(),
      box_header(1, b"uuid"),
      size.to_be_bytes().to_vec(),
      user_type.clone(),
    ]
    .concat();
    assert_eq!(probe(&large, Cut::InputEnd), ending);
  }
  // A `uuid` box that extends to the end of the file holds its `usertype` there.
  let to_end = [media.clone(), box_header(0, b"uuid")].concat();
  assert_eq!(probe(&to_end, Cut::InputEnd), undetermined(Cut::InputEnd));
  assert_eq!(probe(&[to_end, user_type].concat(), Cut::InputEnd), mp4_used());
  // A size field of 3 rejects its box before the type is read, whatever kept the type; three bytes of it decide nothing.
  let three = [media, vec![0, 0, 0, 3]].concat();
  for cut in [Cut::InputEnd, LIMIT, Cut::PinnedPrefix] {
    assert_eq!(probe(&three, cut), rejected());
  }
  assert_eq!(probe(&three[..11], Cut::InputEnd), undetermined(Cut::InputEnd));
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
    assert_eq!(probe(&large, Cut::InputEnd), mp4_used());
  }
}

#[test]
fn stops_and_resumes_the_iso_check_at_the_box_whose_header_it_lacks() {
  let chained = [
    box_header(16, b"mdat"),
    vec![0; 8],
    box_header(8, b"free"),
    box_header(100, b"moof"),
  ]
  .concat();
  let stopped = Check::Iso.run(&held(&chained[..20], LIMIT), Position::default());
  assert_eq!(stopped.state, State::NotCheckable(Some(LIMIT)));
  assert_eq!((stopped.at, stopped.lacked), (16, Some((20, 24))));
  assert_eq!(
    Check::Iso.run(&held(&chained, LIMIT), stopped.position()).state,
    State::Validated
  );
}
