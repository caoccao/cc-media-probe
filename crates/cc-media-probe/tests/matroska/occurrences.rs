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

//! Constraints between version decisions and the other elements of the
//! selected segment (RFC 9559 sections 5.1.2 and 5.1.4, `consistency-check.md` section 6).

use super::bounds::is_record;
use super::elements::{padding, rate, second};
use super::explained::written;
use super::form::{gives, gives_with};
use super::interpretations::{codec, document, encodings, failure, numbered, track, with_information};
use super::raw::information_with;
use super::warnings::omitting;
use cc_media_probe::details::MatroskaTrackDetails;
use cc_media_probe::{Limits, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

pub(super) fn overlay() -> Element {
  Element::new(0x6FAB, [])
}

pub(super) fn move_note(report: &mut Value, offset: u64) {
  report["format_details"]["tracks"][0]["version_notes"][0]["position"]["offset"] = json!(offset);
  report["diagnostics"][0]["offset"] = json!(offset);
}

#[test]
fn the_cut_that_explains_a_missing_codec_also_requires_the_note_of_an_empty_flag() {
  // Removing the master warnings forces a cut for every missing
  // codec. The damaged default belongs to a different stream.
  for count in [1, 10, 11, 12] {
    let first = numbered(3, count, &[encodings(), Element::new(0xB9, []), padding(12)]);
    let last = track(1, vec![codec(), Element::unsigned(0x88, 2)]);
    let refused = track(2, vec![Element::new(0x86, vec![b'X'; 100_000])]);
    let entries = [first, vec![last, refused]].concat();
    let bytes = document(1, entries, vec![]);
    let prober = Prober::new().with_limits(Limits::new().with_working_memory(80_000));
    let mut report = serde_json::to_value(prober.probe_bytes(&bytes).unwrap()).unwrap();
    assert!(gives(&report));
    assert_eq!(
      report["streams"][count + 1]["header_status"]["reason"]["limit"],
      "working_memory"
    );
    for index in 0..count {
      report["format_details"]["tracks"][index]["version_notes"] = json!([]);
    }
    let warnings = report["diagnostics"].as_array_mut().unwrap();
    warnings.retain(|entry| entry["code"] != "matroska.missing_element");
    let reasons = report["completeness"]["reasons"].as_array_mut().unwrap();
    reasons.retain(|entry| entry["stream"] != count || entry["reason"]["kind"] != "damaged_structure");
    report["completeness"]["record"]["exhausted"]
      .as_array_mut()
      .unwrap()
      .push(json!("retained_data"));
    report["completeness"]["record"]["omitted_reasons"] = json!(count.to_string());
    assert!(!gives(&report), "{count}");
    report["completeness"]["record"]["omitted_reasons"] = json!((count + 1).to_string());
    assert!(gives(&report), "{count}");
  }
}

#[test]
fn an_assigned_ordinary_warning_also_bounds_the_selected_entry() {
  for mut fields in [
    vec![overlay(), overlay(), Element::unsigned(0x88, 2)],
    vec![Element::unsigned(0x88, 2), overlay(), overlay()],
  ] {
    fields.insert(0, codec());
    let mut report = written(&document(4, vec![track(1, fields)], vec![]));
    assert!(gives(&report));
    let index = usize::from(report["diagnostics"][0]["code"] == "matroska.element_version");
    report["format_details"]["tracks"][0]["version_notes"]
      .as_array_mut()
      .unwrap()
      .remove(index);
    assert!(!gives(&report));
    let mut lost = omitting(&report, 0, 1);
    lost["completeness"]["record"]["first_stopped"] = json!([{"limit":"retained_data","part":"discovery"}]);
    assert!(gives(&lost), "{lost}");
  }
}

#[test]
fn an_invalid_length_declares_more_than_the_probe_had_to_read() {
  let bytes = document(3, vec![track(1, vec![codec(), Element::new(0x55AF, [0; 9])])], vec![]);
  for missing in 1..=9 {
    let report = written(&bytes[..bytes.len() - missing]);
    assert!(gives(&report));
    for size in [59, 66, 67] {
      assert_eq!(gives_with(&report, &[rate(size)]), size == 67, "{size} {missing}");
    }
  }
}

#[test]
fn a_truncated_integer_cannot_end_before_the_observed_end() {
  let bytes = document(3, vec![track(1, vec![codec(), Element::unsigned(0x55AF, 1)])], vec![]);
  let mut report = written(&bytes[..bytes.len() - 1]);
  assert_eq!(report["size"], 83);
  assert!(gives(&report));
  move_note(&mut report, 62);
  assert!(!gives(&report));
  // With enough padding, only a one-byte difference separates a
  // possible cut from reaching every valid completion of the flag.
  let entry = track(1, vec![codec(), padding(28), Element::unsigned(0x55AF, 1)]);
  let bytes = document(3, vec![entry], vec![]);
  let mut report = written(&bytes[..bytes.len() - 1]);
  let end = report["size"].as_u64().unwrap();
  for distance in [17, 18] {
    move_note(&mut report, end - distance);
    assert_eq!(gives(&report), distance == 17);
  }
}

#[test]
fn a_duplicate_warning_establishes_traversal() {
  let flag = Element::unsigned(0x55AF, 1);
  let entry = track(1, vec![codec(), flag.clone(), flag, padding(1)]);
  let bytes = document(3, vec![entry], vec![]);
  let report = written(&bytes[..bytes.len() - 1]);
  assert_eq!(report["diagnostics"][1]["code"], "matroska.damaged_structure");
  assert!(!gives_with(
    &report,
    &[
      ("/format_details/tracks/0/flag_commentary", None),
      ("/streams/0/disposition/commentary", None)
    ]
  ));
}

#[test]
fn the_title_cannot_stand_inside_the_selected_entry() {
  let entry = track(1, vec![codec(), overlay(), padding(9), overlay()]);
  let mut report = written(&with_information(
    4,
    vec![entry],
    vec![],
    vec![second(), Element::new(0x7BA9, [0xff])],
  ));
  assert!(gives(&report));
  assert_eq!(report["diagnostics"][0]["code"], "text.not_decoded");
  report["diagnostics"][0]["offset"] = json!(89);
  assert!(!gives(&report));
}

#[test]
fn a_retained_codec_identifier_needs_one_contiguous_gap() {
  let entry = track(1, vec![Element::new(0x86, [b'X'; 40]), overlay()]);
  let mut report = written(&document(4, vec![entry], vec![]));
  assert_eq!(report["size"], 117);
  assert!(gives(&report));
  for offset in [32, 42, 43, 52, 61, 62, 72, 73, 74, 114] {
    move_note(&mut report, offset);
    assert_eq!(
      gives(&report),
      offset <= 42 || offset >= 74 || (62..=72).contains(&offset),
      "{offset}"
    );
  }
}

fn nested(identifiers: &[u32]) -> Value {
  let entry = track(1, [vec![codec()], vec![overlay(); identifiers.len()]].concat());
  let mut report = written(&document(1, vec![entry], vec![]));
  let track = &mut report["format_details"]["tracks"][0];
  for (index, identifier) in identifiers.iter().enumerate() {
    let note = &mut track["version_notes"][index];
    note["element_identifier"] = json!(identifier.to_string());
    note["version_bound"] = json!(if matches!(identifier, 0x53B8 | 0x53C0) { 3 } else { 4 });
    note["discarded"] = json!(false);
  }
  track.clone()
}

fn standalone(track: &Value) -> bool {
  crate::given::is_given::<MatroskaTrackDetails>(track)
}

#[test]
fn repeated_singletons_need_another_parent_header() {
  let mut track = nested(&[0x41E4, 0x41E7, 0x41E7]);
  for offset in [89, 88, 86] {
    track["version_notes"][2]["position"]["offset"] = json!(offset);
    assert_eq!(standalone(&track), offset == 89, "{offset}");
  }
}

#[test]
fn leaving_video_prevents_a_second_singleton_video() {
  assert!(standalone(&nested(&[0x53B8, 0x53C0, 0x55AF])));
  let mut track = nested(&[0x53B8, 0x55AF, 0x53C0]);
  track["version_notes"][2]["position"]["offset"] = json!(96);
  assert!(!standalone(&track));
}

#[test]
fn cuts_keep_the_report_and_error_readable_in_both_master_orders() {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, 3)],
  )
  .build()
  .unwrap();
  for length in [1, 40, 98, 105, 127, 150] {
    let name = Element::new(0x25_8688, [0xff; 2]);
    let first = track(
      1,
      vec![
        overlay(),
        Element::new(0x86, vec![b'X'; length]),
        name,
        Element::unsigned(0x88, 2),
        overlay(),
      ],
    );
    let last = track(2, vec![codec(), Element::new(0x55AF, [0; 9])]);
    let tracks = Element::master(0x1654_AE6B, [first, last]);
    let information = information_with(vec![Element::new(0x7BA9, [0xff]), second()]);
    for fields in [[tracks.clone(), information.clone()], [information, tracks]] {
      let segment = Element::master(0x1853_8067, fields).build().unwrap();
      let bytes = [&header[..], &segment].concat();
      for missing in (0..=48).step_by(2) {
        let input = &bytes[..bytes.len() - missing];
        let error = failure(input);
        assert!(is_record(&error), "{length} {missing} {error}");
        let prober = Prober::new().with_limits(Limits::new().with_diagnostics(missing as u64 % 6));
        match prober.probe_bytes(input) {
          Ok(report) => {
            super::cases::details(&report);
          }
          Err(error) => assert!(is_record(&serde_json::to_value(error.to_record()).unwrap())),
        }
      }
    }
  }
}

#[test]
fn the_next_mapping_can_start_before_an_intervening_sibling() {
  let mut track = nested(&[0x41E4, 0x41E7, 0x41A4, 0x41E7]);
  // The new BlockAdditionMapping precedes BlockAddIDName. There
  // is no room to insert it just before the second BlockAddIDType.
  for gap in [2, 3] {
    track["version_notes"][2]["position"]["offset"] = json!(86 + gap);
    track["version_notes"][3]["position"]["offset"] = json!(89 + gap);
    assert_eq!(standalone(&track), gap == 3);
  }
}
