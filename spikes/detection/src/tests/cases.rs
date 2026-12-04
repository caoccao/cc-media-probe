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

//! The cases that no single fixture shows: the families, a leading ID3v2 tag, the hints, the rank of tied candidates,
//! an input that two signatures match, a signature beyond the first 64 KiB that the input's end, a limit or the pinned
//! prefix cut, and the candidates that a probe lists where the pinned prefix kept detection from deciding. The reads of
//! each source, sparse ones included, are `sources.rs`'s.

use super::fixtures::{fixture, tag};
use super::support::{LIMIT, LIMIT_EXHAUSTED, detect, entry};
use crate::{
  Candidate, Cut, Family, Format, HintOrigin, Hints, Input, Level, Outcome, Reason, classify, entry_of_file_name,
  pinned_candidates, rank,
};

/// The outcome of `bytes` ended by `cut`, without hints.
fn ended(bytes: &[u8], cut: Cut) -> Outcome {
  classify(&Input::new(bytes, cut), &Hints::default())
}

#[test]
fn gives_the_iso_family_for_a_media_segment_or_an_unlisted_brand() {
  let fragment = [&[0, 0, 0, 24][..], b"moof", &[0; 16]].concat();
  assert_eq!(detect(&fragment), Outcome::FamilyOnly(Family::IsoBaseMedia));
  let segment = [&[0, 0, 0, 24][..], b"styp", b"msdh", &[0; 4], b"msdh", b"dash"].concat();
  assert_eq!(detect(&segment), Outcome::FamilyOnly(Family::IsoBaseMedia));
}

#[test]
fn reads_the_entries_that_allow_a_tag_after_it_and_no_other() {
  let after = |name: &str| [tag(300), fixture(name)].concat();
  assert_eq!(detect(&after("AVI")), Outcome::Unknown);
  assert_eq!(detect(&after("AC-3")), Outcome::Unknown);
  let footer = [&b"ID3"[..], &[4, 0, 0x10, 0, 0, 0, 0], &[0; 10], &fixture("FLAC")].concat();
  assert_eq!(
    detect(&footer),
    Outcome::Identified {
      entry: entry("FLAC"),
      level: Level::Certain
    }
  );
}

#[test]
fn waits_for_a_tag_that_the_bytes_read_cut_short() {
  let bytes = [tag(70_000), fixture("MPEG audio")].concat();
  // The least that decides after a tag header's six bytes: a tag of no frames, then TTA's four.
  assert_eq!(
    ended(&bytes[..6], Cut::InputEnd),
    Outcome::InsufficientData {
      needed: Some(14),
      reason: Some(Reason::TruncatedInput)
    }
  );
  assert_eq!(
    ended(&bytes[..65_536], LIMIT),
    Outcome::InsufficientData {
      needed: Some(70_014),
      reason: Some(LIMIT_EXHAUSTED)
    }
  );
  assert_eq!(
    ended(&bytes[..65_536], Cut::PinnedPrefix),
    Outcome::InsufficientData {
      needed: None,
      reason: None
    }
  );
}

#[test]
fn lists_every_entry_that_waits_at_the_pinned_prefix_as_a_candidate() {
  let bytes = [tag(70_000), fixture("MPEG audio")].concat();
  let pinned = Input::new(&bytes[..65_536], Cut::PinnedPrefix);
  let names = |hints: Hints| -> Vec<Format> { pinned_candidates(&pinned, &hints) };
  let formats = |names: &[&str]| -> Vec<Format> { names.iter().map(|name| Format::Entry(entry(name))).collect() };
  assert_eq!(
    names(Hints::default()),
    formats(&["FLAC", "MPEG audio", "ADTS", "ADIF", "TTA"])
  );
  assert_eq!(
    names(Hints::new(None, Some("song.mp3"))),
    formats(&["MPEG audio", "FLAC", "ADTS", "ADIF", "TTA"])
  );
  assert_eq!(
    pinned_candidates(&Input::new(&bytes[..65_536], LIMIT), &Hints::default()),
    []
  );
  let riff = [&b"RIFF"[..], &[100, 0, 0, 0]].concat();
  assert_eq!(
    pinned_candidates(&Input::new(&riff, Cut::PinnedPrefix), &Hints::default()),
    [
      Format::Entry(entry("AVI")),
      Format::Entry(entry("WAVE")),
      Format::Family(Family::Riff)
    ]
  );
}

#[test]
fn decides_a_signature_beyond_the_first_64_kibibytes_by_each_prefix_class() {
  let offset: u32 = 70_000;
  let mut bytes = [b"FLV".as_slice(), &[1, 5], &offset.to_be_bytes()].concat();
  bytes.resize(70_004, 0);
  bytes.extend([9; 11]);
  let flv = entry("FLV");
  assert_eq!(
    detect(&bytes),
    Outcome::Identified {
      entry: flv,
      level: Level::Certain
    }
  );
  assert_eq!(
    ended(&bytes[..65_536], LIMIT),
    Outcome::InsufficientData {
      needed: Some(70_004),
      reason: Some(LIMIT_EXHAUSTED)
    }
  );
  let pinned = Input::new(&bytes[..65_536], Cut::PinnedPrefix);
  assert_eq!(
    classify(&pinned, &Hints::default()),
    Outcome::InsufficientData {
      needed: None,
      reason: None
    }
  );
  assert_eq!(pinned_candidates(&pinned, &Hints::default()), [Format::Entry(flv)]);
}

