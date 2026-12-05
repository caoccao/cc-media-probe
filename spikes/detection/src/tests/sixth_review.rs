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

//! The inputs of the sixth review of the proposal: the checks of AVI and Matroska where an ambiguous detection reaches
//! them, a whole input whose length a positional source does not state, box headers that cannot hold their fields, and
//! the candidates outranked behind the one used.

use super::support::{LIMIT, SEEKABLE, entry};
use crate::{
  Beside, Check, Counter, Cut, Ending, Format, Hints, INVENTORY, Input, Kind, Level, Outcome, Position, Reason, Source,
  State, Unchecked, check_of, classify, detect, ending, probe_source, probed,
};

/// A box header of size `size` and type `name`.
pub(super) fn box_header(size: u32, name: &[u8]) -> Vec<u8> {
  [&size.to_be_bytes()[..], name].concat()
}

/// The entry named `name`, as a candidate.
fn format(name: &str) -> Format {
  Format::Entry(entry(name))
}

/// The ending that uses `name`, with `unused` beside it, each named with its state.
pub(super) fn uses(name: &str, unused: &[(&str, State)], complete: bool) -> Ending {
  Ending::Uses {
    format: format(name),
    beside: Beside {
      listed: Vec::new(),
      unused: unused.iter().map(|(name, state)| (format(name), *state)).collect(),
      complete,
    },
  }
}

/// The ending that names MP4 and QuickTime `not_checkable` with `cause`.
pub(super) fn undetermined(cause: Cut) -> Ending {
  Ending::NotDetermined {
    candidates: ["MP4", "QuickTime"]
      .iter()
      .map(|name| Unchecked {
        format: format(name),
        level: Level::Medium,
        cause: Some(cause),
      })
      .collect(),
    reason: None,
  }
}

/// The ending where the ISO check rejected both MP4 and QuickTime.
fn rejected() -> Ending {
  Ending::Unknown {
    hint: None,
    rejected: vec![(format("MP4"), Level::Medium), (format("QuickTime"), Level::Medium)],
  }
}

/// The ending of `bytes`, the whole input or one that `cut` ended, without hints.
pub(super) fn probe(bytes: &[u8], cut: Cut) -> Ending {
  ending(&Input::new(bytes, cut), &Hints::default())
}

#[test]
fn gives_every_probed_entry_its_check() {
  for (index, known) in INVENTORY.iter().enumerate() {
    assert_eq!(probed(index), check_of(index).is_some(), "{}", known.name);
  }
}

#[test]
fn checks_avi_where_its_detection_ties_with_mp4() {
  // A RIFF size that spells `moov` makes the first box a movie box: AVI at `CERTAIN`, then MP4 and QuickTime.
  let riff = b"RIFFmoovAVI ".to_vec();
  let found = classify(&Input::new(&riff, Cut::InputEnd), &Hints::default());
  let names: Vec<usize> = match found {
    Outcome::Ambiguous(candidates) => candidates.iter().map(|candidate| candidate.entry).collect(),
    _ => Vec::new(),
  };
  assert_eq!(names, [entry("AVI"), entry("MP4"), entry("QuickTime")]);
  // The input ends before the `hdrl` list: AVI is not checkable, and MP4 validates at its movie box.
  for cut in [Cut::InputEnd, LIMIT] {
    let unused = [("AVI", State::NotCheckable(Some(cut))), ("QuickTime", State::Outranked)];
    assert_eq!(probe(&riff, cut), uses("MP4", &unused, false));
  }
  // The list's type, then the header of the `avih` chunk, whose size the seventh review asked the check to read.
  let list =
    |size: u32, kind: &[u8]| [&b"LIST"[..], &size.to_le_bytes(), kind, b"avih", &56_u32.to_le_bytes()].concat();
  let outranked = [("MP4", State::Outranked), ("QuickTime", State::Outranked)];
  let whole = [riff.clone(), list(12, b"hdrl")].concat();
  assert_eq!(probe(&whole, Cut::InputEnd), uses("AVI", &outranked, true));
  // `JUNK` chunks before the list are skipped, an odd one with its pad byte.
  let junk = [
    &riff[..],
    b"JUNK",
    &3_u32.to_le_bytes(),
    &[0; 4],
    b"JUNK",
    &0_u32.to_le_bytes(),
    &list(12, b"hdrl"),
  ]
  .concat();
  assert_eq!(probe(&junk, Cut::InputEnd), uses("AVI", &outranked, true));
  // Another list, a list too small for the main header's chunk, and another chunk, which its first byte shows, reject
  // AVI, and MP4 is used.
  let other = [("AVI", State::Rejected), ("QuickTime", State::Outranked)];
  for bytes in [
    [riff.clone(), list(12, b"INFO")].concat(),
    [riff.clone(), list(11, b"hdrl")].concat(),
    [&riff[..], b"i"].concat(),
  ] {
    assert_eq!(probe(&bytes, Cut::InputEnd), uses("MP4", &other, true));
  }
  // The list, or a `JUNK` chunk before it, must lie inside the RIFF size.
  let form = |size: u32, chunks: &[u8]| [&b"RIFF"[..], &size.to_le_bytes(), b"AVI ", chunks].concat();
  let check = |bytes: &[u8]| {
    Check::Avi
      .run(&Input::new(bytes, Cut::InputEnd), Position::default())
      .state
  };
  assert_eq!(check(&form(24, &list(12, b"hdrl"))), State::Validated);
  assert_eq!(check(&form(23, &list(12, b"hdrl"))), State::Rejected);
  assert_eq!(
    check(&form(12, &[&b"JUNK"[..], &8_u32.to_le_bytes()].concat())),
    State::Rejected
  );
}

