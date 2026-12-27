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

//! The procedure of a probe's candidates over a prefix of each class (`docs/design/detection.md` sections 5.5, 9 and
//! 10), as the spike's reviews read it: the first candidate that its check validates used, never the first that has a
//! check; the candidates behind it outranked; a check that the input's end, a limit or the pinned prefix stopped never
//! passing; every check rejected; detect-only candidates and the families; and the entries with a check that wait
//! beside the candidate used, or beside a winner without a check.

use std::ffi::OsStr;

use super::fixtures::fixture;
use super::runs::{mpeg_audio, transport};
use crate::Format;
use crate::detect::checks::{Position, State};
use crate::detect::classify::{Hints, classify};
use crate::detect::entry::Family;
use crate::detect::held::{Cut, Held};
use crate::detect::level::Level;
use crate::detect::procedure::{Ending, Listing, Procedure};
use crate::input::Refusal;

/// The cut of a limit, the read allowance.
pub(super) const LIMIT: Cut = Cut::Limit(Refusal::BytesRead);

/// A format listed, as a test writes it: its format, its level and its state.
pub(super) type Seen = (Format, Level, State);

/// How a probe ended, as a test writes it.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Ended {
  /// The probe uses the format, with what it lists.
  Uses(Format, Vec<Seen>),
  /// `UnsupportedFormat`, naming the format.
  Unsupported(Format),
  /// `FormatNotDetermined`, with its candidates.
  NotDetermined(Vec<Seen>),
  /// `UnknownFormat`, with the candidates that every check rejected.
  Rejected(Vec<Seen>),
  /// Detection named no candidate.
  Detected,
}

/// `bytes` held from the input's start, the bytes after them kept by `cut`: the input's end there, a limit, or the
/// pinned prefix of a forward-only source, the three prefix classes of section 5.1.
pub(super) fn held(bytes: &[u8], cut: Cut) -> Held {
  match cut {
    Cut::InputEnd => Held::holding(bytes, Some(bytes.len()), None),
    Cut::Limit(_) => Held::holding(bytes, None, None),
    Cut::PinnedPrefix => Held::holding(bytes, None, Some(bytes.len())),
  }
}

/// The formats of `listing`, as a test writes them.
fn seen(listing: &Listing) -> Vec<Seen> {
  let each = listing.as_slice().iter();
  each
    .map(|listed| (listed.named.format(), listed.level, listed.state))
    .collect()
}

/// How a probe of `bytes`, which `cut` ends, with `hints`, ends, each check run over the bytes held alone.
pub(super) fn ended(bytes: &[u8], cut: Cut, hints: &Hints) -> Ended {
  let held = held(bytes, cut);
  let classified = classify(&held, hints);
  let Some(mut procedure) = Procedure::new(&classified, &held, hints) else {
    return Ended::Detected;
  };
  while let Some((slot, check)) = procedure.next() {
    procedure.settle(slot, check.run(&held, Position::default()).state);
  }
  match procedure.ending(hints, &held) {
    Ending::Uses(named, listing) => Ended::Uses(named.format(), seen(&listing)),
    Ending::Unsupported(named) => Ended::Unsupported(named.format()),
    Ending::NotDetermined(listing, _) => Ended::NotDetermined(seen(&listing)),
    Ending::Rejected(listing) => Ended::Rejected(seen(&listing)),
  }
}

/// How a probe of `bytes`, which `cut` ends, ends without hints.
pub(super) fn probe(bytes: &[u8], cut: Cut) -> Ended {
  ended(bytes, cut, &Hints::default())
}

/// `format` at `Medium` in `state`.
pub(super) fn medium(format: Format, state: State) -> Seen {
  (format, Level::Medium, state)
}

/// A box header of size `size` and type `name`.
pub(super) fn box_header(size: u32, name: &[u8]) -> Vec<u8> {
  [&size.to_be_bytes()[..], name].concat()
}

