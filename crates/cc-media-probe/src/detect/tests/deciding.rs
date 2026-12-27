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

//! The validation checks as the review of plan Phase 3, task 18's fourth part read them: a check asks the source for no
//! byte past the first that decides it, so that a read that fails after that byte leaves what the byte decided, through
//! the public API and over a forward-only source, a box's end past the largest offset decided before its type among
//! them; the pad byte of an odd chunk inside the RIFF size; a second `DocType`; and an Element ID that a shorter
//! encoding holds whatever its bytes lacked. Then the cases of its second review: where reading stopped, which an
//! error whose candidates' checks could not finish gives for the strongest of their causes; a list's size held in part
//! judged by its least value that the list's least size allows; and a box's size, and an element's at the root, held
//! in part, which already end it past the largest offset.

use std::io::{self, Cursor, Read};

use super::endings::{Ended, LIMIT, box_header, first_boxes, held, medium, probe};
use super::probes::{Listed, listed};
use crate::completeness::{Reason, ReasonKind};
use crate::detect::bits::least_little_endian_reaching;
use crate::detect::checks::{Check, Position, State};
use crate::detect::classify::{Hints, classify};
use crate::detect::held::{Cut, Held};
use crate::detect::level::Level;
use crate::detect::procedure::{Ending, Procedure};
use crate::detect::reading::{checked, read_rules};
use crate::error::CheckState;
use crate::input::{Budget, Forward, Refusal, Refused, Window, poll_once};
use crate::model::Confidence;
use crate::source::PositionalSource;
use crate::{ErrorKind, Format, Limits, Prober};

/// The EBML header's magic.
pub(super) const MAGIC: [u8; 4] = [0x1A, 0x45, 0xDF, 0xA3];
/// The `DocType` "matroska" as an element.
pub(super) const MATROSKA: [u8; 11] = [0x42, 0x82, 0x88, b'm', b'a', b't', b'r', b'o', b's', b'k', b'a'];
/// The end of an EBML header whose size spells `oo`, as a movie box's type does after the magic: 11,631 bytes of data
/// after its 6 bytes of ID and size.
pub(super) const HEADER_END: usize = 11_637;

/// A forward-only input that gives its bytes, as many as each read asks for, and then fails where it would end.
pub(super) struct Failing(pub(super) Vec<u8>, pub(super) usize);

impl Read for Failing {
  fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
    let rest = &self.0[self.1..];
    if rest.is_empty() {
      return Err(io::Error::other("unplugged"));
    }
    let count = buffer.len().min(rest.len());
    buffer[..count].copy_from_slice(&rest[..count]);
    self.1 = self.1.saturating_add(count);
    Ok(count)
  }
}

/// How a probe of `bytes` through a forward-only source that fails after them ends: its kind and its candidates.
pub(super) fn through_failing(bytes: Vec<u8>) -> (ErrorKind, Vec<Listed>) {
  let error = Prober::new().probe_stream(Failing(bytes, 0)).unwrap_err();
  (error.kind().clone(), listed(&error))
}

/// The state that `check` gives over a forward-only source of `bytes` that fails after them, once detection read.
fn checked_through_failing(bytes: Vec<u8>, check: Check) -> State {
  let mut source = Window::new(Forward(Failing(bytes, 0)));
  let mut budget = Budget::new(&Limits::new());
  let mut held = Held::new(Some(65_536));
  poll_once(read_rules(&mut source, &mut budget, &mut held))
    .unwrap()
    .unwrap();
  let state = poll_once(checked(&mut source, &mut budget, &mut held, check)).unwrap();
  held.release(&mut budget);
  state.unwrap()
}

/// The listing that uses MP4, with `first` rejected at `CERTAIN` ahead of it and QuickTime outranked.
pub(super) fn mp4_after_rejected(first: Format) -> Vec<Listed> {
  vec![
    (first, Confidence::CERTAIN, CheckState::Rejected, None),
    (Format::Mp4, Confidence::MEDIUM, CheckState::Validated, None),
    (Format::QuickTime, Confidence::MEDIUM, CheckState::Outranked, None),
  ]
}

/// The ending that uses MP4, with `first` rejected at `CERTAIN` ahead of it and QuickTime outranked.
fn mp4_after(first: Format) -> Ended {
  let listed = vec![
    (first, Level::Certain, State::Rejected),
    medium(Format::Mp4, State::Validated),
    medium(Format::QuickTime, State::Outranked),
  ];
  Ended::Uses(Format::Mp4, listed)
}