/// An EBML header whose size spells `oo`, as the movie box's type does after the magic, with a child, the `DocType`
/// "matroska" and a `Void` element that fill it, followed by `after`.
pub(super) fn matroska(after: &[u8]) -> Vec<u8> {
  let mut bytes = vec![0x1A, 0x45, 0xDF, 0xA3];
  bytes.extend(b"moov");
  // The size, 0x6D6F, leaves 11,631 bytes; the child 0x6F76, whose ID is the type's last bytes, is empty.
  bytes.push(0x80);
  bytes.extend([0x42, 0x82, 0x88]);
  bytes.extend(b"matroska");
  bytes.extend([0xEC, 0x6D, 0x5E]);
  bytes.extend(vec![0; 11_614]);
  assert_eq!(bytes.len(), 11_637);
  bytes.extend(after);
  bytes
}

#[test]
fn checks_matroska_where_its_detection_ties_with_mp4() {
  const SEGMENT: [u8; 5] = [0x18, 0x53, 0x80, 0x67, 0x80];
  let outranked = [("MP4", State::Outranked), ("QuickTime", State::Outranked)];
  let whole = matroska(&SEGMENT);
  let found = classify(&Input::new(&whole, Cut::InputEnd), &Hints::default());
  assert!(matches!(found, Outcome::Ambiguous(ref candidates) if candidates.len() == 3));
  assert_eq!(probe(&whole, Cut::InputEnd), uses("Matroska", &outranked, true));
  // A `Void` element at the root, before the `Segment`, is skipped.
  let voided = matroska(&[&[0xEC, 0x82, 0, 0][..], &SEGMENT].concat());
  assert_eq!(probe(&voided, Cut::InputEnd), uses("Matroska", &outranked, true));
  // The input's end or a limit after the header leaves Matroska not checkable, and MP4 is used.
  let header = matroska(&[]);
  for cut in [Cut::InputEnd, LIMIT] {
    let unused = [
      ("Matroska", State::NotCheckable(Some(cut))),
      ("QuickTime", State::Outranked),
    ];
    assert_eq!(probe(&header, cut), uses("MP4", &unused, false));
  }
  // Another element at the root, and a `Void` element of unknown size, reject Matroska from their first byte.
  let other = [("Matroska", State::Rejected), ("QuickTime", State::Outranked)];
  for after in [&[0x1F][..], &[0xEC, 0xFF]] {
    assert_eq!(probe(&matroska(after), LIMIT), uses("MP4", &other, true));
  }
  // A child that passes the header's end, and a header without a `DocType`, reject it too.
  let check = |bytes: &[u8]| {
    Check::Matroska
      .run(&Input::new(bytes, Cut::InputEnd), Position::default())
      .state
  };
  let document = [0x42, 0x82, 0x88, b'm', b'a', b't', b'r', b'o', b's', b'k', b'a'];
  let header = |size: u8, children: &[u8]| [&[0x1A, 0x45, 0xDF, 0xA3, size][..], children, &SEGMENT].concat();
  assert_eq!(check(&header(0x8B, &document)), State::Validated);
  assert_eq!(check(&header(0x8A, &document)), State::Rejected);
  assert_eq!(check(&header(0x83, &[0x42, 0x86, 0x80])), State::Rejected);
  assert_eq!(
    Check::WebM
      .run(
        &Input::new(&header(0x8B, &document), Cut::InputEnd),
        Position::default()
      )
      .state,
    State::Rejected
  );
}

