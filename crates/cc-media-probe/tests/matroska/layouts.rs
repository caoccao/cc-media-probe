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

//! Order, width and discovery evidence for `TrackEntry` warnings (RFC 9559 section 5.1.4.1,
//! RFC 8794 section 6.3 and JSON guide section 8).

use super::bounds::is_record;
use super::elements::{padding, second};
use super::explained::written;
use super::form::{reads, reads_with};
use super::interpretations::{codec, document, encodings, failure, malformed_with, track, with_information};
use super::warnings::omitting;
use cc_media_probe::{Limits, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

#[test]
fn an_earlier_bad_length_cannot_shorten_the_entries_after_a_flag() {
  let first = malformed_with(vec![Element::unsigned(0x55AF, 1)]);
  let last = track(2, vec![codec()]);
  let bytes = document(3, vec![first, last], vec![]);
  let mut record = failure(&bytes);
  assert!(is_record(&record));
  record["partial_report"]["diagnostics"][1]["offset"] = json!(88);
  for offset in [102, 111, 112] {
    record["offset"] = json!(offset);
    assert_eq!(is_record(&record), offset == 112, "{offset} {record}");
  }
}

fn refused(entries: Vec<Element>) -> Value {
  let prober = Prober::new().with_limits(Limits::new().with_working_memory(30_000));
  let tags = Element::new(0x1254_C367, []);
  let report = prober.probe_bytes(&document(4, entries, vec![tags])).unwrap();
  let mut report = serde_json::to_value(report).unwrap();
  assert!(reads(&report));
  report["completeness"]["record"]["exhausted"]
    .as_array_mut()
    .unwrap()
    .push(json!("retained_data"));
  report
}

fn long_codec() -> Element {
  Element::new(0x86, vec![b'x'; 40_000])
}

fn remove_reasons(report: &mut Value, stream: usize, kinds: &[&str]) {
  let reasons = report["completeness"]["reasons"].as_array_mut().unwrap();
  let old = reasons.len();
  reasons.retain(|reason| reason["stream"] != stream || !kinds.iter().any(|kind| reason["reason"]["kind"] == *kind));
  assert_eq!(reasons.len().checked_add(kinds.len()), Some(old));
}

#[test]
fn damage_and_unread_structure_have_separate_reasons_in_a_finished_entry() {
  let first = track(1, vec![long_codec(), encodings(), Element::new(0x9C, [0; 9])]);
  let mut report = refused(vec![first, track(2, vec![codec()])]);
  remove_reasons(&mut report, 0, &["damaged_structure", "unsupported_structure"]);
  for count in [1, 2] {
    report["completeness"]["record"]["omitted_reasons"] = json!(count.to_string());
    assert_eq!(reads(&report), count == 2, "{report}");
  }
}

#[test]
fn a_missing_global_interruption_cannot_use_another_streams_damage() {
  let first = track(1, vec![encodings(), codec()]);
  let middle = track(2, vec![codec(), Element::unsigned(0x88, 2)]);
  let last = track(3, vec![long_codec(), encodings()]);
  let mut report = refused(vec![first, middle, last]);
  remove_reasons(&mut report, 1, &["damaged_structure"]);
  report["format_details"]["tracks"][2]
    .as_object_mut()
    .unwrap()
    .remove("flag_lacing")
    .unwrap();
  for count in [1, 2] {
    report["completeness"]["record"]["omitted_reasons"] = json!(count.to_string());
    assert_eq!(reads(&report), count == 2, "{report}");
  }
}

#[test]
fn every_entry_forced_whole_needs_its_own_unread_structure_reason() {
  for count in [9, 10, 11, 12, 24] {
    let entries = vec![track(1, vec![encodings()]); count];
    let mut report = written(&document(1, entries, vec![]));
    for index in 0..count {
      remove_reasons(&mut report, index, &["unsupported_structure"]);
    }
    for omitted in [1, count - 1, count] {
      assert_eq!(
        reads(&omitting(&report, 0, omitted as u64)),
        omitted == count,
        "{count} {omitted} {report}"
      );
    }
  }
}

#[test]
fn distinct_flags_must_fit_in_track_order() {
  let first = track(1, vec![codec(), Element::unsigned(0x55AF, 1)]);
  let last = track(2, vec![codec(), Element::unsigned(0x88, 2), padding(24)]);
  let mut report = written(&document(3, vec![first, last], vec![]));
  assert!(reads(&report));
  report["diagnostics"][0]["offset"] = json!(80);
  for offset in [56, 84, 85, 86] {
    report["diagnostics"][1]["offset"] = json!(offset);
    assert_eq!(reads(&report), offset == 86, "{offset} {report}");
  }
}

#[test]
fn the_entry_precedes_its_own_children() {
  let entry = track(1, vec![Element::unsigned(0x55AF, 1), padding(24)]);
  let mut report = written(&document(3, vec![entry], vec![]));
  assert!(reads(&report));
  assert_eq!(report["diagnostics"][1]["code"], "matroska.missing_element");
  report["diagnostics"][1]["offset"] = json!(60);
  for offset in [32, 62] {
    report["diagnostics"][0]["offset"] = json!(offset);
    assert_eq!(reads(&report), offset == 62, "{report}");
  }
}

#[test]
fn the_codec_name_belongs_to_its_entry() {
  let last = track(2, vec![codec(), Element::new(0x25_8688, [0xff])]);
  let report = written(&document(3, vec![track(1, vec![codec()]), last], vec![]));
  for offset in [30, 32, 51, 52] {
    assert_eq!(
      reads_with(&report, &[("/diagnostics/0/offset", Some(json!(offset)))]),
      offset == 52,
      "{offset}"
    );
  }
}

#[test]
fn an_extra_version_moves_the_earliest_paired_warning() {
  for (length, earliest) in [(107, 33), (109, 34)] {
    let entry = track(
      1,
      vec![
        Element::new(0xB9, []),
        Element::new(0x86, vec![b'X'; length]),
        Element::unsigned(0x55AF, 2),
      ],
    );
    let mut report = written(&document(1, vec![entry], vec![]));
    assert!(reads(&report));
    for offset in [earliest - 1, earliest] {
      for index in [1, 2] {
        report["diagnostics"][index]["offset"] = json!(offset);
      }
      assert_eq!(reads(&report), offset == earliest, "{length} {report}");
    }
  }
}

#[test]
fn the_title_and_two_codec_names_can_compete_for_the_same_places() {
  let name = || Element::new(0x25_8688, [0xff]);
  let entries = vec![track(1, vec![name(), codec()]), track(2, vec![codec(), name()])];
  let title = Element::new(0x7BA9, [0xff; 2]);
  let bytes = with_information(3, entries, vec![], vec![title, second()]);
  let mut report = written(&bytes);
  assert!(reads(&report));
  // The text at 30 fits only Info. The names have equal lengths, so
  // either remaining warning could identify the second one. Put both
  // before byte 57, even with Tracks first and just 25 bytes for entry 1.
  report["diagnostics"][0]["offset"] = json!(30);
  assert!(reads(&report));
  let early = [
    ("/diagnostics/1/offset", Some(json!(45))),
    ("/diagnostics/2/offset", Some(json!(56))),
  ];
  assert!(!reads_with(&report, &early));
}

#[test]
fn an_ambiguous_code_can_be_assigned_in_either_child_order() {
  let optional = || Element::unsigned(0x55AF, 1);
  let first = track(1, vec![optional(), padding(8), codec()]);
  // Only the earlier of the last two rooms fits the four-byte flag.
  // The smaller demand can take either room and must give that one up.
  let last = track(2, vec![codec(), optional(), Element::new(0x55AB, [])]);
  let mut report = written(&document(3, vec![first, last], vec![]));
  assert!(reads(&report));
  // The order of the diagnostics does not decide the owner of an offset.
  report["diagnostics"].as_array_mut().unwrap().reverse();
  assert!(reads(&report));
}

#[test]
fn warning_order_round_trips_at_cuts_and_diagnostic_limits() {
  for version in [1, 3, 4] {
    for length in [1, 39, 107, 109, 127] {
      let first = malformed_with(vec![Element::unsigned(0x55AF, 2), Element::new(0x25_8688, [0xff])]);
      let last = track(
        3,
        vec![
          Element::new(0xB9, []),
          Element::unsigned(0x88, 2),
          Element::new(0x25_8688, [0xff; 4]),
          encodings(),
          Element::new(0x9C, [0; 9]),
        ],
      );
      let middle = track(
        2,
        vec![Element::unsigned(0x55AB, 1), Element::new(0x86, vec![b'X'; length])],
      );
      let bytes = document(version, vec![first, middle, last], vec![]);
      for end in (bytes.len() - 56..=bytes.len()).step_by(4) {
        let input = &bytes[..end];
        let record = failure(input);
        assert!(is_record(&record), "{version} {length} {end} {record}");
        for kept in [0, 1, 3, 5, 8, 12] {
          let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
          super::cases::details(&prober.probe_bytes(input).unwrap());
        }
      }
    }
  }
}