/// The EBML header whose size spells `oo` with `children` after its first, empty child, filled to its end by a `Void`
/// element, then the header of a `Segment`.
pub(super) fn matroska(children: &[u8]) -> Vec<u8> {
  let mut bytes = [&MAGIC[..], b"moov", &[0x80], children].concat();
  let filler = HEADER_END.saturating_sub(bytes.len()).saturating_sub(3);
  bytes.push(0xEC);
  bytes.extend((u16::try_from(filler).unwrap() | 0x4000).to_be_bytes());
  bytes.resize(HEADER_END, 0);
  bytes.extend([0x18, 0x53, 0x80, 0x67, 0x80]);
  bytes
}

/// A caller's positional source of `length` bytes, zeros but where each of its parts places its bytes, whose reads
/// stop short at `failing` and fail from it on.
pub(super) struct Placed {
  pub(super) length: u64,
  pub(super) parts: Vec<(u64, Vec<u8>)>,
  pub(super) failing: u64,
}

impl PositionalSource for Placed {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    if position >= self.failing {
      return Err(io::Error::other("unplugged"));
    }
    let count = buffer
      .len()
      .min(usize::try_from(self.length.saturating_sub(position)).unwrap_or(usize::MAX))
      .min(usize::try_from(self.failing.saturating_sub(position)).unwrap_or(usize::MAX));
    buffer[..count].fill(0);
    for (start, bytes) in &self.parts {
      for (byte, offset) in bytes.iter().zip(*start..) {
        if let Some(at) = offset.checked_sub(position).and_then(|at| usize::try_from(at).ok())
          && at < count
        {
          buffer[at] = *byte;
        }
      }
    }
    Ok(count)
  }

  fn length(&mut self) -> io::Result<Option<u64>> {
    Ok(Some(self.length))
  }
}

/// `format` at `confidence`, not checkable for the input's end.
pub(super) fn truncated(format: Format, confidence: Confidence) -> Listed {
  let cause = Reason::of_kind(ReasonKind::TruncatedInput);
  (format, confidence, CheckState::NotCheckable, Some(cause))
}

/// The state of the Matroska check over `bytes`, which `cut` ends.
fn matroska_state(bytes: &[u8], cut: Cut) -> State {
  Check::Matroska.run(&held(bytes, cut), Position::default()).state
}

#[test]
fn keeps_what_a_byte_decided_where_the_read_after_it_fails() {
  // A box's size field of 3 rejects MP4 and QuickTime before its type is asked for.
  let iso = [box_header(16, b"mdat"), vec![0; 8], 3_u32.to_be_bytes().to_vec()].concat();
  let rejected = vec![
    (Format::Mp4, Confidence::MEDIUM, CheckState::Rejected, None),
    (Format::QuickTime, Confidence::MEDIUM, CheckState::Rejected, None),
  ];
  assert_eq!(through_failing(iso), (ErrorKind::UnknownFormat, rejected));
  // A chunk's ID whose first byte is neither `JUNK`'s nor `LIST`'s rejects AVI, and MP4 is used.
  let unsupported = (ErrorKind::UnsupportedFormat, mp4_after_rejected(Format::Avi));
  assert_eq!(through_failing(b"RIFFmoovAVI X".to_vec()), unsupported);
  // An element at the root that its second byte shows is no `Segment`, and a child of the header whose ID's first
  // two bytes leave only IDs that a shorter encoding holds, reject Matroska, and MP4 is used.
  let mut root = matroska(&MATROSKA);
  root.truncate(HEADER_END);
  root.extend([0x18, 0x00]);
  let child = [&MAGIC[..], b"moov", &[0x80], &MATROSKA, &[0x20, 0x00]].concat();
  for bytes in [root, child] {
    let unsupported = (ErrorKind::UnsupportedFormat, mp4_after_rejected(Format::Matroska));
    assert_eq!(through_failing(bytes), unsupported);
  }
}

#[test]
fn judges_each_byte_of_a_size_as_it_comes_where_the_read_after_it_fails() {
  // A RIFF form of 24 bytes whose list's size begins 0xFF, at least 255 bytes, which the form cannot hold.
  let form = [&b"RIFF"[..], &24_u32.to_le_bytes(), b"AVI LIST", &[0xFF]].concat();
  assert_eq!(checked_through_failing(form, Check::Avi), State::Rejected);
  // A header of 16 bytes whose `Void` child has a size of three bytes, `20 FF`, at least 65,280 bytes.
  let header = [&MAGIC[..], &[0x90], &MATROSKA, &[0xEC, 0x20, 0xFF]].concat();
  assert_eq!(checked_through_failing(header, Check::Matroska), State::Rejected);
}

