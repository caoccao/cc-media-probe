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

//! Retained fields and assigned warnings share one physical layout
//! (RFC 9559 sections 5.1.2 and 5.1.4, `consistency-check.md` section 6).

use super::bounds::is_record;
use super::elements::{padding, rate, second};
use super::explained::written;
use super::form::{gives, gives_with};
use super::given::{Verdict, verdict};
use super::interpretations::{codec, document, encodings, failure, track, with_information};
use super::occurrences::{move_note, overlay};
use super::raw::information_with;
use cc_media_probe::details::{FormatDetails, MatroskaTrackDetails};
use cc_media_probe::{Limits, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

pub(super) fn commentary() -> Element {
  Element::unsigned(0x55AF, 1)
}

fn title() -> Element {
  Element::new(0x7BA9, [0xff])
}

#[test]
fn an_early_warning_can_belong_to_an_information_copy_that_lost() {
  let zero = Element::new(0x73A4, [0; 16]);
  let last = information_with(vec![zero.clone(), title(), second()]).with_checksum();
  let first = Element::master(
    0x1549_A966,
    [zero, Element::new(0x4D80, b"Mux"), Element::new(0x5741, b"Write")],
  );
  let tracks = Element::master(0x1654_AE6B, [track(1, vec![codec(), commentary()])]);
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, 3)],
  );
  let segment = Element::master(0x1853_8067, [first, tracks, last]);
  let bytes = [header.build().unwrap(), segment.build().unwrap()].concat();
  let report = written(&bytes);
  assert_eq!(report["diagnostics"][0]["offset"], 30);
  assert!(gives(&report), "{report}");
}

#[test]
fn two_omissions_can_cover_the_length_and_the_missing_codec() {
  let entry = track(1, vec![encodings(), Element::new(0x55AA, [0; 9])]);
  let bytes = document(1, vec![entry, Element::new(0xAE, [])], vec![]);
  assert_eq!(bytes.len(), 89);
  let prober = Prober::new().with_limits(Limits::new().with_retained_data(5100).with_diagnostics(0));
  let mut report = serde_json::to_value(prober.probe_bytes(&bytes).unwrap()).unwrap();
  assert_eq!(report["completeness"]["record"]["omitted_diagnostics"], "2");
  assert!(gives(&report), "{report}");
  report["completeness"]["record"]["omitted_diagnostics"] = json!("1");
  assert!(!gives(&report));
}

#[test]
fn retained_identities_must_precede_the_unfinished_flag() {
  let bytes = document(3, vec![track(1, vec![codec(), commentary()])], vec![]);
  let mut report = written(&bytes[..83]);
  assert!(gives(&report));
  move_note(&mut report, 66);
  assert!(!gives(&report));
}

#[test]
fn the_unfinished_flag_must_reach_a_forward_source_failure() {
  let bytes = document(3, vec![track(1, vec![codec(), padding(28), commentary()])], vec![]);
  let mut record = failure(&bytes[..113]);
  assert!(is_record(&record));
  for distance in [17, 18] {
    move_note(&mut record["partial_report"], 113 - distance);
    assert_eq!(is_record(&record), distance == 17, "{distance}");
  }
}

#[test]
fn bytes_after_the_declared_end_cannot_hold_the_codec() {
  let entry = track(1, vec![Element::new(0x86, [b'X'; 41]), overlay()]);
  let mut report = written(&with_information(4, vec![entry], vec![], vec![title(), second()]));
  assert!(gives(&report));
  report["diagnostics"][0]["offset"] = json!(30);
  report["diagnostics"][1]["offset"] = json!(92);
  report["format_details"]["tracks"][0]["version_notes"][0]["position"]["offset"] = json!(92);
  for size in [122, 137, 140, 160] {
    report["size"] = json!(size);
    assert!(!gives(&report), "{size}");
  }
}

#[test]
fn every_field_needs_space_in_the_same_set_of_gaps() {
  let mut report = written(&document(3, vec![track(1, vec![codec(), commentary()])], vec![]));
  for offset in [70, 72, 71] {
    move_note(&mut report, offset);
    assert_eq!(gives(&report), offset != 71, "{offset}");
  }
}

#[test]
fn a_bad_length_does_not_consume_a_stored_field_of_the_same_size() {
  let entry = track(1, vec![Element::new(0x86, [b'X'; 10]), Element::new(0x55AA, [0; 9])]);
  let mut report = written(&document(4, vec![entry], vec![]));
  assert!(gives(&report));
  for offset in [72, 74, 73] {
    report["diagnostics"][0]["offset"] = json!(offset);
    assert_eq!(gives(&report), offset != 73, "{offset}");
  }
}

