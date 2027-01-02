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

//! Tracks of one segment whose `TrackNumber` is the same. A block names its track by that number alone (RFC 9559
//! sections 5.1.4.1.1 and 10), so each of them is damaged, and every number but the first in the file has a warning
//! (plan Phase 5, task 1; the gate review of plan revision 368 and the review of revision 369).

use super::cases::{details, document, header, information_element};
use super::copies::discovery;
use cc_media_probe::completeness::{DiscoveryStatus, ReasonKind};
use cc_media_probe::model::Identifier;
use cc_media_probe::{Codec, Limit, Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const TRACKS: u32 = 0x1654_AE6B;
const UNIQUE: &str = "TrackNumber: the value must be unique";
const NAMED: &str = "TrackNumber: the value must be below 2^56 for a block to name it";
/// The largest number that the header of a block can hold: eight octets of seven bits each.
const LARGEST: u64 = (1 << 56) - 1;

/// A video track of VP9 whose `TrackNumber` has those bytes, with a `TrackUID` of its own.
fn track(number: &[u8], unique: u64) -> Element {
  Element::master(
    0xAE,
    [
      Element::new(0xD7, number),
      Element::unsigned(0x73C5, unique),
      Element::unsigned(0x83, 1),
      Element::new(0x86, b"V_VP9"),
    ],
  )
}

/// The `Tracks` with an entry for each of those numbers.
fn tracks(numbers: &[&[u8]]) -> Element {
  let entries = numbers.iter().zip(23..).map(|(number, unique)| track(number, unique));
  Element::master(TRACKS, entries.collect::<Vec<_>>())
}

fn sample(numbers: &[&[u8]]) -> Vec<u8> {
  document(vec![information_element(), tracks(numbers)])
}

/// The offset and the message of each warning of a value.
fn warnings(report: &MediaReport) -> Vec<(u64, &str)> {
  let invalid = report
    .diagnostics()
    .iter()
    .filter(|entry| entry.code().as_str() == "matroska.invalid_value");
  invalid
    .map(|entry| {
      assert_eq!(entry.stream(), None);
      (entry.offset().unwrap(), entry.message())
    })
    .collect()
}

/// The streams of which discovery says that they are damaged.
fn damaged(report: &MediaReport) -> Vec<usize> {
  let reasons = discovery(report).into_iter();
  reasons
    .filter(|(kind, _)| kind == &ReasonKind::DamagedStructure)
    .map(|(_, stream)| stream.unwrap())
    .collect()
}

/// Where the `TrackNumber` of each of these entries starts in the document of `sample`, the first field behind the two
/// bytes of its entry's header. Each entry has a `TrackUID` of its own, so its bytes stand in one place.
fn offsets(bytes: &[u8], numbers: &[&[u8]]) -> Vec<u64> {
  let entries = numbers.iter().zip(23..).map(|(number, unique)| {
    let entry = track(number, unique).build().unwrap();
    let fields = &entry[2..];
    let mut places = bytes.windows(fields.len());
    places.position(|part| part == fields).unwrap() as u64
  });
  entries.collect()
}

#[test]
fn each_track_whose_number_another_one_has_is_damaged() {
  for (numbers, sharing, repeating) in [
    (&[&[1][..], &[1]][..], &[0, 1][..], &[1][..]),
    (&[&[1], &[2], &[1]], &[0, 2], &[2]),
    (&[&[1], &[1], &[1], &[2]], &[0, 1, 2], &[1, 2]),
    // The same number in more bytes, and two numbers in the falling order that a sort turns round.
    (&[&[9], &[7], &[0, 9], &[0, 0, 7]], &[0, 1, 2, 3], &[2, 3]),
    (&[&[3], &[2], &[1]], &[], &[]),
    // The largest number that a block can hold, in seven bytes and in eight.
    (&[&[0xFF; 7], &LARGEST.to_be_bytes()], &[0, 1], &[1]),
    (&[&[0xFF; 7], &[1]], &[], &[]),
  ] {
    let bytes = sample(numbers);
    let report = probe_bytes(&bytes).unwrap();
    let places = offsets(&bytes, numbers);
    let expected: Vec<(u64, &str)> = repeating.iter().map(|index| (places[*index], UNIQUE)).collect();
    assert_eq!(warnings(&report), expected, "{numbers:?}");
    assert_eq!(damaged(&report), sharing, "{numbers:?}");
    // The number stands where the file states it, in the details and in the stream, and the tracks in their order.
    for (index, number) in numbers.iter().enumerate() {
      let stored = number.iter().fold(0, |value, byte| value << 8 | u64::from(*byte));
      let (own, stream) = (details(&report).track(index).unwrap(), report.stream(index).unwrap());
      assert_eq!((own.stream_index(), own.track_number()), (index, Some(stored)));
      let native = stream.native_identifier().map(Identifier::as_str);
      assert_eq!(native, Some(stored.to_string().as_str()));
      assert_eq!(
        stream.unique_identifier().map(Identifier::as_str),
        Some((23 + index).to_string().as_str())
      );
      assert_eq!(stream.codec().codec(), Some(&Codec::Vp9));
    }
    let is_whole = sharing.is_empty() && !discovery(&report).iter().any(|(_, stream)| stream.is_some());
    assert_eq!(
      report.completeness().discovery() == &DiscoveryStatus::Complete,
      is_whole,
      "{numbers:?}"
    );
  }
}

/// A track entry can have any number but 0, and the header of a block holds none of 2^56 or more (RFC 9559 sections
/// 5.1.4.1.1 and 10). So no block names such a track, which keeps its number and is damaged alone, and which shares the
/// number with no other.
#[test]
fn a_number_that_no_block_can_hold_damages_its_track() {
  for number in [LARGEST + 1, LARGEST + 2, 1 << 63, u64::MAX] {
    let stored = number.to_be_bytes();
    let numbers: [&[u8]; 4] = [&stored, &[1], &stored, &[0xFF; 7]];
    let bytes = sample(&numbers);
    for bytes in [
      &bytes,
      &[header("webm"), bytes[header("matroska").len()..].to_vec()].concat(),
    ] {
      let report = probe_bytes(bytes).unwrap();
      let places = offsets(bytes, &numbers);
      assert_eq!(warnings(&report), [(places[0], NAMED), (places[2], NAMED)], "{number}");
      assert_eq!(damaged(&report), [0, 2], "{number}");
      for index in [0, 2] {
        assert_eq!(details(&report).track(index).unwrap().track_number(), Some(number));
        let native = report.stream(index).unwrap().native_identifier();
        assert_eq!(native.map(Identifier::as_str), Some(number.to_string().as_str()));
      }
    }
  }
}

/// A number of 0 and one of a length that no number has are none, so they repeat nothing, and each has its own fault.
#[test]
fn what_is_no_number_repeats_none() {
  for (numbers, rules) in [
    (
      [&[0][..], &[0], &[1]],
      ["TrackNumber: the value must not be 0"; 2].as_slice(),
    ),
    (
      [&[1; 9], &[1; 9], &[1]],
      &["TrackNumber: an integer must have at most 8 bytes"; 2],
    ),
    ([&[], &[1], &[2]], &["TrackNumber: the value must not be 0"]),
  ] {
    let report = probe_bytes(&sample(&numbers)).unwrap();
    let messages: Vec<&str> = warnings(&report).into_iter().map(|(_, message)| message).collect();
    assert_eq!(messages, rules, "{numbers:?}");
    assert_eq!(damaged(&report), (0..rules.len()).collect::<Vec<_>>(), "{numbers:?}");
    details(&report);
  }
}

/// Only the copy that the report takes has its numbers compared, and never with those of another copy.
#[test]
fn a_copy_that_another_replaces_shares_no_number() {
  let (shared, own) = (tracks(&[&[1], &[1]]), tracks(&[&[1], &[2]]));
  for (first, second, expected) in [
    (shared.clone(), own.clone().with_checksum(), &[][..]),
    (own, shared.clone().with_checksum(), &[0, 1]),
    (shared, tracks(&[&[1]]), &[0, 1]),
  ] {
    let report = probe_bytes(&document(vec![information_element(), first, second])).unwrap();
    assert_eq!(damaged(&report), expected);
    assert_eq!(warnings(&report).len(), expected.len() / 2);
    details(&report);
  }
}

/// A cut leaves what was read ahead of it: once the second number was, both tracks share it.
#[test]
fn a_number_read_ahead_of_a_cut_is_compared() {
  let bytes = sample(&[&[1], &[1]]);
  let second = usize::try_from(offsets(&bytes, &[&[1], &[1]])[1]).unwrap() + 3;
  for length in second - 8..bytes.len() {
    let report = probe_bytes(&bytes[..length]).unwrap();
    let is_read = length >= second;
    assert_eq!(damaged(&report), if is_read { &[0, 1][..] } else { &[] }, "{length}");
    assert_eq!(warnings(&report).len(), usize::from(is_read), "{length}");
    assert!(
      discovery(&report).contains(&(ReasonKind::TruncatedInput, None)),
      "{length}"
    );
    details(&report);
  }
}

#[test]
fn webm_says_the_same() {
  let segment = Element::master(0x1853_8067, [information_element(), tracks(&[&[1], &[1]])]);
  let report = probe_bytes(&[header("webm"), segment.build().unwrap()].concat()).unwrap();
  assert_eq!(damaged(&report), [0, 1]);
  assert_eq!(warnings(&report).len(), 1);
  details(&report);
}

/// A limit of the storage can keep the text of a number from the details, and the warning or a reason from the report. It
/// is named for each, and it never keeps two numbers from being compared.
#[test]
fn a_limit_of_the_storage_hides_no_shared_number() {
  let entry = |unique| {
    let fields = [
      Element::unsigned(0x73C5, unique),
      Element::unsigned(0x83, 1),
      Element::new(0x86, b"V_VP9"),
      // The longest text of the entry, so that a limit can refuse it alone.
      Element::unsigned(0xD7, LARGEST),
    ];
    Element::master(0xAE, fields)
  };
  let bytes = document(vec![
    information_element(),
    Element::master(TRACKS, [entry(23), entry(24)]),
  ]);
  let used = probe_bytes(&bytes).unwrap().usage().retained_data();
  // The second number is read with less than these bytes of working memory, and the report takes the rest.
  let most = 4_000;
  let retained = (0..=used)
    .step_by(17)
    .map(|limit| (Limit::RetainedData, Limits::new().with_retained_data(limit)));
  let working = (0..=most)
    .step_by(5)
    .map(|limit| (Limit::WorkingMemory, Limits::new().with_working_memory(limit)));
  let (mut without_a_number, mut without_a_warning) = (0, 0);
  for (limit, limits) in retained.chain(working) {
    let Ok(report) = Prober::new().with_limits(limits.clone()).probe_bytes(&bytes) else {
      continue;
    };
    let record = report.completeness().record();
    let tracks = details(&report).tracks();
    let lacks_one = tracks.iter().any(|track| track.track_number().is_none());
    assert!(!lacks_one || record.exhausted(&limit), "{limits:?}");
    let warned = warnings(&report).len() as u64;
    if !damaged(&report).is_empty() {
      assert_eq!(tracks.len(), 2, "{limits:?}");
      assert_eq!(warned + record.omitted_diagnostics(), 1, "{limits:?}");
      assert!(damaged(&report) == [0, 1] || record.omitted_reasons() > 0, "{limits:?}");
      without_a_number += u64::from(lacks_one);
      without_a_warning += 1 - warned;
    }
  }
  assert!(without_a_number > 0 && without_a_warning > 0);
  // The same two entries share a number, and each has one that no block can hold.
  let beyond = sample(&[&[0xFF; 8], &[0xFF; 8]]);
  for (bytes, faults) in [(&bytes, 1), (&beyond, 2)] {
    for kept in 0..=faults {
      let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
      let report = prober.probe_bytes(bytes).unwrap();
      assert_eq!(damaged(&report), [0, 1]);
      assert_eq!(report.completeness().record().omitted_diagnostics(), faults - kept);
      details(&report);
    }
  }
}

#[cfg(feature = "serde")]
mod reading {
  use super::super::explained::{FIRST, REASONS, written};
  use super::super::form::{gives, gives_with, reads};
  use super::super::interpretations::{codec, encodings, malformed_with, track};
  use super::super::warnings::omitting;
  use super::super::{cases::details, interpretations::document};
  use super::{Element, LARGEST, sample};
  use cc_media_probe::{Limits, Prober};
  use serde_json::{Value, json};

  /// What a probe gives of shared numbers beside every other fault of an entry passes the check, however many of the
  /// warnings are kept and wherever the input ends.
  #[test]
  fn shared_numbers_stand_beside_the_other_faults_of_an_entry() {
    for version in [1, 4] {
      for count in [0, 2] {
        let flags = vec![
          Element::new(0xB9, []),
          codec(),
          Element::unsigned(0x55AF, 2),
          Element::new(0x9C, [0; 9]),
        ];
        let mut entries = vec![malformed_with(vec![]), track(1, flags)];
        entries.extend(vec![track(1, vec![encodings(), Element::new(0x55AA, [0; 9])]); count]);
        let bytes = document(version, entries, vec![]);
        for kept in 0..=6 + 3 * count as u64 {
          let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
          details(&prober.probe_bytes(&bytes).unwrap());
        }
        for lost in (1..=60).step_by(4) {
          details(&Prober::new().probe_bytes(&bytes[..bytes.len() - lost]).unwrap());
        }
      }
    }
  }

  /// The reader compares no two numbers, since a damaged file can repeat one. The check holds a report of this version
  /// to the warning of each that repeats one, at a place of its own, and to the damage of each that shares one.
  #[test]
  fn the_check_asks_for_each_warning_and_each_damage() {
    let report = written(&sample(&[&[1], &[1], &[1], &[2]]));
    assert!(gives(&report));
    assert_eq!(report["diagnostics"].as_array().unwrap().len(), 2);
    for index in 0..2 {
      let mut changed = report.clone();
      changed["diagnostics"].as_array_mut().unwrap().remove(index);
      assert!(!gives(&changed), "{index}");
      assert!(gives(&omitting(&changed, 1, 0)), "{index}");
      // One element has one offset, so a warning that stands twice tells of one number.
      let other = report["diagnostics"][1 - index].clone();
      let twice = json!([other, other]);
      assert!(!gives_with(&report, &[("/diagnostics", Some(twice))]), "{index}");
    }
    // Each of the three tracks is damaged, the first one too, whose number no warning names.
    let is_damage_of =
      |entry: &Value, stream: usize| entry["reason"]["kind"] == "damaged_structure" && entry["stream"] == json!(stream);
    let reasons = report.pointer(REASONS).unwrap().as_array().unwrap();
    for stream in 0..3 {
      let others: Vec<&Value> = reasons.iter().filter(|entry| !is_damage_of(entry, stream)).collect();
      assert_eq!(others.len() + 1, reasons.len(), "{stream}");
      let is_first = |part: &str| others.iter().find(|entry| entry["part"] == part).unwrap();
      let first = json!([is_first("discovery"), is_first("headers")]);
      let changes = [(REASONS, Some(json!(others))), (FIRST, Some(first))];
      assert!(!gives_with(&report, &changes), "{stream}");
    }
    let first = json!([&reasons[0], &reasons[1]]);
    assert!(gives_with(&report, &[(FIRST, Some(first))]));
  }

  /// The reader asks nothing of a number that no block can hold, since only a damaged file has one. The check holds a
  /// report of this version to its warning and to its damage, and to neither for the largest number that a block holds.
  #[test]
  fn a_number_that_no_block_can_hold_needs_its_warning_and_its_damage() {
    let report = written(&sample(&[&[0xFF; 8], &[1]]));
    assert!(gives(&report));
    let without_a_warning = gives_with(&report, &[("/diagnostics", Some(json!([])))]);
    assert!(!without_a_warning);
    let whole = written(&sample(&[&[0xFF; 7], &[1]]));
    assert!(gives(&whole));
    for (number, is_given) in [
      (LARGEST - 1, true),
      (LARGEST, true),
      (LARGEST + 1, false),
      (u64::MAX, false),
    ] {
      let mut changed = whole.clone();
      changed["format_details"]["tracks"][0]["track_number"] = json!(number.to_string());
      changed["streams"][0]["native_identifier"] = json!(number.to_string());
      assert!(reads(&changed), "{number}");
      assert_eq!(gives(&changed), is_given, "{number}");
      // With the warning alone, the damage is still missing.
      changed["diagnostics"] = report["diagnostics"].clone();
      assert!(!gives(&changed), "{number}");
    }
  }

  /// A file whose numbers differ gives none of it, so a report that a reader takes can still be none of a probe.
  #[test]
  fn two_tracks_that_come_to_share_a_number_lack_its_warning() {
    let mut report = written(&sample(&[&[1], &[2]]));
    assert!(gives(&report));
    report["format_details"]["tracks"][1]["track_number"] = json!("1");
    report["streams"][1]["native_identifier"] = json!("1");
    assert!(reads(&report));
    assert!(!gives(&report));
  }
}