#[test]
fn keeps_the_pad_byte_of_an_odd_chunk_inside_the_riff_size() {
  // The review's case: the form's size spells `moov`, and the list's data of 1,987,014,497 bytes end at its end.
  let tied = [
    &b"RIFFmoovAVI LIST"[..],
    &1_987_014_497_u32.to_le_bytes(),
    b"hdrlavih",
    &56_u32.to_le_bytes(),
  ]
  .concat();
  assert_eq!(probe(&tied, Cut::InputEnd), mp4_after(Format::Avi));
  // A list of 13 bytes needs 34 bytes of the form, its pad byte included.
  let list = [
    &b"LIST"[..],
    &13_u32.to_le_bytes(),
    b"hdrlavih",
    &56_u32.to_le_bytes(),
    &[0, 0],
  ]
  .concat();
  let form = |size: u32| [&b"RIFF"[..], &size.to_le_bytes(), b"AVI ", &list].concat();
  let check = |bytes: &[u8]| Check::Avi.run(&held(bytes, Cut::InputEnd), Position::default()).state;
  assert_eq!(check(&form(26)), State::Validated);
  assert_eq!(check(&form(25)), State::Rejected);
  // A `JUNK` chunk's size whose first byte, 3, is all that is held: the pad byte of that least size takes it past the
  // room that the list needs, 23 bytes from its data, where a size of 2, or a room of 24, still leaves the list room.
  let junk = |size: u32, first: u8| [&b"RIFF"[..], &size.to_le_bytes(), b"AVI JUNK", &[first]].concat();
  let limited = State::NotCheckable(Some(LIMIT));
  for (size, first, state) in [(35, 3, State::Rejected), (35, 2, limited), (36, 3, limited)] {
    let state_now = Check::Avi
      .run(&held(&junk(size, first), LIMIT), Position::default())
      .state;
    assert_eq!(state_now, state, "{size} {first}");
  }
}

#[test]
fn rejects_a_second_document_type() {
  let once = matroska(&MATROSKA);
  assert_eq!(matroska_state(&once, Cut::InputEnd), State::Validated);
  let twice = matroska(&[MATROSKA, MATROSKA].concat());
  assert_eq!(matroska_state(&twice, Cut::InputEnd), State::Rejected);
  assert_eq!(probe(&twice, Cut::InputEnd), mp4_after(Format::Matroska));
}

#[test]
fn rejects_an_identifier_that_a_shorter_encoding_holds_whatever_its_bytes_lacked() {
  // Three-byte IDs hold 0x203FFF to 0x3FFFFE, and four-byte IDs 0x101FFFFF to 0x1FFFFFFE (RFC 8794, section 5): a
  // prefix below them rejects at once, whatever the cut; one that some byte after it completes waits.
  let child = |identifier: &[u8]| [&MAGIC[..], b"moov", &[0x80], &MATROSKA, identifier].concat();
  for cut in [Cut::InputEnd, LIMIT, Cut::PinnedPrefix] {
    let waiting = State::NotCheckable(Some(cut));
    for (identifier, state) in [
      (&[0x20, 0x00][..], State::Rejected),
      (&[0x20, 0x3E], State::Rejected),
      (&[0x20, 0x3F], waiting),
      (&[0x10, 0x00, 0x00], State::Rejected),
      (&[0x10, 0x1E], State::Rejected),
      (&[0x10, 0x1F], waiting),
      (&[0x10, 0x1F, 0xFF], waiting),
    ] {
      assert_eq!(
        matroska_state(&child(identifier), cut),
        state,
        "{identifier:02X?} {cut:?}"
      );
    }
  }
  // The review's case through the public API: MP4 is used, where Matroska was not checkable for the input's end.
  let listed = vec![
    (Format::Matroska, Level::Certain, State::Rejected),
    medium(Format::Mp4, State::Validated),
    medium(Format::QuickTime, State::Outranked),
  ];
  let ended = probe(&child(&[0x20, 0x00]), Cut::InputEnd);
  assert_eq!(ended, Ended::Uses(Format::Mp4, listed));
}

#[test]
fn ends_a_box_past_the_largest_offset_before_its_type_is_asked_for() {
  // A media data box whose `largesize` leaves 20 bytes before the largest offset, then a size field of 100 alone: the
  // box would end past it, which holds the input's end, whatever its type, which a limit kept.
  let near = usize::MAX - 20;
  let first = first_boxes(near);
  let mut store = held(&first, LIMIT);
  store.hold(near, &100_u32.to_be_bytes());
  let state = Check::Iso.run(&store, Position::default()).state;
  assert_eq!(state, State::NotCheckable(Some(Cut::InputEnd)));
  // A size of 20 ends at it, so the check asks for the type, which the limit kept.
  let mut store = held(&first, LIMIT);
  store.hold(near, &20_u32.to_be_bytes());
  let state = Check::Iso.run(&store, Position::default()).state;
  assert_eq!(state, State::NotCheckable(Some(LIMIT)));
}