/// A `free` box, then a box whose size field of 1 and `largesize` end it at `end`: a first box of size 1 would begin
/// with a start code, after which the rules read a sparse source's zeros up to the limits, for most of a minute in a
/// debug build, as the fifth review of plan Phase 3, task 18's fourth part read two tests do.
pub(super) fn first_boxes(end: usize) -> Vec<u8> {
  let large = u64::try_from(end).unwrap().checked_sub(8).unwrap();
  [
    box_header(8, b"free"),
    box_header(1, b"mdat"),
    large.to_be_bytes().to_vec(),
  ]
  .concat()
}

/// The ending that uses `first` of MP4 and QuickTime at `Medium`, the other outranked.
pub(super) fn iso_used(first: Format, second: Format) -> Ended {
  let listed = vec![
    medium(first.clone(), State::Validated),
    medium(second, State::Outranked),
  ];
  Ended::Uses(first, listed)
}

/// The ending that uses MP4, QuickTime outranked.
pub(super) fn mp4_used() -> Ended {
  iso_used(Format::Mp4, Format::QuickTime)
}

/// The ending that lists MP4 and QuickTime not checkable with `cause`.
pub(super) fn undetermined(cause: Cut) -> Ended {
  let state = State::NotCheckable(Some(cause));
  Ended::NotDetermined(vec![medium(Format::Mp4, state), medium(Format::QuickTime, state)])
}

/// The ending where the ISO check rejected MP4 and QuickTime.
pub(super) fn rejected() -> Ended {
  let state = State::Rejected;
  Ended::Rejected(vec![medium(Format::Mp4, state), medium(Format::QuickTime, state)])
}

#[test]
fn leaves_both_candidates_not_checkable_where_a_cut_stops_their_check() {
  // The header of a media data box that declares 16 bytes: MP4 and QuickTime match, and the ISO check meets the cut
  // inside the box, where the spike once used MP4 (the fifth review of the proposal).
  let header = box_header(16, b"mdat");
  for cut in [Cut::InputEnd, LIMIT, Cut::PinnedPrefix] {
    assert_eq!(probe(&header, cut), undetermined(cut));
  }
  // A file name ranks QuickTime first, and nothing else changes.
  let named = Hints::new(None, Some(OsStr::new("clip.mov")));
  let state = State::NotCheckable(Some(Cut::InputEnd));
  let listed = vec![medium(Format::QuickTime, state), medium(Format::Mp4, state)];
  assert_eq!(ended(&header, Cut::InputEnd, &named), Ended::NotDetermined(listed));
}

#[test]
fn uses_the_first_candidate_that_its_check_validates() {
  let whole = [box_header(16, b"mdat"), vec![0; 8]].concat();
  assert_eq!(probe(&whole, Cut::InputEnd), mp4_used());
  let named = Hints::new(None, Some(OsStr::new("clip.mov")));
  assert_eq!(
    ended(&whole, Cut::InputEnd, &named),
    iso_used(Format::QuickTime, Format::Mp4)
  );
  // A movie box's header validates where the bytes after it are not read, and so does a media data box that extends
  // to the end of the file, and a movie fragment past other boxes.
  assert_eq!(probe(&box_header(100, b"moov"), LIMIT), mp4_used());
  assert_eq!(probe(&box_header(0, b"mdat"), LIMIT), mp4_used());
  let chained = [whole, box_header(8, b"free"), box_header(100, b"moof")].concat();
  assert_eq!(probe(&chained, LIMIT), mp4_used());
}

#[test]
fn rejects_both_candidates_where_a_box_is_smaller_than_its_header() {
  let whole = [box_header(16, b"mdat"), vec![0; 8]].concat();
  let small = [whole.clone(), box_header(3, b"free")].concat();
  let large = [whole, box_header(1, b"free"), 15_u64.to_be_bytes().to_vec()].concat();
  for bytes in [small, large] {
    assert_eq!(probe(&bytes, Cut::InputEnd), rejected());
  }
}

