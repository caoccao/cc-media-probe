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

//! A single layout for the selected masters, their fields and the remaining
//! warnings (RFC 9559 sections 5.1.2 and 5.1.4, `consistency-check.md` section 6).

use super::cases::seek;
use super::elements::padding;
use super::explained::written;
use super::form::{gives, gives_with};
use super::interpretations::{codec, document, track};
use super::occurrences::{move_note, overlay};
use super::packing::{commentary, custom_information, segment_with};
use cc_media_probe::{Limits, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

fn position(report: &mut Value, stream: usize, note: usize, warning: usize, offset: u64) {
  report["format_details"]["tracks"][stream]["version_notes"][note]["position"]["offset"] = json!(offset);
  report["diagnostics"][warning]["offset"] = json!(offset);
}

#[test]
fn the_refusal_has_to_belong_to_a_stream_that_could_hold_the_element() {
  let first = track(1, vec![codec(), commentary()]);
  let second = track(2, vec![codec(), commentary(), Element::new(0xAA, [])]);
  let mut report = written(&document(3, vec![first, second], vec![]));
  assert_eq!(report["size"], 110);
  assert!(gives(&report));
  report["format_details"]["tracks"][1]["version_notes"]
    .as_array_mut()
    .unwrap()
    .pop();
  report["completeness"]["discovery"] = json!("incomplete");
  let record = &mut report["completeness"]["record"];
  record["exhausted"] = json!(["retained_data"]);
  record["first_stopped"] = json!([{"limit":"retained_data","part":"discovery"}]);
  for stream in [1, 0] {
    let reason =
      json!([{"part":"discovery","stream":stream,"reason":{"kind":"limit_exhausted","limit":"retained_data"}}]);
    report["completeness"]["reasons"] = reason.clone();
    report["completeness"]["record"]["first_reasons"] = reason;
    assert_eq!(gives(&report), stream == 1, "{stream} {report}");
  }
}

#[test]
fn the_competing_master_and_information_are_disjoint() {
  let entry = track(1, vec![codec(), Element::new(0xAA, []), padding(3), commentary()]);
  let mut report = written(&document(3, vec![entry], vec![]));
  assert_eq!(report["size"], 91);
  assert!(gives(&report));
  report["format_details"]["tracks"][0]["version_notes"]
    .as_array_mut()
    .unwrap()
    .remove(0);
  for offset in 30..=60 {
    report["diagnostics"][0]["offset"] = json!(offset);
    assert_eq!(gives(&report), matches!(offset, 30 | 60), "{offset} {report}");
  }
}

#[test]
fn information_can_follow_a_bad_length_only_after_its_payload() {
  let information = custom_information(vec![Element::new(0x4D80, []), Element::new(0x5741, [])]);
  let bytes = segment_with(information, vec![codec(), Element::new(0x55AF, [0; 9])]);
  let mut report = written(&bytes[..64]);
  assert!(gives(&report));
  assert_eq!(report["diagnostics"][1]["offset"], 61);
  move_note(&mut report, 50);
  report["diagnostics"][1]["offset"] = json!(50);
  assert!(!gives(&report), "{report}");
}

#[test]
fn damage_ending_an_entry_cannot_interrupt_a_valid_integer() {
  let mut bytes = document(3, vec![track(1, vec![codec(), commentary(), padding(0)])], vec![]);
  bytes[84] = 0;
  let prober = Prober::new().with_limits(Limits::new().with_diagnostics(1));
  let report = serde_json::to_value(prober.probe_bytes(&bytes).unwrap()).unwrap();
  assert_eq!(
    report["streams"][0]["header_status"]["reason"]["kind"], "damaged_structure",
    "{report}"
  );
  assert_eq!(report["completeness"]["record"]["omitted_diagnostics"], "1");
  assert!(gives(&report));
  assert!(
    !gives_with(
      &report,
      &[
        ("/format_details/tracks/0/flag_commentary", None),
        ("/streams/0/disposition/commentary", None)
      ]
    ),
    "{report}"
  );
}

#[test]
fn the_final_codec_can_force_a_wider_tracks_header() {
  let first = track(1, vec![codec(), commentary()]);
  let second = track(2, vec![Element::new(0x86, [b'X'; 63]), commentary()]);
  let mut report = written(&document(3, vec![first, second], vec![padding(40)]));
  assert!(gives(&report));
  for (start, next) in [(33, 88), (32, 87), (32, 88)] {
    move_note(&mut report, start);
    position(&mut report, 1, 0, 1, next);
    assert_eq!(gives(&report), next - start <= 55, "{start} {next} {report}");
  }
}

#[test]
fn damage_cannot_split_a_required_header() {
  let mut report = written(&document(
    3,
    vec![track(1, vec![codec(), commentary(), commentary()])],
    vec![],
  ));
  assert!(gives(&report));
  move_note(&mut report, 32);
  for offset in [31, 28] {
    report["diagnostics"][1]["offset"] = json!(offset);
    assert!(!gives(&report), "{offset} {report}");
  }
}

#[test]
fn damage_after_the_last_pin_counts_toward_the_entry_size() {
  let entry = track(1, vec![Element::new(0x86, [b'X'; 110]), commentary(), commentary()]);
  let mut report = written(&document(3, vec![entry], vec![]));
  assert!(gives(&report));
  for offset in [34, 33] {
    move_note(&mut report, offset);
    report["diagnostics"][1]["offset"] = json!(offset + 4);
    assert_eq!(gives(&report), offset == 34, "{offset} {report}");
  }
}

pub(super) fn recovered(fields: Vec<Element>) -> Value {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, 3)],
  );
  let start = (seek(1).build().unwrap().len() as u64).checked_add(1).unwrap();
  let mut body = seek(start).build().unwrap();
  body.push(0);
  body.extend(Element::master(0x1654_AE6B, [track(1, fields)]).build().unwrap());
  let segment = Element::new(0x1853_8067, body);
  written(&[header.build().unwrap(), segment.build().unwrap()].concat())
}

