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

//! The inputs of the fifth review of the proposal: a probe whose ambiguous candidates the ISO check of section 10
//! cannot validate, and a family that a hint ranks among the candidates of section 5.6.

use super::support::{LIMIT, SEEKABLE, entry};
use crate::{
  Beside, Counter, Cut, Ending, Family, Format, Hints, Input, Kind, Level, Outcome, Source, State, Unchecked, classify,
  detect, ending, iso, pinned_candidates, probe_source,
};

/// A box header of size `size` and type `name`.
fn box_header(size: u32, name: &[u8]) -> Vec<u8> {
  [&size.to_be_bytes()[..], name].concat()
}

/// The entries of `names`, as candidates.
fn formats(names: &[&str]) -> Vec<Format> {
  names.iter().map(|name| Format::Entry(entry(name))).collect()
}

/// The candidates of `names`, each not checkable at `Medium` with `cause`.
fn unchecked(names: &[&str], cause: Cut) -> Vec<Unchecked> {
  formats(names)
    .into_iter()
    .map(|format| Unchecked {
      format,
      level: Level::Medium,
      cause: Some(cause),
    })
    .collect()
}

/// The ending that uses `name`, with `outranked` behind it.
fn uses(name: &str, outranked: &str) -> Ending {
  Ending::Uses {
    format: Format::Entry(entry(name)),
    beside: Beside {
      listed: Vec::new(),
      unused: vec![(Format::Entry(entry(outranked)), State::Outranked)],
      complete: true,
    },
  }
}

#[test]
fn leaves_both_candidates_not_checkable_where_the_input_cuts_their_check() {
  // The header of a media data box that declares 16 bytes: MP4 and QuickTime match, and the ISO check, which chains
  // the boxes by their sizes, meets the input's end inside the box.
  let header = box_header(16, b"mdat");
  let none = Hints::default();
  for (cut, cause) in [
    (Cut::InputEnd, Cut::InputEnd),
    (LIMIT, LIMIT),
    (Cut::PinnedPrefix, Cut::PinnedPrefix),
  ] {
    let input = Input::new(&header, cut);
    assert!(matches!(classify(&input, &none), Outcome::Ambiguous(ref found) if found.len() == 2));
    assert_eq!(
      ending(&input, &none),
      Ending::NotDetermined {
        candidates: unchecked(&["MP4", "QuickTime"], cause),
        reason: None,
      }
    );
  }
  // A file name ranks QuickTime first, and nothing else changes.
  assert_eq!(
    ending(&Input::new(&header, Cut::InputEnd), &Hints::new(None, Some("clip.mov"))),
    Ending::NotDetermined {
      candidates: unchecked(&["QuickTime", "MP4"], Cut::InputEnd),
      reason: None,
    }
  );
}

#[test]
fn uses_the_first_candidate_that_the_iso_check_validates() {
  let whole = [box_header(16, b"mdat"), vec![0; 8]].concat();
  let none = Hints::default();
  assert_eq!(
    ending(&Input::new(&whole, Cut::InputEnd), &none),
    uses("MP4", "QuickTime")
  );
  assert_eq!(
    ending(&Input::new(&whole, Cut::InputEnd), &Hints::new(None, Some("clip.mov"))),
    uses("QuickTime", "MP4")
  );
  // A movie box's header validates where the bytes after it are not read, and so does a media data box that extends
  // to the end of the file.
  let movie = box_header(100, b"moov");
  assert_eq!(ending(&Input::new(&movie, LIMIT), &none), uses("MP4", "QuickTime"));
  assert_eq!(
    ending(&Input::new(&box_header(0, b"mdat"), LIMIT), &none),
    uses("MP4", "QuickTime")
  );
  let chained = [whole.clone(), box_header(8, b"free"), box_header(100, b"moof")].concat();
  assert_eq!(ending(&Input::new(&chained, LIMIT), &none), uses("MP4", "QuickTime"));
  // The check stops where the input lacks a box header's bytes, at that box, and resumes there.
  let cut = &chained[..20];
  let checked = iso(&Input::new(cut, LIMIT), 0);
  assert_eq!(checked.state, State::NotCheckable(Some(LIMIT)));
  assert_eq!((checked.at, checked.lacked), (16, Some((20, 24))));
  assert_eq!(iso(&Input::new(&chained, LIMIT), checked.at).state, State::Validated);
}

#[test]
fn rejects_both_candidates_where_a_box_is_smaller_than_its_header() {
  let whole = [box_header(16, b"mdat"), vec![0; 8]].concat();
  let small = [whole.clone(), box_header(3, b"free")].concat();
  let large = [whole, box_header(1, b"free"), 15_u64.to_be_bytes().to_vec()].concat();
  for bytes in [small, large] {
    assert_eq!(
      ending(&Input::new(&bytes, Cut::InputEnd), &Hints::default()),
      Ending::Unknown {
        hint: None,
        rejected: formats(&["MP4", "QuickTime"])
          .into_iter()
          .map(|format| (format, Level::Medium))
          .collect(),
      }
    );
  }
}

