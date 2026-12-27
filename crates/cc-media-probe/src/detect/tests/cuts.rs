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

//! Every cut of every fixture, the other representations included, gives what its promise gives
//! (`docs/design/detection.md` sections 5.1 to 5.5), in each of the three prefix classes, as the spike's prefix
//! classes test them: the input's end through the public API, and a limit and the pinned prefix over the held prefix.
//! A decided cut gives the fixture's entry at the promised level, its own rule matching at that level; any other gives
//! insufficient data, its own rule waiting, with its class's reason, and with the input's end or a limit a length
//! beyond the cut and not beyond the least length at which the promise decides, exactly that length from where the
//! fixture says that the bytes read fix it, or the least length of a signature that the bytes read can begin; the
//! pinned prefix gives neither a length nor a reason. No cut gives another entry, and where the input's end gives
//! another outcome, as the fixture says, it gives that. And the brand boxes that the reviews of the task's first part
//! read cut.

use std::io;

use super::fixtures::{Fixture, Promise, all};
use super::support::{detected, identified};
use crate::completeness::ReasonKind;
use crate::detect::classify::{Classified, Hints, classify};
use crate::detect::entry::Family;
use crate::detect::evaluation::Evaluation;
use crate::detect::held::{Cut, Held};
use crate::detect::inventory::{FAMILIES, INVENTORY};
use crate::detect::judgment::{judge_entry, judge_family};
use crate::input::Refusal;
use crate::model::{Confidence, DetectionOutcome};
use crate::source::PositionalSource;
use crate::{Detection, Format, Prober};

/// A caller's positional source of `u64::MAX` bytes, zeros but where each of its parts places its bytes.
struct Sparse(Vec<(u64, Vec<u8>)>);

impl PositionalSource for Sparse {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
    let count = buffer
      .len()
      .min(usize::try_from(u64::MAX.saturating_sub(position)).unwrap_or(usize::MAX));
    buffer[..count].fill(0);
    for (start, bytes) in &self.0 {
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
    Ok(Some(u64::MAX))
  }
}

/// What ended a cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
  InputEnd,
  Limit,
  Pinned,
}

/// Why a cut gave too few bytes.
#[derive(Debug, PartialEq, Eq)]
enum Why {
  Truncated,
  Limit,
  Other,
}

/// What a cut gave.
#[derive(Debug, PartialEq)]
enum Seen {
  Identified(Format, Confidence),
  Insufficient(Option<u64>, Option<Why>),
  Unknown,
  Other(String),
}

/// What `detection` gave.
fn of_detection(detection: &Detection) -> Seen {
  match detection.outcome() {
    DetectionOutcome::Identified => {
      let (format, confidence) = identified(detection).unwrap();
      Seen::Identified(format, confidence)
    }
    DetectionOutcome::InsufficientData => {
      let truncated = |kind: &ReasonKind| *kind == ReasonKind::TruncatedInput;
      let why = detection.insufficient_reason().map(|reason| {
        if truncated(reason.kind()) {
          Why::Truncated
        } else {
          Why::Other
        }
      });
      Seen::Insufficient(detection.bytes_needed(), why)
    }
    DetectionOutcome::Unknown => Seen::Unknown,
    other => Seen::Other(format!("{other:?}")),
  }
}

/// What `classified` gave.
fn of_classified(classified: Classified) -> Seen {
  match classified {
    Classified::Identified((entry, level)) => Seen::Identified(INVENTORY[entry].format.clone(), level.confidence()),
    Classified::Insufficient { needed, reason, .. } => {
      let limit = Cut::Limit(Refusal::BytesRead);
      let why = reason.map(|reason| if reason == limit { Why::Limit } else { Why::Other });
      Seen::Insufficient(needed, why)
    }
    Classified::Unknown => Seen::Unknown,
    other => Seen::Other(format!("{other:?}")),
  }
}

/// The confidence at which the promise of `fixture` decides a cut of `length` bytes that `class` ended, if it does.
fn promised(fixture: &Fixture, class: Class, length: usize) -> Option<Confidence> {
  match &fixture.promise {
    Promise::Signature { decided, ended } => {
      let decides = if class == Class::InputEnd { ended } else { decided };
      (length >= *decides).then_some(fixture.confidence)
    }
    Promise::Run { whole, complete, held } => {
      if length >= *complete {
        return Some(fixture.confidence);
      }
      let units = whole.iter().filter(|end| **end <= length).count();
      let lower = if units == 1 {
        Confidence::LOW
      } else {
        Confidence::MEDIUM
      };
      (class == Class::InputEnd && units >= 1 && length >= *held).then_some(lower)
    }
  }
}

/// The least length beyond `length` at which the promise decides.
fn deciding(fixture: &Fixture, class: Class, length: usize) -> u64 {
  let longer =
    (length.saturating_add(1)..=fixture.bytes.len()).find(|longer| promised(fixture, class, *longer).is_some());
  u64::try_from(longer.unwrap_or_else(|| panic!("{} ({}) never decides", fixture.format, fixture.label))).unwrap()
}