#[test]
fn the_information_header_and_fields_must_fit_as_a_unit() {
  let information = custom_information(vec![
    title(),
    Element::new(0x4D80, [b'X'; 104]),
    Element::new(0x5741, b"Write"),
    second(),
  ]);
  let mut report = written(&segment_with(information, vec![codec(), commentary()]));
  assert_eq!(report["diagnostics"][0]["offset"], 32);
  assert!(gives(&report));
  for offset in [31, 90] {
    report["diagnostics"][0]["offset"] = json!(offset);
    assert!(!gives(&report), "{offset}");
  }
}

#[test]
fn a_duplicate_cannot_start_inside_the_first_flag() {
  let mut report = written(&document(
    3,
    vec![track(1, vec![codec(), commentary(), commentary()])],
    vec![],
  ));
  assert!(gives(&report));
  assert_eq!(report["diagnostics"][1]["code"], "matroska.damaged_structure");
  for offset in 80..84 {
    report["diagnostics"][1]["offset"] = json!(offset);
    assert!(!gives(&report), "{offset}");
  }
}

#[test]
fn standalone_notes_leave_space_for_stored_values() {
  let report = written(&document(
    3,
    vec![track(1, vec![codec(), commentary(), overlay()])],
    vec![],
  ));
  let mut details = report["format_details"].clone();
  for offset in [84, 83] {
    details["tracks"][0]["version_notes"][1]["position"]["offset"] = json!(offset);
    assert_eq!(
      crate::given::is_given::<MatroskaTrackDetails>(&details["tracks"][0]),
      offset == 84
    );
    assert_eq!(crate::given::is_given::<FormatDetails>(&details), offset == 84);
  }
}

fn nested(first: bool) -> Value {
  let mut fields = vec![codec(), padding(4)];
  if first {
    fields.push(overlay());
  }
  fields.extend([Element::unsigned(0x88, 2), overlay(), padding(12)]);
  let mut report = written(&document(1, vec![track(1, fields)], vec![]));
  let notes = report["format_details"]["tracks"][0]["version_notes"]
    .as_array_mut()
    .unwrap();
  for (note, identifier) in notes.iter_mut().zip([0x53B8, 0x53C0]) {
    note["element_identifier"] = json!(identifier.to_string());
    note["version_bound"] = json!(3);
    note["discarded"] = json!(false);
  }
  report
}

#[test]
fn a_direct_child_must_leave_room_for_the_next_parent() {
  let mut report = nested(false);
  for offset in [91, 89] {
    report["format_details"]["tracks"][0]["version_notes"][0]["position"]["offset"] = json!(offset);
    report["diagnostics"][1]["offset"] = json!(offset);
    assert_eq!(gives(&report), offset == 91, "{offset} {report}");
  }
}

#[test]
fn an_assigned_direct_child_closes_a_singleton_parent() {
  let report = nested(true);
  assert!(!gives(&report), "{report}");
}

#[test]
fn the_actual_segment_start_can_supply_the_last_gap() {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, 3)],
  );
  for width in 1..=8 {
    for length in [1, 6, 9, 40, 107, 130] {
      let information = information_with(vec![title(), second()]);
      let entry = track(1, vec![commentary(), Element::new(0x86, vec![b'X'; length])]);
      let tracks = Element::master(0x1654_AE6B, [entry]);
      for elements in [[tracks.clone(), information.clone()], [information, tracks]] {
        let segment = Element::master(0x1853_8067, elements);
        let Ok(payload) = segment.with_size_length(width).build() else {
          continue;
        };
        let report = written(&[header.clone().build().unwrap(), payload].concat());
        assert!(gives(&report), "{width} {length} {report}");
      }
    }
  }
}

#[test]
fn an_omitted_length_warning_can_precede_a_field_read_before_the_cut() {
  let entry = track(
    1,
    vec![
      codec(),
      Element::new(0x55AF, [0; 9]),
      Element::unsigned(0x88, 1),
      padding(0),
    ],
  );
  let bytes = document(3, vec![entry], vec![]);
  for limit in 0..=2 {
    let report = Prober::new()
      .with_limits(Limits::new().with_diagnostics(limit))
      .probe_bytes(&bytes[..bytes.len() - 1])
      .unwrap();
    let value = serde_json::to_value(report).unwrap();
    assert!(gives(&value), "{limit} {value}");
  }
}

