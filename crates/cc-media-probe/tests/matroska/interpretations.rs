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

//! Evidence shared by entry defaults, identities and warning offsets (`consistency-check.md` section 6, RFC 9559
//! section 5.1.4.1).

use super::bounds::is_record;
use super::elements::{rate, second};
use super::explained::written;
use super::form::{gives, gives_with};
use super::raw::information_with;
use super::sources::Unmeasured;
use super::warnings::omitting;
use cc_media_probe::{Limits, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

pub(super) fn track(number: u64, fields: Vec<Element>) -> Element {
  let mut children = vec![
    Element::unsigned(0xD7, number),
    Element::unsigned(0x73C5, 1),
    Element::unsigned(0x83, 17),
  ];
  children.extend(fields);
  Element::master(0xAE, children)
}

/// So many entries with those `fields`, whose numbers go up from `first`, since each track has one of its own.
pub(super) fn numbered(first: u64, count: usize, fields: &[Element]) -> Vec<Element> {
  let numbers = (first..).take(count);
  numbers.map(|number| track(number, fields.to_vec())).collect()
}

pub(super) fn document(version: u64, entries: Vec<Element>, extras: Vec<Element>) -> Vec<u8> {
  with_information(version, entries, extras, vec![second()])
}

pub(super) fn with_information(
  version: u64,
  entries: Vec<Element>,
  extras: Vec<Element>,
  fields: Vec<Element>,
) -> Vec<u8> {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, version)],
  );
  let mut elements = vec![information_with(fields), Element::master(0x1654_AE6B, entries)];
  elements.extend(extras);
  let segment = Element::master(0x1853_8067, elements);
  [header.build().unwrap(), segment.build().unwrap()].concat()
}

pub(super) fn codec() -> Element {
  Element::new(0x86, b"X_TEST")
}

pub(super) fn encodings() -> Element {
  Element::new(0x6D80, [])
}

#[test]
fn an_unfamiliar_kind_only_leaves_applicability_open() {
  for (field, identifier) in [("default", 0x88), ("forced", 0x55AA)] {
    for number in [Some(2), Some(0), Some(1), None] {
      let flag = number.map_or_else(
        || Element::new(identifier, [0; 9]),
        |number| Element::unsigned(identifier, number),
      );
      let entry = track(1, vec![codec(), flag]);
      let mut report = written(&document(4, vec![entry], vec![]));
      report["streams"][0]["kind"] = json!("future_kind");
      report["streams"][0].as_object_mut().unwrap().remove("subtitle");
      let path = format!("/streams/0/disposition/{field}");
      assert!(gives_with(&report, &[(&path, None)]));
      for value in [true, false] {
        assert_eq!(
          gives_with(&report, &[(&path, Some(json!(value)))]),
          number == Some(u64::from(value))
        );
      }
    }
  }
}

#[test]
fn the_same_entry_supplies_the_default_and_lacks_the_codec() {
  for count in [1, 10, 11] {
    let entries = numbered(1, count, &[encodings(), Element::new(0xEC, [0; 20])]);
    let mut report = written(&document(1, entries, vec![]));
    assert!(gives(&report));
    let warnings = report["diagnostics"].as_array_mut().unwrap();
    assert_eq!(warnings.len(), count);
    assert_eq!(warnings.pop().unwrap()["code"], "matroska.missing_element");
    assert!(!gives(&report), "{count}");
    assert!(gives(&omitting(&report, 1, 0)));
  }
}

#[test]
fn a_tags_shortfall_cannot_turn_a_refused_text_into_an_interruption() {
  let limits = Limits::new().with_working_memory(30_000);
  let prober = Prober::new().with_limits(limits);
  for extra in [vec![], vec![Element::new(0x1254_C367, [])]] {
    let entry = track(1, vec![encodings(), Element::new(0x86, vec![b'x'; 40_000])]);
    let bytes = document(4, vec![entry], extra);
    let report = serde_json::to_value(prober.probe_bytes(&bytes).unwrap()).unwrap();
    assert_eq!(
      report["streams"][0]["header_status"]["reason"]["limit"],
      "working_memory"
    );
    assert!(!gives_with(&report, &[("/format_details/tracks/0/flag_lacing", None)]));
  }
}

pub(super) fn failure(bytes: &[u8]) -> Value {
  let error = Prober::new()
    .probe_source(Unmeasured { bytes, fail: true })
    .unwrap_err();
  serde_json::to_value(error.to_record()).unwrap()
}

fn malformed_identity() -> Element {
  malformed_with(vec![])
}

