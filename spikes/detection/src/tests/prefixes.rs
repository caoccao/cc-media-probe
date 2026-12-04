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

//! The prefix classes: every fixture, the other representations included, cut at every length by the input's end, a
//! limit and the pinned prefix, each cut held to the exact outcome that its fixture's promise gives (the review of the
//! G3.5 proposal). A decided cut gives the entry at the promised level; any other gives insufficient data with its
//! class's reason, and with the input's end or a limit a length beyond the cut and not beyond the least length at
//! which the promise decides, exactly that length from where the fixture says that the bytes read fix it; the pinned
//! prefix gives neither a length nor a reason. No cut gives another entry.
//!
//! Where the bytes read fix the fixture's own length, the public length is exact too, as the second review of the
//! proposal asked: the fixture's, or where another signature can begin the same bytes and decide sooner, the least
//! length of that signature, which `elsewhere` derives from the signatures themselves rather than from the rules.

use super::fixtures::{Fixture, Promise, all};
use super::support::{LIMIT, entry};
use crate::{Cut, Evaluation, Hints, Input, Level, Outcome, Reason, classify, evaluate_entry};

/// What the promise of `fixture` gives a cut of `length` bytes that `cut` ended: the level it is decided at, if any.
fn promised(fixture: &Fixture, cut: Cut, length: usize) -> Option<Level> {
  match &fixture.promise {
    Promise::Signature { at_end, at_limit, .. } => {
      let decided = if cut == Cut::InputEnd { *at_end } else { *at_limit };
      (length >= decided).then_some(fixture.level)
    }
    Promise::Run {
      whole, complete, held, ..
    } => {
      if length >= *complete {
        return Some(fixture.level);
      }
      let units = whole.iter().filter(|end| **end <= length).count();
      let lower = match units {
        1 => Level::Low,
        _ => Level::Medium,
      };
      (cut == Cut::InputEnd && units >= 1 && length >= *held).then_some(lower)
    }
  }
}

/// The least length beyond `length` at which the promise decides.
fn deciding(fixture: &Fixture, cut: Cut, length: usize) -> usize {
  (length.saturating_add(1)..=fixture.bytes.len())
    .find(|longer| promised(fixture, cut, *longer).is_some())
    .unwrap_or_else(|| panic!("{} ({}) never decides", fixture.name, fixture.label))
}

/// Whether a cut from `length` on asks for exactly the length that decides.
fn exact(fixture: &Fixture, length: usize) -> bool {
  let from = match &fixture.promise {
    Promise::Signature { exact_from, .. } | Promise::Run { exact_from, .. } => *exact_from,
  };
  from.is_some_and(|from| length >= from)
}

/// The magics of the signatures that can decide within eight bytes, each with the least length that decides it: TTA's
/// `TTA1`, AMR's `#!AMR\n`, RealAudio's `.ra` and `FD` with a version of two bytes, IVF's `DKIF` with a version and a
/// header length of two bytes each, Dirac's parse info prefix with its parse code, and VC-1's sequence header code
/// with its first byte.
const SHORT_MAGICS: [(&[u8], usize); 6] = [
  (b"TTA1", 4),
  (b"#!AMR\n", 6),
  (b".ra\xFD", 6),
  (b"DKIF", 8),
  (b"BBCD", 5),
  (&[0x00, 0x00, 0x01, 0x0F], 5),
];

/// The box types that decide with their header alone: a movie or media data box (MP4 and QuickTime at `Medium`), a
/// preview atom (QuickTime) and a movie fragment (the family).
const HEADER_BOXES: [&[u8]; 4] = [b"moov", b"mdat", b"pnot", b"moof"];

