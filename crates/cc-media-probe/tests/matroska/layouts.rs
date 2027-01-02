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
//! RFC 8794 section 6.3 and `consistency-check.md` section 6).

use super::bounds::is_record;
use super::elements::{padding, second};
use super::explained::written;
use super::form::{gives, gives_with};
use super::interpretations::{codec, document, encodings, failure, malformed_with, numbered, track, with_information};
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
  assert!(gives(&report));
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
    assert_eq!(gives(&report), count == 2, "{report}");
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
    assert_eq!(gives(&report), count == 2, "{report}");
  }
}

#[test]
fn every_entry_forced_whole_needs_its_own_unread_structure_reason() {
  for count in [9, 10, 11, 12, 24] {
    let entries = numbered(1, count, &[encodings()]);
    let mut report = written(&document(1, entries, vec![]));
    for index in 0..count {
      remove_reasons(&mut report, index, &["unsupported_structure"]);
    }
    for omitted in [1, count - 1, count] {
      assert_eq!(
        gives(&omitting(&report, 0, omitted as u64)),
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
  assert!(gives(&report));
  report["diagnostics"][0]["offset"] = json!(80);
  for offset in [56, 84, 85, 86] {
    report["diagnostics"][1]["offset"] = json!(offset);
    assert_eq!(gives(&report), offset == 86, "{offset} {report}");
  }
}

#[test]
fn the_entry_precedes_its_own_children() {
  let entry = track(1, vec![Element::unsigned(0x55AF, 1), padding(24)]);
  let mut report = written(&document(3, vec![entry], vec![]));
  assert!(gives(&report));
  assert_eq!(report["diagnostics"][1]["code"], "matroska.missing_element");
  report["diagnostics"][1]["offset"] = json!(60);
  for offset in [32, 62] {
    report["diagnostics"][0]["offset"] = json!(offset);
    report["format_details"]["tracks"][0]["version_notes"][0]["position"]["offset"] = json!(offset);
    assert_eq!(gives(&report), offset == 62, "{report}");
  }
}

#[test]
fn the_codec_name_belongs_to_its_entry() {
  let last = track(2, vec![codec(), Element::new(0x25_8688, [0xff])]);
  let report = written(&document(3, vec![track(1, vec![codec()]), last], vec![]));
  for offset in [30, 32, 51, 52] {
    assert_eq!(
      gives_with(&report, &[("/diagnostics/0/offset", Some(json!(offset)))]),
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
    assert!(gives(&report));
    // The test moves the second flag ahead of the first one.
    report["format_details"]["tracks"][0]["version_notes"]
      .as_array_mut()
      .unwrap()
      .swap(0, 1);
    // Leave the long CodecID intact after both flags.
    report["format_details"]["tracks"][0]["version_notes"][1]["position"]["offset"] = json!(earliest + 4);
    report["diagnostics"][0]["offset"] = json!(earliest + 4);
    for offset in [earliest - 1, earliest] {
      report["format_details"]["tracks"][0]["version_notes"][0]["position"]["offset"] = json!(offset);
      for index in [1, 2] {
        report["diagnostics"][index]["offset"] = json!(offset);
      }
      assert_eq!(gives(&report), offset == earliest, "{length} {report}");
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
  assert!(gives(&report));
  // The text at 30 fits only Info. The names have equal lengths, so
  // either remaining warning could identify the second one. Put both
  // before byte 57, even with Tracks first and just 25 bytes for entry 1.
  report["diagnostics"][0]["offset"] = json!(30);
  assert!(gives(&report));
  let early = [
    ("/diagnostics/1/offset", Some(json!(45))),
    ("/diagnostics/2/offset", Some(json!(56))),
  ];
  assert!(!gives_with(&report, &early));
}

#[test]
fn an_ambiguous_code_can_be_assigned_in_either_child_order() {
  let optional = || Element::unsigned(0x55AF, 1);
  let first = track(1, vec![optional(), padding(8), codec()]);
  // Only the earlier of the last two rooms fits the four-byte flag.
  // The smaller demand can take either room and must give that one up.
  let last = track(2, vec![codec(), optional(), Element::new(0x55AB, [])]);
  let mut report = written(&document(3, vec![first, last], vec![]));
  assert!(gives(&report));
  // The order of the diagnostics does not decide the owner of an offset.
  report["diagnostics"].as_array_mut().unwrap().reverse();
  assert!(gives(&report));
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

#[test]
fn separated_version_decisions_round_trip_across_storage_and_read_limits() {
  let overlay = || Element::new(0x6FAB, []);
  for version in [1, 3, 4] {
    for length in [1, 99, 126, 150] {
      let first = track(
        1,
        vec![overlay(), codec(), padding(length), Element::unsigned(0x55AF, 2)],
      );
      let last = track(
        2,
        vec![
          Element::master(0x41E4, []),
          Element::new(0x55AB, [0; 9]),
          codec(),
          encodings(),
          Element::new(0xB9, []),
          overlay(),
        ],
      );
      let bytes = document(version, vec![first, last], vec![]);
      for end in (bytes.len() - 38..=bytes.len()).step_by(2) {
        assert!(is_record(&failure(&bytes[..end])));
      }
      for retained in [3_930, 3_994, 4_510, 7_260, 7_650, 8_050, 8_500, 10_000] {
        for working in [4_000, 6_000, 10_000, 50_000] {
          let limits = Limits::new().with_retained_data(retained).with_working_memory(working);
          let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
          super::cases::details(&report);
        }
      }
    }
  }
}

#[test]
fn distant_children_also_widen_their_shared_video_and_color_headers() {
  let overlay = Element::new(0x6FAB, []);
  let entry = track(1, vec![codec(), overlay.clone(), padding(160), overlay]);
  let mut report = written(&document(1, vec![entry], vec![]));
  for (identifiers, bound, first) in [([0x53B8, 0x53C0], 3, 37), ([0x55B1, 0x55B2], 4, 41)] {
    for offset in [first - 1, first] {
      for (index, identifier) in identifiers.into_iter().enumerate() {
        let note = &mut report["format_details"]["tracks"][0]["version_notes"][index];
        note["element_identifier"] = json!(identifier.to_string());
        note["version_bound"] = json!(bound);
        note["discarded"] = json!(false);
        let place = json!(if index == 0 { offset } else { 191 });
        note["position"]["offset"] = place.clone();
        report["diagnostics"][index]["offset"] = place;
      }
      assert_eq!(gives(&report), offset == first, "{report}");
    }
  }
}

fn overlay() -> Element {
  Element::new(0x6FAB, [])
}

fn move_first(report: &mut Value, offset: u64) {
  report["format_details"]["tracks"][0]["version_notes"][0]["position"]["offset"] = json!(offset);
  report["diagnostics"][0]["offset"] = json!(offset);
}

#[test]
fn a_warning_between_notes_is_of_the_selected_entry() {
  let entry = track(1, vec![codec(), overlay(), Element::new(0xAA, []), overlay()]);
  let mut report = written(&document(4, vec![entry], vec![]));
  assert!(gives(&report));
  report["format_details"]["tracks"][0]["version_notes"]
    .as_array_mut()
    .unwrap()
    .remove(1);
  assert!(!gives(&report));
  assert!(!gives(&omitting(&report, 1, 0)));
}

fn without_commentary(report: &Value) -> bool {
  gives_with(
    report,
    &[
      ("/format_details/tracks/0/flag_commentary", None),
      ("/streams/0/disposition/commentary", None),
    ],
  )
}

#[test]
fn the_next_ordinary_field_proves_an_earlier_noted_flag_was_passed() {
  for next in [Element::unsigned(0x88, 2), Element::new(0x25_8688, [0xff])] {
    let entry = track(1, vec![codec(), Element::unsigned(0x55AF, 1), next, padding(1)]);
    let bytes = document(3, vec![entry], vec![]);
    let value = written(&bytes[..bytes.len() - 1]);
    assert!(!without_commentary(&value));
    assert!(!without_commentary(&omitting(&value, 1, 0)));
  }
}

#[test]
fn a_length_warning_already_proves_damage_before_the_payload_ends() {
  let entry = track(1, vec![codec(), Element::new(0x55AF, [0; 9])]);
  let bytes = document(3, vec![entry], vec![]);
  for missing in 1..=9 {
    let mut report = written(&bytes[..bytes.len() - missing]);
    assert!(gives(&report));
    assert_eq!(report["diagnostics"][1]["code"], "matroska.invalid_value");
    let reasons = report["completeness"]["reasons"].as_array_mut().unwrap();
    reasons.retain(|entry| entry["reason"]["kind"] != "damaged_structure");
    assert!(!gives(&report), "{report}");
    assert!(gives(&omitting(&report, 0, 1)));
  }
}

#[test]
fn the_last_note_and_the_defaults_use_the_same_entry_interpretation() {
  let entry = track(1, vec![encodings(), Element::unsigned(0x55AF, 1)]);
  let bytes = document(3, vec![entry], vec![]);
  assert_eq!(bytes.len(), 79);
  let report = written(&bytes);
  assert!(!without_commentary(&report));
  assert!(!without_commentary(&omitting(&report, 1, 0)));
}

#[test]
fn ordinary_warnings_and_notes_widen_their_common_parents() {
  for ordinary in [Element::unsigned(0x88, 2), Element::new(0x25_8688, [0xff])] {
    let entry = track(1, vec![codec(), overlay(), padding(160), ordinary]);
    let mut report = written(&document(4, vec![entry], vec![]));
    assert!(gives(&report));
    report["diagnostics"][1]["offset"] = json!(191);
    for offset in 32..=34 {
      move_first(&mut report, offset);
      assert_eq!(gives(&report), offset == 34, "{report}");
    }
  }
}

#[test]
fn information_must_fit_on_one_side_of_the_tracks() {
  let entry = track(1, vec![codec(), overlay()]);
  let bytes = document(4, vec![entry], vec![]);
  assert_eq!(bytes.len(), 83);
  let mut report = written(&bytes);
  assert!(gives(&report));
  // Info occupies 30 bytes. Tracks first leaves bytes 32..53 for
  // children. With Info first the earliest child is at byte 62.
  for offset in [32, 50, 51, 56, 61, 62, 80] {
    move_first(&mut report, offset);
    let fits = offset <= 50 || offset >= 62;
    assert_eq!(gives(&report), fits, "{offset}");
    let mut silent = omitting(&report, 1, 0);
    silent["diagnostics"] = json!([]);
    assert_eq!(gives(&silent), fits, "{offset}");
  }
}

#[test]
fn singleton_descendants_cannot_have_two_read_decisions() {
  let entry = track(1, vec![codec(), overlay(), overlay(), padding(2)]);
  let mut report = written(&document(1, vec![entry], vec![]));
  assert!(gives(&report));
  for (index, identifier) in [0x53B8, 0x53C0].into_iter().enumerate() {
    let note = &mut report["format_details"]["tracks"][0]["version_notes"][index];
    note["element_identifier"] = json!(identifier.to_string());
    note["version_bound"] = json!(3);
    note["discarded"] = json!(false);
  }
  assert!(gives(&report));
  let track = &mut report["format_details"]["tracks"][0];
  track["version_notes"][1]["element_identifier"] = json!(0x53B8.to_string());
  let duplicate = track.clone();
  assert!(!gives(&report));
  assert!(!crate::given::is_given::<cc_media_probe::details::MatroskaTrackDetails>(&duplicate));
}

#[test]
fn the_storage_refusal_for_a_gap_belongs_to_the_affected_stream() {
  let notes = || vec![overlay(), overlay(), overlay()];
  let mut report = refused(vec![
    track(1, [notes(), vec![long_codec()]].concat()),
    track(2, [notes(), vec![codec()]].concat()),
  ]);
  for index in 0..2 {
    report["format_details"]["tracks"][index]["version_notes"]
      .as_array_mut()
      .unwrap()
      .remove(1);
    assert_eq!(gives(&report), index == 0);
  }
  report["completeness"]["record"]["omitted_reasons"] = json!("1");
  assert!(gives(&report));
}

#[test]
fn a_singleton_can_recur_in_separate_repeatable_parents() {
  let mapping = Element::master(0x41E4, []);
  let entry = track(
    1,
    vec![codec(), mapping.clone(), mapping.clone(), mapping.clone(), mapping],
  );
  let mut report = written(&document(3, vec![entry], vec![]));
  for index in [1, 3] {
    // Each BlockAdditionMapping may have one BlockAddIDType.
    report["format_details"]["tracks"][0]["version_notes"][index]["element_identifier"] = json!(0x41E7.to_string());
  }
  assert!(gives(&report));
}

#[test]
fn the_first_and_last_child_set_both_size_widths_in_either_order() {
  for first_is_note in [true, false] {
    let flag = Element::unsigned(0x88, 2);
    let entry = track(1, vec![codec(), overlay(), padding(150), flag]);
    let original = written(&document(4, vec![entry], vec![]));
    for (span, earliest) in [(124, 32), (125, 33), (126, 33), (127, 34)] {
      for offset in 32..=34 {
        let mut report = original.clone();
        let other = offset + span - 3;
        let (note, warning) = if first_is_note {
          (offset, other)
        } else {
          (other, offset)
        };
        move_first(&mut report, note);
        report["diagnostics"][1]["offset"] = json!(warning);
        assert_eq!(gives(&report), offset >= earliest, "{first_is_note} {span} {offset}");
      }
    }
  }
}