pub(super) fn malformed_with(extra: Vec<Element>) -> Element {
  Element::master(
    0xAE,
    [
      Element::new(0x73C5, [0; 9]),
      Element::unsigned(0xD7, 1),
      Element::unsigned(0x83, 17),
      codec(),
    ]
    .into_iter()
    .chain(extra)
    .collect::<Vec<_>>(),
  )
}

#[test]
fn identity_and_flag_lengths_need_separate_places_before_a_failure() {
  let last = track(
    2,
    vec![encodings(), Element::new(0xEC, [0; 18]), Element::new(0x9C, [0; 9])],
  );
  let bytes = document(1, vec![malformed_identity(), last], vec![]);
  let mut record = failure(&bytes);
  assert!(is_record(&record), "{record}");
  for fewer in 1..=9 {
    record["offset"] = json!(bytes.len() - fewer);
    assert!(!is_record(&record), "{record}");
  }
}

#[test]
fn damage_is_required_when_only_a_whole_entry_explains_the_warnings() {
  let prober = Prober::new().with_limits(Limits::new().with_working_memory(30_000));
  let long = |identifier| Element::new(identifier, vec![b'x'; 40_000]);
  let entry = track(1, vec![encodings(), long(0x86), Element::new(0x9C, [0; 9])]);
  let tags = Element::new(0x1254_C367, []);
  let bytes = with_information(1, vec![entry], vec![tags], vec![second(), long(0x7BA9)]);
  let mut report = serde_json::to_value(prober.probe_bytes(&bytes).unwrap()).unwrap();
  assert!(gives(&report));
  let reasons = report["completeness"]["reasons"].as_array_mut().unwrap();
  let count = reasons.len();
  reasons.retain(|reason| reason["reason"]["kind"] != "damaged_structure" || reason["stream"] != 0);
  assert_eq!(reasons.len() + 1, count, "{report}");
  assert!(!gives(&report), "{report}");
  let record = &mut report["completeness"]["record"];
  record["omitted_reasons"] = json!("1");
  record["exhausted"].as_array_mut().unwrap().push(json!("retained_data"));
  assert!(gives(&report), "{report}");
  // An omitted reason cannot explain both the flag and the unread encodings.
  report["completeness"]["reasons"]
    .as_array_mut()
    .unwrap()
    .retain(|reason| reason["reason"]["kind"] != "unsupported_structure" || reason["stream"] != 0);
  assert!(!gives(&report), "{report}");
  report["completeness"]["record"]["omitted_reasons"] = json!("2");
  assert!(gives(&report), "{report}");
}

#[test]
fn a_surviving_half_keeps_its_position_beside_an_unrelated_value() {
  let first = track(1, vec![codec()]);
  let second = track(2, vec![codec(), Element::unsigned(0x55AF, 2)]);
  let negative = Element::new(0x4489, (-1.0_f64).to_be_bytes());
  let bytes = with_information(
    3,
    vec![first, second],
    vec![],
    vec![Element::new(0xEC, [0; 20]), negative],
  );
  for index in [2, 1] {
    let mut report = omitting(&written(&bytes), 1, 0);
    report["diagnostics"].as_array_mut().unwrap().remove(index);
    assert!(gives(&report));
    report["diagnostics"][1]["offset"] = json!(32);
    report["format_details"]["tracks"][1]["version_notes"][0]["position"]["offset"] = json!(32);
    if index == 1 {
      report["diagnostics"][0]["offset"] = json!(44);
    }
    assert!(!gives(&report), "{report}");
  }
}

#[test]
fn both_interpretations_start_behind_the_preceding_entry() {
  for cut in [true, false] {
    let first = track(1, vec![codec()]);
    let flag = if cut {
      Element::new(0xB9, [])
    } else {
      Element::new(0x9C, [0; 9])
    };
    let last = track(2, vec![encodings(), flag, Element::new(0xEC, [0; 20])]);
    let mut report = written(&document(1, vec![first, last], vec![]));
    if cut {
      let warnings = report["diagnostics"].as_array_mut().unwrap();
      warnings.retain(|own| own["code"] != "matroska.missing_element");
    } else {
      // Move the master along with its child. Its earliest start follows
      // the first entry, two bytes ahead of the first possible child.
      report["diagnostics"][1]["offset"] = json!(50);
      // The old child at 95 leaves only 22 bytes for Info after Tracks.
      assert!(!gives(&report));
      report["diagnostics"][0]["offset"] = json!(52);
    }
    assert!(gives(&report), "{report}");
    for offset in [32, 51, 52] {
      report["diagnostics"][0]["offset"] = json!(offset);
      if cut {
        report["format_details"]["tracks"][1]["version_notes"][0]["position"]["offset"] = json!(offset);
      }
      assert_eq!(gives(&report), offset == 52, "{report}");
    }
  }
}

