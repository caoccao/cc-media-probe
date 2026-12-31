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

//! Physical boundaries shared by unassigned warnings, recovered masters
//! and retained fields (RFC 9559 sections 5.1.2 and 5.1.4, JSON guide section 8).

use super::elements::{padding, second};
use super::explained::written;
use super::form::reads;
use super::interpretations::{codec, document, track};
use super::occurrences::overlay;
use super::packing::commentary;
use super::raw::information_with;
use super::siblings::recovered;
use cc_media_probe::MediaReport;
use cc_media_probe::details::FormatDetails;
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::json;

#[test]
fn both_field_orders_round_trip_when_entry_visits_exceed_the_dense_search_bound() {
  for last in [true, false] {
    let header = Element::master(
      0x1A45_DFA3,
      [
        Element::new(0x4282, b"matroska"),
        Element::unsigned(0x4287, 3),
        padding(2400),
      ],
    );
    let entries = (1..=501)
      .map(|number| {
        let mut fields = vec![
          Element::unsigned(0xD7, number),
          Element::unsigned(0x73C5, number),
          Element::unsigned(0x83, 17),
        ];
        if number == 501 {
          let mut pair = [Element::new(0x86, vec![b'X'; 4928]), commentary()];
          if last {
            pair.reverse();
          }
          fields.extend(pair);
        } else {
          fields.push(codec());
        }
        Element::master(0xAE, fields)
      })
      .collect::<Vec<_>>();
    let tracks = Element::master(0x1654_AE6B, entries);
    let segment = Element::master(0x1853_8067, [information_with(vec![second()]), tracks]);
    let bytes = [header.build().unwrap(), segment.build().unwrap()].concat();
    assert_eq!(bytes.len(), 17_906);
    let report = written(&bytes);
    assert_eq!(report["streams"].as_array().unwrap().len(), 501);
    let written = serde_json::to_string(&report).unwrap();
    let restored = serde_json::from_str::<MediaReport>(&written).unwrap();
    assert_eq!(serde_json::to_value(restored).unwrap(), report);
  }
}

#[test]
fn unassigned_value_warnings_still_split_the_available_space() {
  let entry = track(
    1,
    vec![Element::new(0x86, [b'X'; 40]), overlay(), Element::new(0x55AF, [0; 9])],
  );
  let mut report = written(&document(4, vec![entry], vec![]));
  assert_eq!(report["size"], 129);
  assert_eq!(report["diagnostics"][1]["offset"], 117);
  assert!(reads(&report), "{report}");
  for code in ["matroska.invalid_value", "text.not_decoded"] {
    report["diagnostics"][1]["code"] = json!(code);
    report["diagnostics"][1]["offset"] = json!(117);
    assert!(reads(&report), "{code} {report}");
    report["diagnostics"][1]["offset"] = json!(85);
    assert!(!reads(&report), "{code} {report}");
  }
}

#[test]
fn empty_tracks_still_share_the_segment_with_information_and_the_cluster() {
  let cluster = Element::master(0x1F43_B675, [Element::new(0xAF, []), Element::unsigned(0xE7, 0)]).with_unknown_size(1);
  let mut report = written(&document(3, vec![], vec![cluster]));
  assert_eq!(report["size"], 70);
  assert!(reads(&report), "{report}");
  let warning = report["diagnostics"]
    .as_array_mut()
    .unwrap()
    .iter_mut()
    .find(|own| own["code"] == "matroska.element_version")
    .unwrap();
  assert_eq!(warning["offset"], 65);
  warning["offset"] = json!(40);
  assert!(!reads(&report), "{report}");
}

#[test]
fn a_recovered_master_cannot_interrupt_a_track() {
  let mut report = recovered(vec![codec(), commentary(), padding(12), overlay()]);
  assert!(reads(&report), "{report}");
  let index = report["diagnostics"]
    .as_array()
    .unwrap()
    .iter()
    .position(|own| own["code"] == "matroska.seek_recovery")
    .unwrap();
  for offset in [64, 65].into_iter().chain(74..=83) {
    report["diagnostics"][index]["offset"] = json!(offset);
    assert!(!reads(&report), "{offset} {report}");
  }
}

#[test]
fn damage_must_leave_an_intact_competing_header() {
  let entry = track(
    1,
    vec![codec(), Element::new(0xAA, []), padding(3), commentary(), commentary()],
  );
  let mut report = written(&document(3, vec![entry], vec![]));
  assert_eq!(report["size"], 95);
  assert!(reads(&report));
  report["format_details"]["tracks"][0]["version_notes"]
    .as_array_mut()
    .unwrap()
    .remove(0);
  report["diagnostics"][0]["offset"] = json!(30);
  assert!(reads(&report), "{report}");
  for offset in 26..30 {
    report["diagnostics"][2]["offset"] = json!(offset);
    assert!(!reads(&report), "{offset} {report}");
  }
}

#[test]
fn a_damaged_element_cannot_also_be_a_scalar() {
  for field in [Element::unsigned(0x88, 2), Element::new(0x25_8688, [0xff])] {
    let entry = track(1, vec![codec(), field.clone(), field]);
    let mut report = written(&document(3, vec![entry], vec![]));
    assert!(reads(&report), "{report}");
    assert_eq!(report["diagnostics"][0]["offset"], 80);
    assert_eq!(report["diagnostics"][1]["code"], "matroska.damaged_structure");
    report["diagnostics"][1]["offset"] = json!(80);
    assert!(!reads(&report), "{report}");
  }
}

#[test]
fn the_next_entry_header_can_require_a_second_size_byte() {
  let second = track(2, vec![Element::new(0x86, [b'X'; 111]), commentary()]);
  let first = track(1, vec![codec(), commentary()]);
  let mut details = written(&document(3, vec![first, second], vec![]))["format_details"].clone();
  details["tracks"][0]["version_notes"][0]["position"]["offset"] = json!(82);
  for offset in [89, 88] {
    details["tracks"][1]["version_notes"][0]["position"]["offset"] = json!(offset);
    assert_eq!(
      serde_json::from_value::<FormatDetails>(details.clone()).is_ok(),
      offset == 89,
      "{offset}"
    );
  }
}

#[test]
fn a_noted_track_operation_cannot_reopen_after_a_direct_child() {
  let entry = track(
    1,
    vec![
      codec(),
      Element::master(0xE2, []),
      Element::unsigned(0x88, 2),
      padding(4),
      overlay(),
      padding(1),
    ],
  );
  let mut report = written(&document(2, vec![entry], vec![]));
  assert!(reads(&report), "{report}");
  let child = &mut report["format_details"]["tracks"][0]["version_notes"][1];
  child["element_identifier"] = json!(0xE3.to_string());
  child["version_bound"] = json!(3);
  child["discarded"] = json!(false);
  assert_eq!(report["diagnostics"][2]["offset"], 91);
  assert!(!reads(&report), "{report}");
  report["diagnostics"][1]["offset"] = json!(93);
  assert!(reads(&report), "{report}");
}