#[test]
fn reads_the_byte_before_an_empty_read_where_the_input_may_end_there() {
  let none = Hints::default();
  let unstated = Kind::Seekable { length_stated: false };
  let probed = |bytes: &[u8], kind: Kind, allowance: usize| -> (Ending, usize) {
    let mut source = Source::new(bytes, kind, allowance);
    let ending = probe_source(&mut source, &none);
    (ending, source.spent())
  };
  // A whole media data box of 131,072 bytes: the read at its end gives nothing, so a source that states no length
  // reads the byte before, filling the second block, and the chain ends at the input's end.
  let whole = [box_header(131_072, b"mdat"), vec![0; 131_064]].concat();
  let used = uses("MP4", &[("QuickTime", State::Outranked)], true);
  assert_eq!(probed(&whole, Kind::Memory, usize::MAX), (used.clone(), 95));
  assert_eq!(probed(&whole, SEEKABLE, usize::MAX), (used.clone(), 65_536));
  assert_eq!(probed(&whole, unstated, usize::MAX), (used.clone(), 131_072));
  assert_eq!(probed(&whole, unstated, 131_072), (used, 131_072));
  let limit = Cut::Limit(Counter::BytesRead);
  assert_eq!(probed(&whole, unstated, 131_071), (undetermined(limit), 131_071));
  // An input that ends before the box does is cut, whatever the source.
  let cut = &whole[..100_000];
  for kind in [Kind::Memory, unstated] {
    assert_eq!(probed(cut, kind, usize::MAX).0, undetermined(Cut::InputEnd));
  }
  // Detection's walk likewise: a whole file of free space is unknown, from bytes in memory and from such a source.
  let free = [box_header(131_072, b"free"), vec![0; 131_064]].concat();
  for kind in [Kind::Memory, unstated] {
    let mut source = Source::new(&free, kind, usize::MAX);
    assert_eq!(detect(&mut source, &none), Outcome::Unknown);
  }
  let mut short = Source::new(&free, unstated, 131_071);
  let waiting = Outcome::InsufficientData {
    needed: Some(131_080),
    reason: Some(Reason::LimitExhausted(Counter::BytesRead)),
  };
  assert_eq!(detect(&mut short, &none), waiting);
}

#[test]
fn rejects_a_box_whose_header_cannot_hold_its_fields() {
  // A `largesize` of `u64::MAX`: the next header would pass the largest offset, which holds the input's end.
  let large = [box_header(1, b"mdat"), u64::MAX.to_be_bytes().to_vec()].concat();
  for cut in [Cut::InputEnd, LIMIT] {
    assert_eq!(probe(&large, cut), undetermined(Cut::InputEnd));
  }
  // A `uuid` box holds its 16-byte `usertype`: 24 bytes at least, or 32 with a `largesize`.
  let media = box_header(8, b"mdat");
  let used = uses("MP4", &[("QuickTime", State::Outranked)], true);
  for size in [8, 23] {
    assert_eq!(
      probe(&[media.clone(), box_header(size, b"uuid")].concat(), Cut::InputEnd),
      rejected()
    );
  }
  let user_type = vec![0; 16];
  let small = [media.clone(), box_header(24, b"uuid"), user_type.clone()].concat();
  assert_eq!(probe(&small, Cut::InputEnd), used);
  for (size, ending) in [(31_u64, rejected()), (32, used.clone())] {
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
  assert_eq!(probe(&[to_end, user_type].concat(), Cut::InputEnd), used);
  // A size field of 3 rejects its box before the type is read, whatever kept the type; three bytes of it decide nothing.
  let three = [media.clone(), vec![0, 0, 0, 3]].concat();
  for cut in [Cut::InputEnd, LIMIT, Cut::PinnedPrefix] {
    assert_eq!(probe(&three, cut), rejected());
  }
  assert_eq!(probe(&three[..11], Cut::InputEnd), undetermined(Cut::InputEnd));
}

#[test]
fn lists_the_candidates_behind_the_one_used_as_outranked() {
  let movie = box_header(8, b"moov");
  assert_eq!(
    probe(&movie, Cut::InputEnd),
    uses("MP4", &[("QuickTime", State::Outranked)], true)
  );
  let named = Hints::new(None, Some("clip.mov"));
  assert_eq!(
    ending(&Input::new(&movie, Cut::InputEnd), &named),
    uses("QuickTime", &[("MP4", State::Outranked)], true)
  );
}