#[test]
fn a_malformed_identity_moves_the_first_possible_child_of_the_next_entry() {
  let last = track(2, vec![codec(), Element::unsigned(0x55AF, 1)]);
  let mut report = written(&document(3, vec![malformed_identity(), last], vec![]));
  assert!(gives(&report));
  report["diagnostics"][0]["offset"] = json!(32);
  for offset in [48, 59, 60] {
    report["diagnostics"][1]["offset"] = json!(offset);
    report["format_details"]["tracks"][1]["version_notes"][0]["position"]["offset"] = json!(offset);
    assert_eq!(gives(&report), offset == 60, "{report}");
  }
}

fn gives_with_first_note_at(report: &Value, offset: usize) -> bool {
  let position = "/format_details/tracks/0/version_notes/0/position/offset";
  let place = ("/diagnostics/0/offset", Some(json!(offset)));
  gives_with(report, &[place, (position, Some(json!(offset)))])
}

#[test]
fn an_early_entry_leaves_room_for_the_last_entry() {
  let first = track(1, vec![codec(), Element::unsigned(0x55AF, 1)]);
  let last = track(2, vec![codec()]);
  let bytes = document(3, vec![first, last], vec![]);
  let report = written(&bytes);
  for remaining in [4, 23, 24] {
    assert_eq!(
      gives_with_first_note_at(&report, bytes.len() - remaining),
      remaining == 24
    );
  }
}

#[test]
fn a_later_data_start_can_make_room_for_the_following_entry() {
  let header = Element::master(
    0x1A45_DFA3,
    [
      Element::new(0x4282, b"matroska"),
      Element::unsigned(0x4287, 3),
      Element::new(0xEC, [0; 68]),
    ],
  );
  for last in [track(2, vec![codec()]), malformed_identity()] {
    let first = track(3, vec![codec(), Element::unsigned(0x55AF, 1)]);
    let tracks = Element::master(0x1654_AE6B, [first, last]);
    let segment = Element::master(0x1853_8067, [information_with(vec![second()]), tracks]);
    let bytes = [header.build().unwrap(), segment.build().unwrap()].concat();
    assert!(gives(&written(&bytes)));
  }
}

#[test]
fn an_empty_enabled_flag_can_widen_either_parent() {
  for (length, size, earliest) in [(111, 163, 33), (113, 166, 34)] {
    let identifier = Element::new(0x86, vec![b'X'; length]);
    let entry = track(1, vec![Element::new(0xB9, []), identifier]);
    let report = written(&document(1, vec![entry], vec![]));
    assert!(gives_with(&report, &[rate(size)]));
    assert!(!gives_with(&report, &[rate(size - 1)]), "{length}");
    for offset in 32..=earliest {
      assert_eq!(
        gives_with_first_note_at(&report, offset),
        offset == earliest,
        "{length} {offset}"
      );
    }
  }
}

#[test]
fn a_flag_follows_both_size_fields_at_their_required_widths() {
  for (length, earliest) in [(108, 32), (109, 33), (111, 34)] {
    let identifier = Element::new(0x86, vec![b'X'; length]);
    let entry = track(1, vec![Element::unsigned(0x55AF, 1), identifier]);
    let report = written(&document(3, vec![entry], vec![]));
    for offset in 32..=earliest {
      assert_eq!(
        gives_with_first_note_at(&report, offset),
        offset == earliest,
        "{length} {offset}"
      );
    }
  }
}

#[test]
fn mixed_identity_and_flag_faults_round_trip_at_the_size_boundaries() {
  for length in [1, 84, 105, 111, 113, 126, 127] {
    for version in [1, 3, 4] {
      for count in [1, 2, 4] {
        let flags = vec![
          Element::new(0xB9, []),
          Element::new(0x86, vec![b'X'; length]),
          Element::unsigned(0x55AF, 2),
          Element::new(0x9C, [0; 9]),
        ];
        let mut entries = vec![malformed_identity(), track(2, flags)];
        entries.extend(numbered(3, count, &[encodings(), Element::new(0x55AA, [0; 9])]));
        let bytes = document(version, entries, vec![]);
        for kept in 0..=9 {
          let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
          super::cases::details(&prober.probe_bytes(&bytes).unwrap());
        }
      }
    }
  }
}