/// The magics of the signatures that can decide within eight bytes, each with the least length that decides it: TTA's
/// `TTA1`, AMR's `#!AMR\n`, RealAudio's `.ra` and `FD` with a version of two bytes, IVF's `DKIF` with a version and a
/// header length of two bytes each, Dirac's parse info prefix with its parse code, and VC-1's sequence header code
/// with its first byte.
const SHORT_MAGICS: [(&[u8], u64); 6] = [
  (b"TTA1", 4),
  (b"#!AMR\n", 6),
  (b".ra\xFD", 6),
  (b"DKIF", 8),
  (b"BBCD", 5),
  (&[0x00, 0x00, 0x01, 0x0F], 5),
];

/// The box types that decide with their header alone: a movie or media data box (MP4 and QuickTime at `MEDIUM`), a
/// preview atom (QuickTime) and a movie fragment (the family).
const HEADER_BOXES: [&[u8]; 4] = [b"moov", b"mdat", b"pnot", b"moof"];

/// The least length at which a signature other than the fixture's can decide a cut of `bytes` by `class`, from the
/// signatures alone: a box header of eight bytes whose size the bytes read allow (0, 1 or at least 8) and whose type
/// they can begin; a short magic that they can begin; and where the input's end cut them, a NAL-unit stream of leading
/// zero bytes, a start code and a header of one byte, which the input's end ends, or AV1's temporal delimiter and a
/// sequence header's two bytes.
fn elsewhere(bytes: &[u8], class: Class) -> Option<u64> {
  let mut least = Vec::new();
  let size_fits = bytes.len() < 4 || {
    let size = u32::from_be_bytes(bytes[..4].try_into().unwrap());
    size == 0 || size == 1 || size >= 8
  };
  let type_fits = HEADER_BOXES
    .iter()
    .any(|name| name.starts_with(bytes.get(4..).unwrap_or_default()));
  if bytes.len() < 8 && size_fits && type_fits {
    least.push(8);
  }
  for (magic, length) in SHORT_MAGICS {
    if u64::try_from(bytes.len()).unwrap() < length && magic.starts_with(&bytes[..bytes.len().min(magic.len())]) {
      least.push(length);
    }
  }
  if class == Class::InputEnd {
    if bytes.is_empty() {
      least.push(4);
    }
    let zeros = bytes.iter().take_while(|byte| **byte == 0).count();
    let zeros_length = u64::try_from(zeros).unwrap();
    if zeros == bytes.len() {
      least.push(zeros_length.max(2).saturating_add(2));
    } else if zeros >= 2 && bytes[zeros..] == [1] {
      least.push(zeros_length.saturating_add(2));
    }
  }
  least.into_iter().min()
}

/// What is wrong with the outcome of `fixture`'s first `length` bytes that the input's end cut inside a character of its
/// text, if anything: the characters before it keep what they decide, at most what the promise gives them where the
/// input ends after them, and otherwise the text waits for the rest of the character at least (`docs/design/detection.md`
/// section 5.3).
fn breach_inside(fixture: &Fixture, length: usize, seen: &Seen) -> Option<String> {
  let (mark, width) = fixture.characters;
  let inside = length.saturating_sub(mark).checked_rem(width).unwrap();
  let before = length.saturating_sub(inside);
  let ceiling = u64::try_from(before.saturating_add(width)).unwrap();
  let fits = match seen {
    Seen::Identified(format, confidence) => {
      *format == fixture.format && promised(fixture, Class::InputEnd, before).is_some_and(|most| *confidence <= most)
    }
    Seen::Insufficient(Some(needed), Some(Why::Truncated)) => {
      *needed >= ceiling && *needed <= deciding(fixture, Class::InputEnd, length)
    }
    Seen::Insufficient(..) | Seen::Unknown | Seen::Other(_) => false,
  };
  (!fits).then(|| format!("{seen:?} inside a character"))
}