#[test]
fn reads_a_far_box_header_for_the_check_as_the_rules_read_their_bytes() {
  // A media data box of 100,000 bytes, then a movie box's header: detection decides at the first header, and the check
  // asks the source for the second, at 100,000.
  let bytes = [box_header(100_000, b"mdat"), vec![0; 99_992], box_header(8, b"moov")].concat();
  let none = Hints::default();
  let probe = |kind: Kind, allowance: usize| -> (Ending, usize) {
    let mut source = Source::new(&bytes, kind, allowance);
    let ending = probe_source(&mut source, &none);
    (ending, source.spent())
  };
  let mut detected = Source::new(&bytes, Kind::Memory, usize::MAX);
  assert!(matches!(detect(&mut detected, &none), Outcome::Ambiguous(_)));
  // Bytes in memory copy the 8 bytes of the second header beside detection's 95.
  assert_eq!(detected.spent(), 95);
  assert_eq!(probe(Kind::Memory, usize::MAX), (uses("MP4", "QuickTime"), 103));
  // A seekable source fills the second block from its start, to the input's end: 34,472 bytes beside the first block.
  let unstated = Kind::Seekable { length_stated: false };
  for kind in [SEEKABLE, unstated] {
    assert_eq!(probe(kind, usize::MAX), (uses("MP4", "QuickTime"), 100_008));
    assert_eq!(probe(kind, 100_008), (uses("MP4", "QuickTime"), 100_008));
    let limit = Cut::Limit(Counter::BytesRead);
    let short = Ending::NotDetermined {
      candidates: unchecked(&["MP4", "QuickTime"], limit),
      reason: None,
    };
    assert_eq!(probe(kind, 100_007), (short, 100_007));
  }
  // A forward-only source's check reads its pinned prefix alone, which the second header passes.
  let pinned = Ending::NotDetermined {
    candidates: unchecked(&["MP4", "QuickTime"], Cut::PinnedPrefix),
    reason: None,
  };
  assert_eq!(probe(Kind::ForwardOnly, usize::MAX), (pinned, 95));
}

#[test]
fn ranks_a_hinted_family_by_the_hints_and_last_only_by_the_inventorys_order() {
  // Free space of 128 KiB that the pinned prefix cuts: the five entries of the family and the family wait.
  let bytes = [box_header(131_072, b"free"), vec![0; 65_528]].concat();
  let input = Input::new(&bytes, Cut::PinnedPrefix);
  let iso_family = Format::Family(Family::IsoBaseMedia);
  let entries = formats(&["MP4", "3GPP", "3GPP2", "F4V", "QuickTime"]);
  let listed = |hints: Hints| -> Vec<Format> {
    let Ending::NotDetermined { candidates, reason } = ending(&input, &hints) else {
      return Vec::new();
    };
    assert_eq!(reason, None);
    assert!(
      candidates
        .iter()
        .all(|candidate| candidate.cause == Some(Cut::PinnedPrefix))
    );
    let formats: Vec<Format> = candidates.iter().map(|candidate| candidate.format).collect();
    assert_eq!(pinned_candidates(&input, &hints), formats);
    formats
  };
  assert_eq!(listed(Hints::default()), [entries.clone(), vec![iso_family]].concat());
  assert_eq!(
    listed(Hints::new(Some(iso_family), None)),
    [vec![iso_family], entries.clone()].concat()
  );
  // A file name names an entry, which ranks ahead of the other entries, the family still last.
  assert_eq!(
    listed(Hints::new(None, Some("clip.mov"))),
    [formats(&["QuickTime", "MP4", "3GPP", "3GPP2", "F4V"]), vec![iso_family]].concat()
  );
  // The format option ranks ahead of the file name, a family as an entry.
  assert_eq!(
    listed(Hints::new(Some(iso_family), Some("clip.mov"))),
    [vec![iso_family], formats(&["QuickTime", "MP4", "3GPP", "3GPP2", "F4V"])].concat()
  );
  // The RIFF family likewise, before its form type.
  let riff = [&b"RIFF"[..], &[100, 0, 0, 0]].concat();
  let riff_family = Format::Family(Family::Riff);
  assert_eq!(
    pinned_candidates(
      &Input::new(&riff, Cut::PinnedPrefix),
      &Hints::new(Some(riff_family), None)
    ),
    [vec![riff_family], formats(&["AVI", "WAVE"])].concat()
  );
}