#[test]
fn a_whole_entry_has_room_before_a_source_failure_for_its_malformed_flag() {
  let entry = track(1, vec![encodings(), Element::new(0x9C, [0; 9])]);
  let bytes = document(1, vec![entry], vec![]);
  let mut record = failure(&bytes);
  assert!(is_record(&record), "{record}");
  assert_eq!(record["offset"], bytes.len());
  assert_eq!(record["partial_report"]["diagnostics"][0]["offset"], bytes.len() - 11);
  for earlier in 1..=9 {
    record["offset"] = json!(bytes.len() - earlier);
    assert!(!is_record(&record), "{record}");
  }
}

#[test]
fn a_warning_for_the_second_entry_follows_the_first() {
  for (version, number) in [(3, 1), (4, 2), (3, 2)] {
    let first = track(1, vec![codec()]);
    let earliest = 32 + first.build().unwrap().len();
    let second = track(2, vec![codec(), Element::unsigned(0x55AF, number)]);
    let report = written(&document(version, vec![first, second], vec![]));
    assert!(gives(&report));
    for position in [32, earliest - 1, earliest] {
      let mut changed = report.clone();
      if version == 3 {
        changed["format_details"]["tracks"][1]["version_notes"][0]["position"]["offset"] = json!(position);
      }
      for warning in changed["diagnostics"].as_array_mut().unwrap() {
        warning["offset"] = json!(position);
      }
      assert_eq!(gives(&changed), position == earliest, "{version} {number} {position}");
      if version == 3 && number == 2 {
        for index in 0..2 {
          let mut half = omitting(&changed, 1, 0);
          half["diagnostics"].as_array_mut().unwrap().remove(index);
          assert_eq!(gives(&half), position == earliest);
        }
      }
    }
  }
}

#[test]
fn a_surviving_version_can_belong_to_a_pair_even_with_many_possible_cuts() {
  for count in [1, 10, 11] {
    let mut entries = numbered(2, count, &[encodings()]);
    entries.push(track(1, vec![codec(), Element::unsigned(0x55AF, 2)]));
    let bytes = document(1, entries, vec![]);
    let mut report = written(&bytes);
    assert!(gives(&report));
    assert_eq!(
      report["diagnostics"].as_array_mut().unwrap().pop().unwrap()["code"],
      "matroska.invalid_value"
    );
    assert!(gives(&omitting(&report, 1, 0)), "{count}");
  }
}

#[test]
fn a_version_warning_of_an_empty_enabled_flag_costs_two_bytes() {
  for count in [0, 11] {
    let mut entries = vec![track(1, vec![codec(), Element::new(0xB9, [])])];
    entries.extend(numbered(2, count, &[]));
    let bytes = document(1, entries, vec![]);
    let report = written(&bytes);
    let size = usize::try_from(report["bit_rate"]["numerator"].as_u64().unwrap() / 8).unwrap();
    assert_eq!(report["diagnostics"][0]["code"], "matroska.element_version");
    assert!(gives_with(&report, &[rate(size)]));
    assert!(!gives_with(&report, &[rate(size - 1)]));
    assert!(!gives_with(&report, &[rate(size - 2)]));
  }
}

#[test]
fn a_warning_before_the_first_track_child_cannot_explain_its_number() {
  let entry = track(0, vec![codec(), Element::unsigned(0x88, 2)]);
  let mut report = written(&document(4, vec![entry], vec![]));
  // Moving just the number would split Tracks around Info. Put the
  // second warning immediately after that two-byte zero instead.
  assert!(!gives_with(&report, &[("/diagnostics/0/offset", Some(json!(32)))]));
  report["diagnostics"][0]["offset"] = json!(32);
  report["diagnostics"][1]["offset"] = json!(34);
  for offset in 30..=32 {
    assert_eq!(
      gives_with(&report, &[("/diagnostics/0/offset", Some(json!(offset)))]),
      offset == 32
    );
  }
}

#[test]
fn the_writer_and_reader_agree_at_every_interruption_of_the_entry() {
  let fields = [
    encodings(),
    Element::new(0xB9, []),
    Element::unsigned(0x55AF, 2),
    Element::new(0x55AA, [0; 9]),
    Element::new(0x9C, [0; 9]),
  ];
  for version in [1, 3, 4] {
    for with_codec in [true, false] {
      let mut flags = fields.to_vec();
      if with_codec {
        flags.insert(0, codec());
      }
      let first = track(1, vec![codec(), Element::unsigned(0x55AE, 1)]);
      let bytes = document(version, vec![first, track(2, flags)], vec![]);
      for end in bytes.len() - 36..=bytes.len() {
        let prefix = &bytes[..end];
        let record = failure(prefix);
        assert!(is_record(&record), "{end} {record}");
        for kept in 0..=7 {
          let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
          let report = prober.probe_bytes(prefix).unwrap();
          super::cases::details(&report);
        }
      }
    }
  }
}