#[test]
fn ranks_an_input_that_two_signatures_match() {
  let mut bytes = Vec::new();
  for continuity in 0..5_u8 {
    let prefix: &[u8] = if continuity == 0 { b"TTA1" } else { &[0; 4] };
    bytes.extend(prefix);
    bytes.extend([0x47, 0x40, 0x00, 0x10 | continuity]);
    bytes.extend([0xFF; 184]);
  }
  let candidates = vec![
    Candidate {
      entry: entry("TTA"),
      level: Level::Certain,
    },
    Candidate {
      entry: entry("MPEG transport stream"),
      level: Level::High,
    },
  ];
  assert_eq!(detect(&bytes), Outcome::Ambiguous(candidates.clone()));
  let hinted = classify(&Input::new(&bytes, Cut::InputEnd), &Hints::new(None, Some("clip.m2ts")));
  assert_eq!(hinted, Outcome::Ambiguous(candidates));
}

#[test]
fn gives_a_hint_only_where_the_bytes_allow_nothing() {
  let noise = vec![0x5A; 64];
  let hinted = |format: Option<Format>, name: Option<&str>| {
    classify(&Input::new(&noise, Cut::InputEnd), &Hints::new(format, name))
  };
  assert_eq!(hinted(None, None), Outcome::Unknown);
  assert_eq!(
    hinted(None, Some("menu.BTN")),
    Outcome::HintOnly {
      format: Format::Entry(entry("VobButtons")),
      origin: HintOrigin::FileName
    }
  );
  let matroska = Format::Entry(entry("Matroska"));
  assert_eq!(
    hinted(Some(matroska), Some("menu.btn")),
    Outcome::HintOnly {
      format: matroska,
      origin: HintOrigin::FormatOption
    }
  );
  let riff = Format::Family(Family::Riff);
  assert_eq!(
    hinted(Some(riff), Some("clip.avi")),
    Outcome::HintOnly {
      format: riff,
      origin: HintOrigin::FormatOption
    }
  );
  let identified = classify(
    &Input::new(&fixture("WebM"), Cut::InputEnd),
    &Hints::new(Some(matroska), Some("a.mkv")),
  );
  assert_eq!(
    identified,
    Outcome::Identified {
      entry: entry("WebM"),
      level: Level::Certain
    }
  );
}

#[test]
fn names_one_entry_for_each_extension() {
  assert_eq!(entry_of_file_name("song.aac"), Some(entry("ADTS")));
  assert_eq!(entry_of_file_name("film.M2TS"), Some(entry("MPEG transport stream")));
  assert_eq!(entry_of_file_name("audio.thd+ac3"), Some(entry("TrueHD")));
  assert_eq!(entry_of_file_name("archive.tar"), None);
  assert_eq!(entry_of_file_name("no_extension"), None);
  let mut seen = std::collections::BTreeMap::new();
  for (index, item) in crate::INVENTORY.iter().enumerate() {
    for extension in item.extensions {
      seen.entry(*extension).or_insert_with(Vec::new).push(index);
    }
  }
  let shared: Vec<_> = seen.iter().filter(|(_, entries)| entries.len() > 1).collect();
  assert_eq!(format!("{shared:?}"), r#"[("aac", [21, 22])]"#);
}

#[test]
fn ranks_tied_candidates_by_the_hints_then_the_inventory_order() {
  let candidate = |name: &str, level: Level| Candidate {
    entry: entry(name),
    level,
  };
  let candidates = [
    candidate("H.265", Level::Low),
    candidate("H.264", Level::Low),
    candidate("AC-3", Level::Medium),
  ];
  let ranked = |hints: Hints| {
    let mut ranked = candidates;
    rank(&mut ranked, &hints);
    ranked.map(|candidate| crate::INVENTORY[candidate.entry].name)
  };
  assert_eq!(ranked(Hints::default()), ["AC-3", "H.264", "H.265"]);
  assert_eq!(ranked(Hints::new(None, Some("clip.hevc"))), ["AC-3", "H.265", "H.264"]);
  assert_eq!(
    ranked(Hints::new(Some(Format::Entry(entry("H.264"))), Some("clip.hevc"))),
    ["AC-3", "H.264", "H.265"]
  );
  assert_eq!(
    ranked(Hints::new(Some(Format::Family(Family::Riff)), Some("clip.hevc"))),
    ["AC-3", "H.265", "H.264"]
  );
}

#[test]
fn asks_an_empty_input_for_the_least_length_of_any_signature() {
  // TTA's magic, a NAL unit after a start code, and a temporal delimiter with a sequence header each take four bytes.
  assert_eq!(
    detect(&[]),
    Outcome::InsufficientData {
      needed: Some(4),
      reason: Some(Reason::TruncatedInput)
    }
  );
}