#[test]
fn gives_where_reading_stopped_where_no_check_could_finish() {
  // The review's case: a media data box of 16 bytes in an input of 8 stops at 8, through each reader.
  let bytes = box_header(16, b"mdat");
  let candidates = vec![
    truncated(Format::Mp4, Confidence::MEDIUM),
    truncated(Format::QuickTime, Confidence::MEDIUM),
  ];
  let prober = Prober::new();
  for error in [
    prober.probe_bytes(&bytes),
    prober.probe_stream(&bytes[..]),
    prober.probe_reader(Cursor::new(bytes.clone())),
  ] {
    let error = error.unwrap_err();
    let ending = (error.kind().clone(), error.offset(), listed(&error));
    assert_eq!(ending, (ErrorKind::FormatNotDetermined, Some(8), candidates.clone()));
    assert_eq!(error.to_record().offset(), Some(8));
  }
  // AVI, ranked first, lacks a chunk past the input's end of 1,500,000,000 bytes, after a `JUNK` chunk, and MP4 and
  // QuickTime the box after a media data box whose size spells `RIFF`, at 1,380,533,830, which the read allowance
  // refused: the error stops there, for the limit, the stronger cause, and not at the input's end.
  let junk = [&b"RIFFmdatAVI JUNK"[..], &1_900_000_000_u32.to_le_bytes()].concat();
  let mut store = Held::holding(&junk, Some(1_500_000_000), None);
  let refused = 1_380_533_830;
  store.limited_by(
    refused,
    Refused::at(Refusal::BytesRead, u64::try_from(refused).unwrap()),
  );
  let hints = Hints::default();
  let mut procedure = Procedure::new(&classify(&store, &hints), &store, &hints).unwrap();
  while let Some((slot, check)) = procedure.next() {
    procedure.settle(slot, check.run(&store, Position::default()).state);
  }
  let Ending::NotDetermined(listing, stop) = procedure.ending(&hints, &store) else {
    panic!("determined");
  };
  let states: Vec<_> = listing
    .as_slice()
    .iter()
    .map(|listed| (listed.named.format(), listed.state))
    .collect();
  let limited = State::NotCheckable(Some(LIMIT));
  let expected = vec![
    (Format::Avi, State::NotCheckable(Some(Cut::InputEnd))),
    (Format::Mp4, limited),
    (Format::QuickTime, limited),
  ];
  assert_eq!((states, stop), (expected, Some(u64::try_from(refused).unwrap())));
}

#[test]
fn judges_a_list_s_size_held_in_part_by_its_least_value_of_the_list_s_least_size() {
  for (held, minimum, least) in [
    (&[][..], 12, Some(12)),
    (&[5], 12, Some(261)),
    (&[12], 12, Some(12)),
    (&[5, 0], 12, Some(65_541)),
    (&[5, 0, 0, 0], 12, None),
    (&[0xFF, 0xFF, 0xFF], 0x0100_0000, Some(0x01FF_FFFF)),
    (&[0xFF, 0xFF, 0xFF], 0x1_0000_0000, None),
  ] {
    assert_eq!(
      least_little_endian_reaching(held, 4, minimum),
      least,
      "{held:02X?} {minimum}"
    );
  }
  assert_eq!(least_little_endian_reaching(&[1], 8, 300), Some(513));
  assert_eq!(least_little_endian_reaching(&[1; 8], 8, u64::MAX), None);
  // A form of 24 or 300 bytes whose list's size begins as written: a size of at least 12, the list's type and the
  // header of its first chunk, that agrees with the bytes held must fit the form, its pad byte included.
  let form = |size: u32, first: &[u8]| [&b"RIFF"[..], &size.to_le_bytes(), b"AVI LIST", first].concat();
  for cut in [Cut::InputEnd, LIMIT, Cut::PinnedPrefix] {
    let waiting = State::NotCheckable(Some(cut));
    for (size, first, state) in [
      (24, &[5][..], State::Rejected),
      (24, &[12], waiting),
      (24, &[11, 0, 0, 0], State::Rejected),
      (300, &[5], waiting),
      (300, &[5, 0], State::Rejected),
      (300, &[5, 1], waiting),
      (300, &[5, 1, 0, 0], waiting),
    ] {
      let state_now = Check::Avi
        .run(&held(&form(size, first), cut), Position::default())
        .state;
      assert_eq!(state_now, state, "{size} {first:02X?} {cut:?}");
    }
  }
  // The review's case through the public API: a `JUNK` chunk leaves the list 101 bytes of the form, and the input
  // ends after its size's first byte, 5, which only sizes of 5 and 261 or more agree with; 12 waits.
  let junk = 1_987_014_396_u32;
  let after = 20 + u64::from(junk);
  for (first, avi) in [
    (5, (Format::Avi, Confidence::CERTAIN, CheckState::Rejected, None)),
    (12, truncated(Format::Avi, Confidence::CERTAIN)),
  ] {
    let source = Placed {
      length: after + 5,
      parts: vec![
        (0, [&b"RIFFmoovAVI JUNK"[..], &junk.to_le_bytes()].concat()),
        (after, [&b"LIST"[..], &[first]].concat()),
      ],
      failing: u64::MAX,
    };
    let error = Prober::new().probe_source(source).unwrap_err();
    let mut expected = mp4_after_rejected(Format::Avi);
    expected[0] = avi;
    assert_eq!(
      (error.kind().clone(), listed(&error)),
      (ErrorKind::UnsupportedFormat, expected)
    );
  }
}