#[test]
fn the_first_viable_layout_suffices_on_both_sides_of_the_search_bound() {
  for length in [100_000, 500_000, 600_000] {
    let entry = track(1, vec![codec(), commentary(), padding(length)]);
    let header = Element::master(
      0x1A45_DFA3,
      [
        Element::new(0x4282, b"matroska"),
        Element::unsigned(0x4287, 3),
        padding(length),
      ],
    );
    let tracks = Element::master(0x1654_AE6B, [entry]);
    let segment = Element::master(0x1853_8067, [information_with(vec![second()]), tracks]);
    let report = written(&[header.build().unwrap(), segment.build().unwrap()].concat());
    assert_eq!(
      report["format_details"]["tracks"][0]["version_notes"]
        .as_array()
        .unwrap()
        .len(),
      1
    );
    assert!(gives(&report));
  }
}

#[test]
fn a_valid_unfinished_flag_declares_at_least_one_payload_byte() {
  let bytes = document(3, vec![track(1, vec![codec(), commentary()])], vec![]);
  let report = written(&bytes[..83]);
  assert!(gives_with(&report, &[rate(59)]));
  assert!(!gives_with(&report, &[rate(58)]));
  // A cut inside a longer payload still requires at least one
  // declared byte beyond the last byte reached.
  let bytes = document(3, vec![track(1, vec![codec(), Element::new(0x55AF, [0; 8])])], vec![]);
  for end in 83..91 {
    let report = written(&bytes[..end]);
    assert!(gives_with(&report, &[rate(end - 25 + 1)]));
    assert!(!gives_with(&report, &[rate(end - 25)]));
  }
}

#[test]
fn even_empty_default_flags_must_precede_the_unfinished_flag() {
  for identifier in [0x88, 0x55AA, 0x9C, 0xB9] {
    let bytes = document(
      3,
      vec![track(1, vec![codec(), Element::new(identifier, []), commentary()])],
      vec![],
    );
    let mut report = written(&bytes[..bytes.len() - 1]);
    assert!(gives(&report));
    move_note(&mut report, 80);
    assert!(!gives(&report), "{identifier:x}");
  }
}

pub(super) fn custom_information(fields: Vec<Element>) -> Element {
  Element::master(0x1549_A966, fields)
}

pub(super) fn segment_with(information: Element, fields: Vec<Element>) -> Vec<u8> {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, 3)],
  );
  let tracks = Element::master(0x1654_AE6B, [track(1, fields)]);
  let segment = Element::master(0x1853_8067, [information, tracks]);
  [header.build().unwrap(), segment.build().unwrap()].concat()
}

#[test]
fn the_information_cannot_follow_an_unfinished_flag() {
  let information = custom_information(vec![Element::new(0x4D80, []), Element::new(0x5741, [])]);
  let bytes = segment_with(information, vec![codec(), commentary()]);
  let mut report = written(&bytes[..64]);
  assert!(gives(&report));
  assert_eq!(report["diagnostics"][0]["offset"], 61, "{report}");
  move_note(&mut report, 50);
  assert!(!gives(&report), "{report}");
}

#[test]
fn an_indivisible_codec_can_widen_both_track_headers() {
  let entry = track(
    1,
    vec![overlay(), padding(16), overlay(), Element::new(0x86, [b'X'; 101])],
  );
  let mut report = written(&document(3, vec![entry], vec![padding(8)]));
  assert!(gives(&report));
  for start in [34, 33, 32] {
    move_note(&mut report, start);
    report["format_details"]["tracks"][0]["version_notes"][1]["position"]["offset"] = json!(start + 21);
    report["diagnostics"][1]["offset"] = json!(start + 21);
    assert_eq!(gives(&report), start == 34, "{start} {report}");
  }
}

#[test]
fn the_muxing_application_can_widen_the_information_header() {
  let information = custom_information(vec![
    title(),
    padding(22),
    Element::new(0x73A4, [0; 16]),
    Element::new(0x4D80, [b'X'; 78]),
    Element::new(0x5741, b"Write"),
    second(),
  ]);
  let mut report = written(&segment_with(information, vec![codec(), commentary()]));
  assert!(gives(&report));
  report["format_details"]["tracks"][0]["version_notes"][0]["position"]["offset"] = json!(203);
  report["diagnostics"][2]["offset"] = json!(203);
  for start in [31, 30] {
    report["diagnostics"][0]["offset"] = json!(start);
    report["diagnostics"][1]["offset"] = json!(start + 28);
    assert_eq!(gives(&report), start == 31, "{start} {report}");
  }
}