/// What is wrong with the outcome of `fixture`'s first `length` bytes that `class` cut, if anything.
fn breach(fixture: &Fixture, class: Class, length: usize) -> Option<String> {
  let prefix = &fixture.bytes[..length];
  let held = match class {
    Class::InputEnd => Held::holding(prefix, Some(length), None),
    Class::Limit => Held::holding(prefix, None, None),
    Class::Pinned => Held::holding(prefix, None, Some(length)),
  };
  let own = judge_entry(fixture.entry(), &held).map(|judgment| judgment.evaluation);
  let seen = match class {
    Class::InputEnd => of_detection(&detected(prefix)),
    Class::Limit | Class::Pinned => of_classified(classify(&held, &Hints::default())),
  };
  let (mark, width) = fixture.characters;
  if class == Class::InputEnd && length > mark && length.saturating_sub(mark).checked_rem(width) != Some(0) {
    return breach_inside(fixture, length, &seen);
  }
  let ending = fixture.ends.iter().find(|(end, _)| *end == length);
  if let Some((_, confidence)) = ending.filter(|_| class == Class::InputEnd) {
    let expected = confidence.map_or(Seen::Unknown, |confidence| {
      Seen::Identified(fixture.format.clone(), confidence)
    });
    return (seen != expected).then(|| format!("{seen:?}, own {own:?}"));
  }
  if let Some(confidence) = promised(fixture, class, length) {
    let matched = matches!(own, Some(Evaluation::Match(level)) if level.confidence() == confidence);
    let expected = Seen::Identified(fixture.format.clone(), confidence);
    return (seen != expected || !matched).then(|| format!("{seen:?}, own {own:?}"));
  }
  let decides = deciding(fixture, class, length);
  let beyond = u64::try_from(length).unwrap();
  let Seen::Insufficient(needed, why) = seen else {
    return Some(format!("{seen:?}, own {own:?}"));
  };
  let Some(Evaluation::Pending(waits)) = own else {
    return Some(format!("own {own:?}"));
  };
  let exact = fixture.exact_from.is_some_and(|from| length >= from);
  let least = elsewhere(prefix, class).map_or(decides, |other| decides.min(other));
  let fits = match class {
    Class::Pinned => why.is_none() && needed.is_none(),
    Class::InputEnd | Class::Limit => {
      let expected = if class == Class::Limit {
        Why::Limit
      } else {
        Why::Truncated
      };
      why == Some(expected)
        && needed.is_some_and(|needed| needed > beyond && needed <= waits)
        && waits > beyond
        && waits <= decides
        && (!exact || (waits == decides && needed == Some(least)))
    }
  };
  (!fits).then(|| format!("needed {needed:?}, own {waits}, decides at {decides}, reason {why:?}"))
}

/// Every cut of every fixture whose outcome breaks its promise for `class`.
fn breaches(class: Class) -> Vec<String> {
  let mut found = Vec::new();
  for fixture in all() {
    for length in 0..fixture.bytes.len() {
      if let Some(wrong) = breach(&fixture, class, length) {
        found.push(format!("{} ({}) at {length}: {wrong}", fixture.format, fixture.label));
      }
    }
  }
  found
}

/// Checks that every cut by `class` keeps its promise.
fn keeps(class: Class) {
  let found = breaches(class);
  assert!(
    found.is_empty(),
    "{} breaches: {:#?}",
    found.len(),
    &found[..found.len().min(40)]
  );
}

#[test]
fn keeps_every_cut_by_the_input_end_to_its_promise() {
  keeps(Class::InputEnd);
}

#[test]
fn keeps_every_cut_by_a_limit_to_its_promise() {
  keeps(Class::Limit);
}

#[test]
fn keeps_every_cut_by_the_pinned_prefix_to_its_promise() {
  keeps(Class::Pinned);
}

#[test]
fn asks_a_brand_box_that_extends_to_the_end_for_its_minor_version() {
  // a size of 0 and `fty`, where the second review read 12 asked for, which a major brand completes to unknown
  let to_end = [&[0, 0, 0, 0][..], b"ftyp", b"mp41"].concat();
  let cut = detected(&to_end[..7]);
  assert_eq!(
    (cut.outcome(), cut.bytes_needed()),
    (&DetectionOutcome::InsufficientData, Some(16))
  );
  for length in 12..16 {
    let mut bytes = to_end.clone();
    bytes.resize(length, 0);
    assert_eq!(detected(&bytes).outcome(), &DetectionOutcome::Unknown, "{length}");
  }
  let mut whole = to_end;
  whole.resize(16, 0);
  assert_eq!(identified(&detected(&whole)), Some((Format::Mp4, Confidence::CERTAIN)));
  // a box of a size that holds the minor version decides by its major brand alone
  let sized = [&[0, 0, 0, 16][..], b"ftyp", b"mp41"].concat();
  assert_eq!(detected(&sized[..7]).bytes_needed(), Some(12));
  assert_eq!(identified(&detected(&sized)), Some((Format::Mp4, Confidence::CERTAIN)));
}

#[test]
fn rules_out_a_brand_box_without_room_for_its_minor_version_before_the_largest_offset() {
  // a `free` box whose `largesize` leaves 12 bytes, then a box of size 0 with `mp41` alone, where the third review
  // read MP4 identified, since the end of its minor version saturated at the input's end
  let last = u64::MAX - 12;
  let free = [&[0, 0, 0, 1][..], b"free", &last.to_be_bytes()].concat();
  let to_end = [&[0, 0, 0, 0][..], b"ftyp", b"mp41"].concat();
  let sparse = Sparse(vec![(0, free.clone()), (last, to_end.clone())]);
  let detection = Prober::new().detect_source(sparse).unwrap();
  assert_eq!(detection.outcome(), &DetectionOutcome::Unknown);
  // the same box cut in its type, which no length decides, for MP4 or the family
  let near = usize::MAX - 12;
  let mut held = Held::holding(&free, Some(usize::MAX), None);
  held.hold(near, &to_end[..6]);
  let mp4 = INVENTORY.iter().position(|entry| entry.format == Format::Mp4).unwrap();
  let iso = FAMILIES
    .iter()
    .position(|entry| entry.family == Family::IsoBaseMedia)
    .unwrap();
  let judged = [judge_entry(mp4, &held), judge_family(iso, &held)].map(|judgment| judgment.unwrap().evaluation);
  assert_eq!(judged, [Evaluation::NoMatch; 2]);
}