#[test]
fn ends_a_box_past_the_largest_offset_from_its_size_held_in_part() {
  // A box 20 bytes before the largest offset: a size's first byte of 1, at least 16,777,216, holds the input's end;
  // one of 0, which leaves sizes that fit, asks for the next byte alone, since each can decide it; a whole size that
  // a `uuid` type would make smaller than its header, 24 bytes, asks for the type's first byte, since a type can
  // reject the box only where it is `uuid`.
  let near = usize::MAX - 20;
  let first = first_boxes(near);
  for (size, state, lacked) in [
    (&[1][..], State::NotCheckable(Some(Cut::InputEnd)), None),
    (&[0], State::NotCheckable(Some(LIMIT)), Some((near + 1, near + 2))),
    (&[0, 0, 0], State::NotCheckable(Some(LIMIT)), Some((near + 3, near + 4))),
    (
      &[0, 0, 0, 21],
      State::NotCheckable(Some(LIMIT)),
      Some((near + 4, near + 5)),
    ),
    (&[0, 0, 0, 24], State::NotCheckable(Some(Cut::InputEnd)), None),
    (&[0, 0, 0, 3], State::Rejected, None),
  ] {
    let mut store = held(&first, LIMIT);
    store.hold(near, size);
    let checked = Check::Iso.run(&store, Position::default());
    assert_eq!((checked.state, checked.lacked), (state, lacked), "{size:02X?}");
  }
  // Far from it, the size field decides only whole, which the check asks for at once.
  let checked = Check::Iso.run(&held(&[0, 0], LIMIT), Position::default());
  assert_eq!(checked.lacked, Some((2, 4)));
  // The review's case through the public API: the size's first byte lies before the last block of a sparse source of
  // `u64::MAX` bytes, whose reads fail from that block on.
  let boundary = u64::MAX - 65_535;
  let at = boundary - 1;
  let first = first_boxes(usize::try_from(at).unwrap());
  let source = Placed {
    length: u64::MAX,
    parts: vec![(0, first), (at, vec![1])],
    failing: boundary,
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
fn ends_an_element_at_the_root_past_the_largest_offset_from_its_size_held_in_part() {
  // A `Void` element at the root 20 bytes before the largest offset, whose size of eight bytes begins as written: a
  // value byte that is not all ones rules out the unknown size, and its least value ends the element past the largest
  // offset; all ones may still be the unknown size, which rejects the candidate, so the check waits.
  let near = usize::MAX - 20;
  for (element, state) in [
    (&[0xEC, 0x01, 0x10][..], State::NotCheckable(Some(Cut::InputEnd))),
    (&[0xEC, 0x01, 0xFF], State::NotCheckable(Some(LIMIT))),
    (&[0xEC, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF], State::Rejected),
    (
      &[0xEC, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE],
      State::NotCheckable(Some(Cut::InputEnd)),
    ),
    (&[0xEC, 0x81], State::NotCheckable(Some(LIMIT))),
  ] {
    let mut store = held(&[], LIMIT);
    store.hold(near, element);
    let position = Position {
      at: near,
      enclosing: None,
    };
    assert_eq!(Check::Matroska.run(&store, position).state, state, "{element:02X?}");
  }
}