#[test]
fn a_duplicate_warning_cannot_split_a_codec_identifier() {
  let entry = track(1, vec![Element::new(0x86, [b'X'; 40]), commentary(), commentary()]);
  let mut report = written(&document(3, vec![entry], vec![]));
  assert!(gives(&report));
  assert_eq!(report["diagnostics"][1]["offset"], 118);
  report["diagnostics"][1]["offset"] = json!(85);
  assert!(!gives(&report));
}

#[test]
fn a_lost_outer_note_also_needs_room_for_a_competing_master_or_a_refusal() {
  for first in [false, true] {
    let obsolete = Element::new(0xAA, []);
    let pair = if first {
      [obsolete, commentary()]
    } else {
      [commentary(), obsolete]
    };
    let mut fields = vec![codec()];
    fields.extend(pair);
    let mut report = written(&document(3, vec![track(1, fields)], vec![]));
    assert!(gives(&report));
    report["format_details"]["tracks"][0]["version_notes"]
      .as_array_mut()
      .unwrap()
      .remove(usize::from(!first));
    assert!(!gives(&report), "{first} {report}");
    let mut refused = report.clone();
    refused["completeness"]["discovery"] = json!("incomplete");
    let reason = json!([{"part":"discovery","stream":0,"reason":{"kind":"limit_exhausted","limit":"retained_data"}}]);
    refused["completeness"]["reasons"] = reason.clone();
    refused["completeness"]["record"]["first_reasons"] = reason;
    refused["completeness"]["record"]["exhausted"] = json!(["retained_data"]);
    refused["completeness"]["record"]["first_stopped"] = json!([{"limit":"retained_data","part":"discovery"}]);
    assert!(gives(&refused), "{first} {refused}");
  }
}

#[test]
fn standalone_format_details_reserve_the_end_of_the_previous_tracks_last_note() {
  let entries = vec![
    track(1, vec![codec(), commentary()]),
    track(2, vec![codec(), commentary()]),
  ];
  let mut details = written(&document(3, entries, vec![]))["format_details"].clone();
  assert!(crate::given::is_given::<FormatDetails>(&details));
  let first = details["tracks"][0]["version_notes"][0]["position"]["offset"]
    .as_u64()
    .unwrap();
  for offset in 80..84 {
    details["tracks"][1]["version_notes"][0]["position"]["offset"] = json!(offset);
    let own = if offset > first {
      Verdict::Later
    } else {
      Verdict::Malformed
    };
    assert_eq!(verdict::<FormatDetails>(&details), own, "{offset}");
  }
}

#[test]
fn an_empty_flag_can_stop_at_the_warning_before_any_value_is_recorded() {
  let bytes = document(3, vec![track(1, vec![codec(), Element::new(0x55AF, [])])], vec![]);
  let mut stopped = false;
  for limit in (3_600..=5_200).step_by(80) {
    let prober = Prober::new().with_limits(Limits::new().with_working_memory(limit));
    let Ok(report) = prober.probe_bytes(&bytes) else {
      continue;
    };
    let report = serde_json::to_value(report).unwrap();
    let track = &report["format_details"]["tracks"][0];
    stopped |= track["version_notes"][0].is_object() && track.get("flag_commentary").is_none();
    assert!(gives(&report), "{limit} {report}");
  }
  assert!(stopped);
}

#[test]
fn a_version_warning_can_belong_to_a_cluster_on_either_side_of_tracks() {
  let information = information_with(vec![second()]);
  let tracks = Element::master(0x1654_AE6B, [track(1, vec![codec(), commentary()])]);
  let cluster = Element::master(0x1F43_B675, [Element::new(0xAF, []), Element::unsigned(0xE7, 0)]).with_unknown_size(1);
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, 3)],
  );
  for siblings in [[cluster.clone(), tracks.clone()], [tracks, cluster]] {
    let segment = Element::master(0x1853_8067, [vec![information.clone()], siblings.to_vec()].concat());
    let report = written(&[header.clone().build().unwrap(), segment.build().unwrap()].concat());
    assert_eq!(
      report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["code"] == "matroska.element_version")
        .count(),
      2
    );
    assert!(gives(&report), "{report}");
  }
}