#[test]
fn a_recovered_master_cannot_also_be_a_flag() {
  let mut report = recovered(vec![codec(), commentary()]);
  assert!(gives(&report));
  let offset = report["format_details"]["tracks"][0]["version_notes"][0]["position"]["offset"]
    .as_u64()
    .unwrap();
  let recovery = report["diagnostics"]
    .as_array()
    .unwrap()
    .iter()
    .position(|own| own["code"] == "matroska.seek_recovery")
    .unwrap();
  for distance in 0..5 {
    report["diagnostics"][recovery]["offset"] = json!(offset - distance);
    assert!(!gives(&report), "{report}");
  }
}

#[test]
fn a_direct_child_between_mapping_fields_requires_a_second_mapping() {
  for extra in [3, 0] {
    let mut fields = vec![codec(), Element::master(0x41E4, []), overlay(), overlay()];
    if extra > 0 {
      fields.push(padding(extra - 2));
    }
    let mut report = written(&document(3, vec![track(1, fields)], vec![]));
    assert!(gives(&report));
    for (index, (identifier, offset)) in [(0x41E4, 72), (0x41E7, 75), (0x41A4, 86 + extra as u64)]
      .into_iter()
      .enumerate()
    {
      position(&mut report, 0, index, index, offset);
      let note = &mut report["format_details"]["tracks"][0]["version_notes"][index];
      note["element_identifier"] = json!(identifier.to_string());
      note["version_bound"] = json!(4);
      note["discarded"] = json!(false);
    }
    assert_eq!(gives(&report), extra == 3, "{extra} {report}");
  }
}

#[test]
fn two_streams_must_pay_for_their_own_runs_of_lost_notes() {
  let track_with_losses = |number| {
    let mut fields = vec![codec(), commentary()];
    fields.extend(vec![overlay(); 12]);
    fields.push(Element::new(0xAA, []));
    track(number, fields)
  };
  let mut report = written(&document(3, vec![track_with_losses(1), track_with_losses(2)], vec![]));
  assert!(gives(&report));
  for index in 0..=1 {
    report["format_details"]["tracks"][index]["version_notes"]
      .as_array_mut()
      .unwrap()
      .truncate(1);
  }
  report["completeness"]["discovery"] = json!("incomplete");
  report["completeness"]["record"]["first_reasons"] =
    json!([{"part":"discovery","stream":0,"reason":{"kind":"limit_exhausted","limit":"retained_data"}}]);
  for count in [2, 1] {
    let mut lost = super::warnings::omitting(&report, 0, count);
    lost["completeness"]["record"]["first_stopped"] = json!([{"limit":"retained_data","part":"discovery"}]);
    assert_eq!(gives(&lost), count == 2, "{count} {lost}");
  }
}

#[test]
fn sibling_orders_and_size_changes_round_trip_at_discovery_limits() {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, 3)],
  )
  .build()
  .unwrap();
  for length in [1, 63, 100, 105, 107, 110, 112, 127] {
    let name = Element::new(0x86, vec![b'X'; length]);
    let first = track(1, vec![commentary(), name.clone(), commentary(), overlay()]);
    let second = track(2, vec![overlay(), name, Element::new(0x55AF, [0; 9]), padding(1)]);
    let tracks = Element::master(0x1654_AE6B, [first, second]);
    let information = super::raw::information_with(vec![Element::new(0x7BA9, [0xff]), super::elements::second()]);
    for fields in [[tracks.clone(), information.clone()], [information, tracks]] {
      let segment = Element::master(0x1853_8067, fields).build().unwrap();
      let bytes = [&header[..], &segment].concat();
      for removed in [0, 1, 7, 12] {
        for limits in [
          Limits::new(),
          Limits::new().with_diagnostics(1),
          Limits::new().with_working_memory(5400),
          Limits::new().with_retained_data(5500),
        ] {
          let prober = Prober::new().with_limits(limits);
          match prober.probe_bytes(&bytes[..bytes.len() - removed]) {
            Ok(report) => {
              let value = serde_json::to_value(report).unwrap();
              assert!(gives(&value), "{length} {removed} {value}");
            }
            Err(error) => {
              let record = serde_json::to_value(error.to_record()).unwrap();
              assert!(super::bounds::is_record(&record), "{length} {removed} {record}");
            }
          }
        }
      }
    }
  }
}

#[test]
fn a_large_header_can_shift_all_the_stored_fields_past_the_last_note() {
  let header = Element::master(
    0x1A45_DFA3,
    [
      Element::new(0x4282, b"matroska"),
      Element::unsigned(0x4287, 3),
      padding(600_000),
    ],
  );
  let entry = track(1, vec![commentary(), Element::new(0x86, vec![b'X'; 700_000])]);
  let tracks = Element::master(0x1654_AE6B, [entry]);
  let information = super::raw::information_with(vec![super::elements::second()]);
  let segment = Element::master(0x1853_8067, [information, tracks]);
  let report = written(&[header.build().unwrap(), segment.build().unwrap()].concat());
  assert_eq!(
    report["format_details"]["tracks"][0]["codec_identifier"]
      .as_str()
      .unwrap()
      .len(),
    700_000
  );
  assert!(gives(&report));
}