#[test]
fn ends_a_probe_of_detect_only_candidates_with_format_not_determined() {
  // Five source packets whose first header spells `TTA1`: TTA and the transport stream, both detect-only, neither
  // with a check (the third review of the proposal).
  let mut packets = transport(192, 4);
  packets[..4].copy_from_slice(b"TTA1");
  let unchecked = State::NotCheckable(None);
  let listed = vec![
    (Format::Tta, Level::Certain, unchecked),
    (Format::MpegTransportStream, Level::High, unchecked),
  ];
  assert_eq!(probe(&packets, Cut::InputEnd), Ended::NotDetermined(listed));
  // One detect-only entry alone ends with `UnsupportedFormat`.
  assert_eq!(
    probe(&packets[192..], Cut::InputEnd),
    Ended::Unsupported(Format::MpegTransportStream)
  );
}

#[test]
fn lists_the_entries_that_wait_beside_the_iso_family() {
  // A movie fragment whose size is the EBML magic: the ISO family is used, and Matroska and WebM wait for the limit.
  let bytes = [&[0x1A, 0x45, 0xDF, 0xA3][..], b"moof", &[0x81, 0x00]].concat();
  let waiting = State::NotCheckable(Some(LIMIT));
  let listed = vec![medium(Format::Matroska, waiting), medium(Format::WebM, waiting)];
  assert_eq!(probe(&bytes, LIMIT), Ended::Uses(Format::IsoBaseMedia, listed));
  assert_eq!(
    probe(&bytes, Cut::InputEnd),
    Ended::Uses(Format::IsoBaseMedia, Vec::new())
  );
  // The format option ranks WebM ahead of Matroska among the entries that wait, where the inventory's order does not.
  let webm = Format::WebM;
  let optioned = Hints::new(Some(&webm), None);
  let listed = vec![medium(Format::WebM, waiting), medium(Format::Matroska, waiting)];
  assert_eq!(
    ended(&bytes, LIMIT, &optioned),
    Ended::Uses(Format::IsoBaseMedia, listed)
  );
  // The RIFF family's walker needs the type.
  let riff = [b"RIFF".as_slice(), &[4, 0, 0, 0], b"XXXX"].concat();
  assert_eq!(probe(&riff, Cut::InputEnd), Ended::Unsupported(Family::Riff.format()));
}

#[test]
fn ends_a_probe_whose_winner_has_no_check_beside_a_waiting_entry_that_has_one() {
  // Three MPEG audio frames whose first body starts like a file-type box of `isom`: a limit keeps the five ISO entries
  // waiting for a compatible brand, so the frames, which `0.1.0` detects alone, cannot be preferred.
  let mut frames = mpeg_audio(3);
  frames[4..12].copy_from_slice(b"ftypisom");
  let waiting = State::NotCheckable(Some(LIMIT));
  let mut listed = vec![(Format::MpegAudio, Level::High, State::NotCheckable(None))];
  for format in [
    Format::Mp4,
    Format::ThreeGpp,
    Format::ThreeGpp2,
    Format::F4v,
    Format::QuickTime,
  ] {
    listed.push(medium(format, waiting));
  }
  assert_eq!(probe(&frames, LIMIT), Ended::NotDetermined(listed));
  // Where the input ends there, nothing waits beside them.
  assert_eq!(probe(&frames, Cut::InputEnd), Ended::Unsupported(Format::MpegAudio));
}

#[test]
fn leaves_a_detect_only_entry_that_waits_out_of_the_list() {
  // A movie box of size 1 is also a start code before an H.264 NAL unit of type 13, which waits at the prefix; H.264
  // has no check, so it is not listed and leaves detection complete (section 5.5).
  let bytes = [
    &[0, 0, 0, 1][..],
    b"moov",
    &0x0101_0101_0101_0101_u64.to_be_bytes(),
    &[0xFF; 16],
  ]
  .concat();
  assert_eq!(probe(&bytes, Cut::PinnedPrefix), mp4_used());
}

