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

//! Every cut of every fixture gives what its signature promises (`docs/design/detection.md` sections 5.1, 5.2 and
//! 5.5), in each of the three prefix classes: the fixture's entry at its level once the signature is whole, and
//! otherwise insufficient data, whose reason is the input's end or the limit, with a length that decides beyond the cut
//! and no longer than the fixture's, and where only a forward-only source's pinned prefix cut the bytes, neither a
//! length nor a reason; or nothing where only leading boxes come before the input's end, or where a brand box has no
//! room for its minor version before the largest offset.

use std::io;

use super::fixtures::{Fixture, all};
use super::support::{detected, identified};
use crate::completeness::{Reason, ReasonKind};
use crate::detect::classify::{Classified, Hints, classify};
use crate::detect::entry::Family;
use crate::detect::evaluation::Evaluation;
use crate::detect::held::{Cut, Held};
use crate::detect::inventory::{FAMILIES, INVENTORY};
use crate::detect::judgment::{judge_entry, judge_family};
use crate::input::Refusal;
use crate::model::{Confidence, DetectionOutcome};
use crate::source::PositionalSource;
use crate::{Format, Prober};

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

/// The bytes that decide `fixture`, as a number.
fn decided(fixture: &Fixture) -> u64 {
  u64::try_from(fixture.decided).unwrap()
}

#[test]
fn gives_each_cut_by_the_input_end_what_the_signature_promises() {
  for fixture in all() {
    for cut in 0..fixture.bytes.len() {
      let label = format!("{} ({}) cut at {cut}", fixture.format, fixture.label);
      let detection = detected(&fixture.bytes[..cut]);
      if fixture.matches_nothing_at.contains(&cut) {
        assert_eq!(detection.outcome(), &DetectionOutcome::Unknown, "{label}");
      } else if cut >= fixture.decided {
        assert_eq!(
          identified(&detection),
          Some((fixture.format.clone(), fixture.confidence)),
          "{label}"
        );
      } else {
        assert_eq!(detection.outcome(), &DetectionOutcome::InsufficientData, "{label}");
        let reason = detection.insufficient_reason().map(Reason::kind);
        assert_eq!(reason, Some(&ReasonKind::TruncatedInput), "{label}");
        let needed = detection.bytes_needed().unwrap();
        assert!(
          needed > u64::try_from(cut).unwrap() && needed <= decided(&fixture),
          "{label}: {needed}"
        );
      }
    }
  }
}

/// Checks the outcome of `fixture`'s first `cut` bytes, which a limit or the pinned prefix cut as `held` holds them.
fn check_cut(fixture: &Fixture, cut: usize, held: &Held, pinned: bool) {
  let label = format!("{} ({}) cut at {cut}, pinned {pinned}", fixture.format, fixture.label);
  match classify(held, &Hints::default()) {
    Classified::Identified((entry, level)) => {
      assert!(cut >= fixture.decided, "{label}");
      assert_eq!(
        (&INVENTORY[entry].format, level.confidence()),
        (&fixture.format, fixture.confidence),
        "{label}"
      );
    }
    Classified::Insufficient { needed, reason, .. } => {
      assert!(cut < fixture.decided, "{label}");
      if pinned {
        assert_eq!((needed, reason), (None, None), "{label}");
      } else {
        assert_eq!(reason, Some(Cut::Limit(Refusal::BytesRead)), "{label}");
        let needed = needed.unwrap();
        assert!(
          needed > u64::try_from(cut).unwrap() && needed <= decided(fixture),
          "{label}: {needed}"
        );
      }
    }
    other => panic!("{label}: {other:?}"),
  }
}

#[test]
fn gives_each_cut_by_a_limit_and_by_the_pinned_prefix_what_the_signature_promises() {
  for fixture in all() {
    for cut in 0..fixture.bytes.len() {
      let prefix = &fixture.bytes[..cut];
      check_cut(&fixture, cut, &Held::holding(prefix, None, None), false);
      check_cut(&fixture, cut, &Held::holding(prefix, None, Some(cut)), true);
    }
  }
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