/// The least length at which a signature other than the fixture's can decide a cut of `bytes` by `cut`, from the
/// signatures alone: a box header of eight bytes whose size the bytes read allow (0, 1 or at least 8) and whose type
/// they can begin; a short magic that they can begin; and where the input's end cut them, a NAL-unit stream of leading
/// zero bytes, a start code and a header of one byte, which the input's end ends, or AV1's temporal delimiter and a
/// sequence header's two bytes.
fn elsewhere(bytes: &[u8], cut: Cut) -> Option<usize> {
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
    if bytes.len() < length && magic.starts_with(&bytes[..bytes.len().min(magic.len())]) {
      least.push(length);
    }
  }
  if cut == Cut::InputEnd {
    if bytes.is_empty() {
      least.push(4);
    }
    let zeros = bytes.iter().take_while(|byte| **byte == 0).count();
    if zeros == bytes.len() {
      least.push(zeros.max(2).saturating_add(2));
    } else if zeros >= 2 && bytes[zeros..] == [1] {
      least.push(bytes.len().saturating_add(1));
    }
  }
  least.into_iter().min()
}

/// What is wrong with the outcome of a cut, if anything.
fn breach(fixture: &Fixture, cut: Cut, length: usize) -> Option<String> {
  let index = entry(fixture.name);
  let input = Input::new(&fixture.bytes[..length], cut);
  let outcome = classify(&input, &Hints::default());
  let own = evaluate_entry(index, &input);
  let other_end = fixture
    .ends
    .iter()
    .find(|(end, _)| cut == Cut::InputEnd && *end == length);
  if let Some((_, level)) = other_end {
    let expected = level.map_or(Outcome::Unknown, |level| Outcome::Identified { entry: index, level });
    return (outcome != expected).then(|| format!("{outcome:?}, own {own:?}"));
  }
  if let Some(level) = promised(fixture, cut, length) {
    let identified = Outcome::Identified { entry: index, level };
    return (outcome != identified || own != Some(Evaluation::Match(level)))
      .then(|| format!("{outcome:?}, own {own:?}"));
  }
  let decides = u64::try_from(deciding(fixture, cut, length)).unwrap();
  let beyond = u64::try_from(length).unwrap();
  let (reason, needed) = match outcome {
    Outcome::InsufficientData { needed, reason } => (reason, needed),
    other => return Some(format!("{other:?}, own {own:?}")),
  };
  let Some(Evaluation::Pending(waits)) = own else {
    return Some(format!("own {own:?}"));
  };
  let fits = match cut {
    Cut::PinnedPrefix => reason.is_none() && needed.is_none(),
    Cut::InputEnd | Cut::Limit(_) => {
      let expected = match cut {
        Cut::Limit(counter) => Reason::LimitExhausted(counter),
        Cut::InputEnd | Cut::PinnedPrefix => Reason::TruncatedInput,
      };
      reason == Some(expected)
        && needed.is_some_and(|needed| needed > beyond && needed <= waits)
        && waits > beyond
        && waits <= decides
        && (!exact(fixture, length) || waits == decides)
        && (!exact(fixture, length)
          || needed
            == elsewhere(&fixture.bytes[..length], cut)
              .map_or(Some(decides), |other| Some(decides.min(u64::try_from(other).unwrap()))))
    }
  };
  (!fits).then(|| format!("needed {needed:?}, own {waits}, decides at {decides}, reason {reason:?}"))
}

/// Every cut of every fixture whose outcome breaks its promise for `cut`.
fn breaches(cut: Cut) -> Vec<String> {
  let mut found = Vec::new();
  for fixture in all() {
    for length in 0..fixture.bytes.len() {
      if let Some(wrong) = breach(&fixture, cut, length) {
        found.push(format!("{} ({}) at {length}: {wrong}", fixture.name, fixture.label));
      }
    }
  }
  found
}

#[test]
fn keeps_every_cut_by_the_input_end_to_its_promise() {
  let found = breaches(Cut::InputEnd);
  assert!(
    found.is_empty(),
    "{} breaches: {:#?}",
    found.len(),
    &found[..found.len().min(40)]
  );
}

#[test]
fn keeps_every_cut_by_a_limit_to_its_promise() {
  let found = breaches(LIMIT);
  assert!(
    found.is_empty(),
    "{} breaches: {:#?}",
    found.len(),
    &found[..found.len().min(40)]
  );
}

#[test]
fn keeps_every_cut_by_the_pinned_prefix_to_its_promise() {
  let found = breaches(Cut::PinnedPrefix);
  assert!(
    found.is_empty(),
    "{} breaches: {:#?}",
    found.len(),
    &found[..found.len().min(40)]
  );
}