#[test]
fn lists_a_probed_entry_that_waits_ahead_of_the_candidate_used() {
  // A movie box whose size is the EBML magic: Matroska and WebM, which have checks, wait at the limit and could rank
  // ahead at their highest level, so each is listed at `Medium` ahead of MP4, whatever the hints rank among the
  // candidates of one level, since the confidence of an error's candidates never rises.
  let bytes = [&[0x1A, 0x45, 0xDF, 0xA3][..], b"moov", &[0x81, 0x00]].concat();
  let waiting = State::NotCheckable(Some(LIMIT));
  let listed = |first: Format, second: Format| {
    vec![
      medium(Format::Matroska, waiting),
      medium(Format::WebM, waiting),
      medium(first.clone(), State::Validated),
      medium(second, State::Outranked),
    ]
  };
  assert_eq!(
    probe(&bytes, LIMIT),
    Ended::Uses(Format::Mp4, listed(Format::Mp4, Format::QuickTime))
  );
  let named = Hints::new(None, Some(OsStr::new("clip.mov")));
  assert_eq!(
    ended(&bytes, LIMIT, &named),
    Ended::Uses(Format::QuickTime, listed(Format::QuickTime, Format::Mp4))
  );
  // The input's end leaves nothing waiting, and a whole fixture of MP4 nothing either.
  assert_eq!(probe(&bytes, Cut::InputEnd), mp4_used());
  let mp4 = fixture(&Format::Mp4);
  assert_eq!(probe(&mp4, Cut::InputEnd), Ended::Uses(Format::Mp4, Vec::new()));
}

#[test]
fn lists_the_entries_that_wait_ahead_of_an_identified_format() {
  // A RIFF form whose size spells `free`, a leading box of 1,380,533,830 bytes: AVI is identified alone, and a limit keeps the
  // five ISO entries waiting for the box after it, each of which could rank ahead of AVI at its highest level.
  let bytes = [&b"RIFFfreeAVI LIST"[..], &[4, 0, 0, 0], b"hdrl"].concat();
  let waiting = State::NotCheckable(Some(LIMIT));
  let formats = [
    Format::Mp4,
    Format::ThreeGpp,
    Format::ThreeGpp2,
    Format::F4v,
    Format::QuickTime,
  ];
  let listed = formats.into_iter().map(|format| medium(format, waiting)).collect();
  assert_eq!(probe(&bytes, LIMIT), Ended::Uses(Format::Avi, listed));
  // At the input's end, the walk past the leading box waits for the input's end, which keeps nothing.
  assert_eq!(probe(&bytes, Cut::InputEnd), Ended::Uses(Format::Avi, Vec::new()));
}

#[test]
fn names_no_candidate_where_detection_names_none() {
  assert_eq!(probe(b"garbage", Cut::InputEnd), Ended::Detected);
  assert_eq!(probe(&box_header(16, b"md"), LIMIT), Ended::Detected);
}

#[test]
fn runs_one_check_for_the_formats_that_share_it() {
  // MP4 and QuickTime share the ISO check, which runs once for the first of them, the other taking its state.
  let header = box_header(16, b"mdat");
  let held = held(&header, Cut::InputEnd);
  let hints = Hints::default();
  let mut procedure = Procedure::new(&classify(&held, &hints), &held, &hints).unwrap();
  let (slot, check) = procedure.next().unwrap();
  assert_eq!((slot, check), (0, crate::detect::checks::Check::Iso));
  procedure.settle(slot, State::NotCheckable(Some(Cut::InputEnd)));
  assert_eq!(procedure.next(), None);
  assert_eq!(
    seen(&procedure.settled()),
    [
      medium(Format::Mp4, State::NotCheckable(Some(Cut::InputEnd))),
      medium(Format::QuickTime, State::NotCheckable(Some(Cut::InputEnd))),
    ]
  );
}
