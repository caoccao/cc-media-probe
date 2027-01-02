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

//! Matroska and WebM track version decisions (RFC 9559 section 7, RFC 8794 sections 12 and 15.2).

use super::boundaries::everywhere;
use super::cases::{details, document, information_element};
use super::flags::{entry, sample};
use cc_media_probe::details::ElementVersionNote;
use cc_media_probe::{Limits, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

fn newer() -> Element {
  Element::unsigned(0x55AF, 1)
}

#[test]
fn notes_are_occurrences_in_the_primary_input_and_duplicates_still_count_once() {
  for name in ["matroska", "webm"] {
    let repeated = Element::master(0x41E4, []);
    let bytes = sample(name, 3, 1, vec![repeated.clone(), newer(), newer(), repeated]);
    for result in everywhere(&bytes) {
      let report = result.unwrap();
      let notes = details(&report).tracks()[0].version_notes();
      let identifiers = notes
        .iter()
        .map(ElementVersionNote::element_identifier)
        .collect::<Vec<_>>();
      assert_eq!(identifiers, [0x41E4, 0x55AF, 0x41E4]);
      let mut offsets = report
        .diagnostics()
        .iter()
        .filter(|entry| entry.code().as_str() == "matroska.element_version");
      for note in notes {
        assert_eq!(note.version_bound(), 4);
        assert!(!note.is_discarded());
        let diagnostic = offsets.next().unwrap();
        assert_eq!(diagnostic.stream(), None);
        let position = note.position();
        assert_eq!(position.source_identifier().value(), 0);
        assert_eq!(position.logical_offset(), None);
        assert_eq!(diagnostic.offset(), Some(position.offset()));
        let start = usize::try_from(position.offset()).unwrap();
        assert_eq!(
          &bytes[start..start + 2],
          &u16::try_from(note.element_identifier()).unwrap().to_be_bytes()
        );
      }
      assert!(offsets.next().is_none());
    }
  }
}

#[test]
fn only_physical_occurrences_outside_the_applicable_bound_leave_notes() {
  for version in 1..=4 {
    let bytes = sample(
      "matroska",
      version,
      1,
      vec![Element::unsigned(0x7446, 1), Element::new(0xAA, [])],
    );
    let report = probe_bytes(&bytes).unwrap();
    let notes = details(&report).tracks()[0].version_notes();
    assert!(notes.iter().all(ElementVersionNote::is_discarded));
    let bounds = notes.iter().map(ElementVersionNote::version_bound).collect::<Vec<_>>();
    if version == 4 {
      assert_eq!(bounds, [3, 0]);
    } else {
      assert_eq!(bounds, [0]);
    }
  }
  let empty = sample("matroska", 1, 1, vec![Element::new(0xB9, [])]);
  let report = probe_bytes(&empty).unwrap();
  let notes = details(&report).tracks()[0].version_notes();
  assert_eq!(notes.len(), 1);
  assert_eq!(notes[0].version_bound(), 2);
}

#[test]
fn a_replaced_copy_keeps_its_diagnostics_but_only_the_selected_track_has_notes() {
  let first = Element::master(0x1654_AE6B, [entry(2, vec![Element::new(0xAA, [])])]);
  let last = Element::master(0x1654_AE6B, [entry(2, vec![Element::new(0x6DF8, [])])]).with_checksum();
  let bytes = document(vec![information_element(), first, last]);
  let report = probe_bytes(&bytes).unwrap();
  let notes = details(&report).tracks()[0].version_notes();
  assert_eq!(notes.len(), 1);
  assert_eq!(notes[0].element_identifier(), 0x6DF8);
  assert_eq!(notes[0].position().offset(), bytes.len() as u64 - 3);
  assert_eq!(
    report
      .diagnostics()
      .iter()
      .filter(|entry| entry.code().as_str() == "matroska.element_version")
      .count(),
    2
  );
  #[cfg(feature = "serde")]
  assert!(super::form::gives(&serde_json::to_value(report).unwrap()));
}

#[test]
fn diagnostic_and_note_retention_are_independent() {
  let bytes = sample("matroska", 3, 17, vec![newer()]);
  let prober = Prober::new().with_limits(Limits::new().with_diagnostics(0));
  let report = prober.probe_bytes(&bytes).unwrap();
  assert_eq!(report.completeness().record().omitted_diagnostics(), 1);
  assert_eq!(details(&report).tracks()[0].version_notes().len(), 1);
  let cost = report.usage().retained_data();
  for budget in [cost - 64, cost - 1, cost] {
    let limits = Limits::new().with_diagnostics(0).with_retained_data(budget);
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
    let track = &details(&report).tracks()[0];
    assert_eq!(track.version_notes().is_empty(), budget < cost);
    assert_eq!(*track.flag_commentary().unwrap().value(), 1);
    assert_eq!(
      report.usage().retained_data(),
      if budget < cost { cost - 64 } else { cost }
    );
    #[cfg(feature = "serde")]
    assert!(super::form::gives(&serde_json::to_value(report).unwrap()));
  }
}

#[test]
fn an_unavailable_diagnostic_buffer_does_not_prevent_a_note() {
  for element in [Element::new(0x6FAB, []), Element::master(0x41E4, []), newer()] {
    let bytes = sample("matroska", 3, 17, vec![element]);
    for limit in [0, 1] {
      let limits = Limits::new().with_working_memory(4_000).with_diagnostics(limit);
      let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
      assert_eq!(report.completeness().record().omitted_diagnostics(), 1);
      assert_eq!(details(&report).tracks()[0].version_notes().len(), 1);
      #[cfg(feature = "serde")]
      assert!(
        super::form::gives(&serde_json::to_value(&report).unwrap()),
        "{report:?}"
      );
    }
  }
}

#[cfg(feature = "serde")]
mod reading {
  use super::super::form::{gives, gives_with, reads_with};
  use super::super::given::{Verdict, verdict};
  use super::super::warnings::omitting;
  use super::*;
  use cc_media_probe::details::{FormatDetails, MatroskaTrackDetails};
  use serde_json::{Value, json};

  fn written(version: u64, fields: Vec<Element>) -> Value {
    let report = probe_bytes(&sample("matroska", version, 17, fields)).unwrap();
    let value = serde_json::to_value(report).unwrap();
    assert!(gives(&value), "{value}");
    value
  }

  #[test]
  fn a_refused_note_and_its_first_stop_name_one_reason() {
    let bytes = sample("matroska", 3, 17, vec![Element::unsigned(0x55AF, 2)]);
    for limit in [3_930, 3_931, 3_994, 3_995] {
      let limits = Limits::new().with_retained_data(limit);
      let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
      let value = serde_json::to_value(report).unwrap();
      assert!(gives(&value), "{limit} {value}");
      if matches!(limit, 3_931 | 3_994) {
        assert_eq!(value["completeness"]["record"]["omitted_reasons"], "2");
        assert!(!reads_with(
          &value,
          &[("/completeness/record/omitted_reasons", Some(json!("1")))]
        ));
      }
    }
  }

  #[test]
  fn only_the_last_noted_flag_can_be_unfinished() {
    let bytes = sample("matroska", 3, 17, vec![newer(), Element::unsigned(0x55AB, 1)]);
    let report = probe_bytes(&bytes[..bytes.len() - 1]).unwrap();
    let mut value = serde_json::to_value(report).unwrap();
    let track = &mut value["format_details"]["tracks"][0];
    assert_eq!(track["version_notes"].as_array().unwrap().len(), 2);
    assert!(track.get("flag_hearing_impaired").is_none());
    assert!(gives(&value));
    assert!(
      value["format_details"]["tracks"][0]
        .as_object_mut()
        .unwrap()
        .remove("flag_commentary")
        .is_some()
    );
    assert!(
      value["streams"][0]["disposition"]
        .as_object_mut()
        .unwrap()
        .remove("commentary")
        .is_some()
    );
    assert!(!gives(&value));
    assert!(!gives(&omitting(&value, 1, 0)));
  }

  #[test]
  fn a_passed_flag_of_impossible_length_needs_a_warning_even_in_a_cut_entry() {
    let bytes = sample(
      "matroska",
      3,
      17,
      vec![Element::new(0x55AF, [0; 9]), Element::unsigned(0x55AB, 1)],
    );
    let cut = probe_bytes(&bytes[..bytes.len() - 1]).unwrap();
    let mut report = serde_json::to_value(cut).unwrap();
    assert!(gives(&report));
    let diagnostics = report["diagnostics"].as_array_mut().unwrap();
    assert_eq!(diagnostics.remove(1)["code"], "matroska.invalid_value");
    assert!(!gives(&report));
    assert!(gives(&omitting(&report, 1, 0)));
  }

  fn move_note(value: &mut Value, index: usize, offset: u64) {
    value["format_details"]["tracks"][0]["version_notes"][index]["position"]["offset"] = json!(offset);
    value["diagnostics"][index]["offset"] = json!(offset);
  }

  #[test]
  fn distant_notes_widen_both_parents_even_without_diagnostics() {
    let overlay = Element::new(0x6FAB, []);
    let mut report = written(4, vec![overlay.clone(), Element::new(0xEC, [0; 150]), overlay]);
    move_note(&mut report, 1, 191);
    for first in 32..=35 {
      move_note(&mut report, 0, first);
      assert_eq!(gives(&report), first >= 34, "{first}");
      let mut silent = omitting(&report, 2, 0);
      silent["diagnostics"] = json!([]);
      assert_eq!(gives(&silent), first >= 34, "{first}");
    }
  }

  #[test]
  fn nested_notes_need_the_headers_of_their_parents() {
    let mut report = written(1, vec![Element::master(0x41E4, []), Element::new(0xEC, [0; 20])]);
    for (identifier, bound, first) in [(0x53B8, 3, 34), (0x55B1, 4, 37), (0x55D1, 4, 40)] {
      let note = &mut report["format_details"]["tracks"][0]["version_notes"][0];
      note["element_identifier"] = json!(identifier.to_string());
      note["version_bound"] = json!(bound);
      move_note(&mut report, 0, first);
      assert!(gives(&report), "{report}");
      move_note(&mut report, 0, first - 1);
      assert!(!gives(&report));
    }
  }

  #[test]
  fn nested_siblings_share_headers_and_a_noted_parent_pays_for_itself() {
    let field = Element::master(0x41E4, []);
    let mut value = written(1, vec![field.clone(), field.clone(), field, Element::new(0xEC, [0; 2])]);
    for (index, identifier) in [0x55B0, 0x55B1, 0x55B2].into_iter().enumerate() {
      value["format_details"]["tracks"][0]["version_notes"][index]["element_identifier"] =
        json!(identifier.to_string());
      move_note(&mut value, index, 34 + 3 * index as u64);
    }
    assert!(gives(&value));
    // Switching the last child to a different master needs another header.
    value["format_details"]["tracks"][0]["version_notes"][2]["element_identifier"] = json!(0x55D1.to_string());
    assert!(!gives(&value));
  }

  #[test]
  fn deferred_track_notes_require_the_streams_discovery_reason() {
    let fields = vec![Element::master(0x41E4, []), Element::master(0x41E4, [])];
    let mut damaged = written(3, [vec![Element::unsigned(0x88, 2)], fields.clone()].concat());
    let reasons = damaged["completeness"]["reasons"].as_array_mut().unwrap();
    reasons.retain(|entry| entry["reason"]["kind"] != "unsupported_structure");
    assert!(!gives(&damaged));
    assert!(gives(&omitting(&damaged, 0, 1)));
    let report = written(3, fields);
    assert_eq!(report["completeness"]["discovery"], "incomplete");
    assert!(!gives_with(
      &report,
      &[
        ("/completeness/discovery", Some(json!("complete"))),
        ("/completeness/reasons", Some(json!([]))),
        ("/completeness/record/first_reasons", Some(json!([]))),
      ]
    ));
  }

  #[test]
  fn a_note_describes_one_possible_element_even_on_its_own() {
    let report = written(3, vec![newer()]);
    let note = &report["format_details"]["tracks"][0]["version_notes"][0];
    assert_eq!(
      note,
      &json!({
        "element_identifier": "21935", "position": {"source_identifier": "0", "offset":report["diagnostics"][0]["offset"]},
        "version_bound":4, "discarded":false
      })
    );
    let decoded: ElementVersionNote = serde_json::from_value(note.clone()).unwrap();
    assert_eq!(&serde_json::to_value(decoded).unwrap(), note);
    let nowhere = json!({"source_identifier":"0","offset":40,"logical_offset":4});
    for (path, other, own) in [
      ("/element_identifier", json!("021935"), Verdict::Malformed),
      ("/element_identifier", json!("0"), Verdict::Malformed),
      ("/element_identifier", json!(21935), Verdict::Malformed),
      ("/position/source_identifier", json!("1"), Verdict::Malformed),
      ("/position/offset", json!(0), Verdict::Malformed),
      ("/position", nowhere, Verdict::Malformed),
      ("/element_identifier", json!(0x4287.to_string()), Verdict::Later),
      ("/version_bound", json!(3), Verdict::Later),
      ("/discarded", json!(true), Verdict::Later),
    ] {
      let mut bad = note.clone();
      *bad.pointer_mut(path).unwrap() = other;
      assert_eq!(verdict::<ElementVersionNote>(&bad), own, "{bad}");
      let mut track = report["format_details"]["tracks"][0].clone();
      track["version_notes"][0] = bad;
      assert_eq!(verdict::<MatroskaTrackDetails>(&track), own, "{track}");
    }
    let mut large = note.clone();
    large["position"] = json!({"source_identifier":"0","offset_exact":"9007199254740992"});
    let note: ElementVersionNote = serde_json::from_value(large.clone()).unwrap();
    assert_eq!(serde_json::to_value(note).unwrap(), large);
  }

  #[test]
  fn versions_are_checked_against_the_document_including_the_legacy_stereo_exception() {
    let mut segment = written(1, vec![newer()])["format_details"].clone();
    let note = &mut segment["tracks"][0]["version_notes"][0];
    note["element_identifier"] = json!(0x53B8.to_string());
    note["version_bound"] = json!(3);
    for version in 1..=4 {
      segment["document_type_version"]["value"] = json!(version.to_string());
      assert_eq!(crate::given::is_given::<FormatDetails>(&segment), version == 1);
    }
    let note = &mut segment["tracks"][0]["version_notes"][0];
    note["element_identifier"] = json!(0x53B9.to_string());
    note["version_bound"] = json!(2);
    note["discarded"] = json!(true);
    for version in 1..=4 {
      segment["document_type_version"]["value"] = json!(version.to_string());
      assert_eq!(crate::given::is_given::<FormatDetails>(&segment), version > 2);
    }
  }

  #[test]
  fn a_probe_gives_notes_in_order_each_with_its_warning() {
    let report = written(
      3,
      vec![newer(), Element::new(0xEC, [0; 8]), Element::unsigned(0x55AB, 1)],
    );
    let track = &report["format_details"]["tracks"][0];
    let notes = &track["version_notes"];
    for other in [json!([notes[1], notes[0]]), json!([notes[0], notes[0]])] {
      let mut changed = track.clone();
      changed["version_notes"] = other;
      assert_eq!(verdict::<MatroskaTrackDetails>(&changed), Verdict::Later);
    }
    assert!(!reads_with(
      &report,
      &[("/format_details/tracks/0/version_notes", None)]
    ));
    assert!(!gives_with(
      &report,
      &[("/format_details/tracks/0/version_notes", Some(json!([])))]
    ));
    let offset = notes[0]["position"]["offset"].as_u64().unwrap() + 5;
    for path in [
      "/diagnostics/0/offset",
      "/format_details/tracks/0/version_notes/0/position/offset",
    ] {
      assert!(!gives_with(&report, &[(path, Some(json!(offset)))]));
    }
    let mut changed = report;
    changed["diagnostics"] = json!([]);
    assert!(!gives(&omitting(&changed, 1, 0)));
    assert!(gives(&omitting(&changed, 2, 0)));
  }

  #[test]
  fn a_known_occurrence_still_takes_its_bytes_without_a_warning() {
    let mut report = written(3, vec![Element::unsigned(0x55AF, 2)]);
    report["diagnostics"] = json!([]);
    assert!(!gives(&omitting(&report, 1, 0)));
    let report = omitting(&report, 2, 0);
    assert!(gives(&report));
    let end = report["size"].as_u64().unwrap();
    let place = "/format_details/tracks/0/version_notes/0/position/offset";
    assert!(!gives_with(&report, &[(place, Some(json!(end - 3)))]));
    assert!(!gives_with(&report, &[(place, Some(json!(25)))]));
  }

  #[test]
  fn a_long_list_preserves_order_at_limits_and_uses_distinct_omissions() {
    let fields = vec![Element::new(0x6FAB, []); 128];
    let bytes = sample("matroska", 4, 17, fields);
    for limit in [0, 1, 63, 128] {
      let report = Prober::new()
        .with_limits(Limits::new().with_diagnostics(limit))
        .probe_bytes(&bytes)
        .unwrap();
      assert_eq!(details(&report).tracks()[0].version_notes().len(), 128);
      assert_eq!(report.completeness().record().omitted_diagnostics(), 128 - limit);
      assert!(gives(&serde_json::to_value(report).unwrap()));
    }
  }
}

#[test]
fn refused_growth_keeps_the_prefix_and_the_warning_budget_is_independent() {
  let fields = vec![Element::new(0x6FAB, []); 128];
  let bytes = sample("matroska", 4, 17, fields);
  let prober = |memory| Prober::new().with_limits(Limits::new().with_diagnostics(0).with_working_memory(memory));
  let whole = prober(100_000).probe_bytes(&bytes).unwrap();
  let cost = whole.usage().retained_data();
  let memory = whole.usage().peak_working_memory();
  let mut saw_refusal = false;
  for limit in [memory / 2, memory - 1, memory] {
    let report = prober(limit).probe_bytes(&bytes).unwrap();
    let track = &details(&report).tracks()[0];
    let count = track.version_notes().len();
    #[cfg(feature = "serde")]
    assert!(super::form::gives(&serde_json::to_value(&report).unwrap()));
    assert_eq!(report.completeness().record().omitted_diagnostics(), 128);
    if count < 128 {
      saw_refusal = true;
      let first = report
        .completeness()
        .record()
        .first_reason(&cc_media_probe::completeness::Part::Discovery)
        .unwrap();
      assert_eq!(first.stream(), Some(0));
      assert_eq!(first.reason().limit(), Some(&cc_media_probe::Limit::WorkingMemory));
      // The first refusal adds one retained PartReason to the selected track.
      assert_eq!(report.usage().retained_data(), cost - (128 - count as u64) * 64 + 192);
      assert_eq!(
        track.version_notes(),
        &details(&whole).tracks()[0].version_notes()[..count]
      );
    }
  }
  assert!(saw_refusal);
}

#[test]
fn source_cuts_never_invent_a_value_for_a_noted_element() {
  for (version, flag) in [
    (3, Element::unsigned(0x55AF, 1)),
    (3, Element::new(0x55AF, [0; 9])),
    (4, Element::unsigned(0x7446, 1)),
  ] {
    let bytes = sample("matroska", version, 1, vec![flag]);
    let report = probe_bytes(&bytes).unwrap();
    let start = usize::try_from(details(&report).tracks()[0].version_notes()[0].position().offset()).unwrap();
    for end in start..bytes.len() {
      let report = probe_bytes(&bytes[..end]).unwrap();
      let track = &details(&report).tracks()[0];
      assert_eq!(track.version_notes().len(), usize::from(end >= start + 3));
      assert!(track.flag_commentary().is_none());
      #[cfg(feature = "serde")]
      assert!(super::form::gives(&serde_json::to_value(report).unwrap()));
    }
  }
}
