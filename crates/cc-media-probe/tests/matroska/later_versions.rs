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

//! Reports of a later version that reads more of a file, or that corrects this version's schema table, from the review of
//! plan revision 358 (`docs/guide/stability.md` sections 4.1 and 5.2; `json-output.md` section 9). The reader takes each,
//! and no probe of this version gives it. What every version keeps, the reader asks of each of them too.

use super::cases::{document, information_element, tracks};
use super::explained::{known, reason, written};
use super::form::{changed, gives, reads};
use super::given::is_given;
use super::packing::{commentary, segment_with};
use super::raw::information_with;
use super::sources::Unmeasured;
use cc_media_probe::details::MatroskaTrackDetails;
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::repository_entry_points::Consistent;
use cc_media_probe::{MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

/// The message of a default that is none of this version's.
const OTHER_DEFAULT: &str = "a value that the file does not store is not this version's default of its element";

/// Checks that `report`, once its schema version is a later minor one, reads, is written back with every member, and is
/// none that this version gives.
fn is_of_a_later_version(report: &Value) {
  let mut report = report.clone();
  report["schema_version"] = json!("1.1");
  let read = serde_json::from_value::<MediaReport>(report.clone()).unwrap_or_else(|error| panic!("{error} {report}"));
  assert_eq!(serde_json::to_value(read).unwrap(), report);
  assert!(!gives(&report), "{report}");
}

/// The elements of a `ContentEncryption` that can need a note in a document of version 3, each with its bound and whether
/// it is discarded (RFC 9559 sections 5.1.4.1.31.11 and 5.1.4.1.31.12 and appendix A).
const ENCRYPTION_NOTES: [(u32, u8, bool); 6] = [
  (0x47E7, 4, false),
  (0x47E8, 4, false),
  (0x47E3, 0, true),
  (0x47E4, 0, true),
  (0x47E5, 0, true),
  (0x47E6, 0, true),
];

fn note((identifier, bound, is_discarded): (u32, u8, bool), offset: u64) -> Value {
  json!({
    "element_identifier": identifier.to_string(), "position": {"source_identifier": "0", "offset": offset},
    "version_bound": bound, "discarded": is_discarded
  })
}

/// A track of a document of version 3 with a `FlagCommentary`, which this version's table starts at version 4.
fn noted() -> Value {
  let fields = vec![
    Element::unsigned(0xD7, 1),
    Element::unsigned(0x73C5, 1),
    Element::unsigned(0x83, 17),
    Element::new(0x86, b"S_TEXT/UTF8"),
    commentary(),
  ];
  let report = written(&segment_with(information_with(Vec::new()), fields));
  let notes = &report["format_details"]["tracks"][0]["version_notes"];
  assert_eq!(notes[0]["version_bound"], 4);
  assert!(gives(&report));
  report
}

#[test]
fn a_corrected_version_takes_the_note_and_the_warning_of_an_element_away() {
  let mut report = noted();
  report["schema_version"] = json!("1.1");
  assert!(gives(&report));
  report["diagnostics"] = json!([]);
  // The warning alone can go, where the later version no longer warns of what it still notes.
  is_of_a_later_version(&report);
  report["format_details"]["tracks"][0]["version_notes"] = json!([]);
  is_of_a_later_version(&report);
}

#[test]
fn a_corrected_bound_reads_and_one_that_no_decision_has_does_not() {
  let mut report = noted();
  let bound = |report: &mut Value, value: Value| {
    report["format_details"]["tracks"][0]["version_notes"][0]["version_bound"] = value;
  };
  bound(&mut report, json!(5));
  is_of_a_later_version(&report);
  bound(&mut report, json!(1));
  assert!(!reads(&report));
}

#[test]
fn a_note_of_another_element_reads_wherever_it_stands() {
  let mut report = noted();
  let notes = report["format_details"]["tracks"][0]["version_notes"].clone();
  let place = notes[0]["position"]["offset"].as_u64().unwrap();
  for offset in [place + 1, place, place - 1] {
    report["format_details"]["tracks"][0]["version_notes"] = json!([notes[0], note((0x41E4, 4, false), offset)]);
    is_of_a_later_version(&report);
  }
}

/// A compression can cover the settings of the next encoding, whose elements then have no place of their own in the
/// file (plan Phase 5, task 8; the review of plan revision 364).
#[test]
fn the_notes_of_compressed_settings_share_the_place_of_the_element_that_holds_them() {
  let mut report = noted();
  let mut warning = report["diagnostics"][0].clone();
  let place = warning["offset"].as_u64().unwrap() + 10;
  warning["offset"] = json!(place);
  for element in ENCRYPTION_NOTES {
    report["diagnostics"].as_array_mut().unwrap().push(warning.clone());
    let notes = &mut report["format_details"]["tracks"][0]["version_notes"];
    notes.as_array_mut().unwrap().push(note(element, place));
    is_of_a_later_version(&report);
  }
}

/// The orders of a track's encodings have to be unique (RFC 9559 section 5.1.4.1.31.2), and a damaged file can repeat
/// one: two that leave theirs out both have the default 0. This version then tells of no next encoding, and a later one
/// can tell more, which the reader of this one takes (plan Phase 5, task 8; the gate review of plan revision 366).
#[test]
fn encodings_of_one_order_read_whatever_a_later_version_tells_of_the_next_one() {
  let mut report = written(&known(vec![information_element(), tracks("A_TEST")]));
  let damage = json!([reason("discovery", "damaged_structure", Some(0))]);
  report["completeness"]["discovery"] = json!("incomplete");
  report["completeness"]["reasons"] = damage.clone();
  report["completeness"]["record"]["first_reasons"] = damage;
  let with = |next: [Value; 2]| {
    let declarations = next.map(|mut own| {
      own["scheme"] = json!({"namespace": "matroska_content_encryption_algorithm", "value": "5"});
      own["scope"] = json!("encoding_settings");
      own
    });
    let mut report = report.clone();
    report["streams"][0]["protection"] = json!({
      "declarations": declarations, "fully_examined": true, "has_sample_descriptions": false,
      "sample_descriptions": [],
    });
    report
  };
  let same = |own: Value| with([own.clone(), own]);
  assert!(gives(&same(json!({}))));
  // Both of order 0, with nothing below them, and both of order 5 above one of order 3.
  is_of_a_later_version(&same(json!({"has_next_encoding": false})));
  is_of_a_later_version(&same(json!({"has_next_encoding": true, "encoding_order": 3})));
  // Two of the largest order, each of which can be the next one of the other.
  let largest = json!({"has_next_encoding": true, "encoding_order_exact": u64::MAX.to_string()});
  is_of_a_later_version(&same(largest.clone()));
  is_of_a_later_version(&with([
    largest,
    json!({"has_next_encoding": true, "encoding_order": 3}),
  ]));
}

#[test]
fn a_later_version_can_fill_what_this_one_leaves_out() {
  let report = written(&document(vec![Element::master(0x1549_A966, []), tracks("A_OPUS")]));
  assert!(report.get("duration").is_none());
  let mut timed = report.clone();
  timed["duration"] = json!({"numerator":5, "denominator":2});
  timed["duration_provenance"] = json!("derived");
  is_of_a_later_version(&timed);
  timed.as_object_mut().unwrap().remove("duration_provenance");
  assert!(!reads(&timed));
  let mut flagged = report.clone();
  flagged["streams"][0]["disposition"]["commentary"] = json!(true);
  is_of_a_later_version(&flagged);
}

#[test]
fn every_stream_that_no_other_carries_has_an_entry() {
  let mut report = written(&document(vec![information_element(), tracks("V_MS/VFW/FOURCC")]));
  let mut embedded = report["streams"][0].clone();
  embedded["index"] = json!(1);
  embedded["embedded_in"] = json!(0);
  for identifier in ["native_identifier", "unique_identifier"] {
    embedded.as_object_mut().unwrap().remove(identifier);
  }
  embedded["codec"]["raw_identifiers"] = json!([]);
  report["streams"].as_array_mut().unwrap().push(embedded);
  is_of_a_later_version(&report);
  // A stream that the container declares has one, whatever follows it.
  let refused = "the format details lack the entry of a stream that no other stream carries";
  let mut declared = report.clone();
  declared["streams"][1].as_object_mut().unwrap().remove("embedded_in");
  let mut without = report.clone();
  without["format_details"]["tracks"] = json!([]);
  for lacking in [declared, without] {
    let error = serde_json::from_value::<MediaReport>(lacking).unwrap_err();
    assert_eq!(error.to_string(), refused);
  }
}

#[test]
fn an_entry_names_a_stream_of_the_report_and_agrees_with_it() {
  let report = written(&document(vec![information_element(), tracks("A_OPUS")]));
  let refusal = |change: &dyn Fn(&mut Value)| {
    let mut changed = report.clone();
    change(&mut changed);
    serde_json::from_value::<MediaReport>(changed).unwrap_err().to_string()
  };
  let disagrees = "the format details disagree with the streams that they name";
  let changes: [&dyn Fn(&mut Value); 4] = [
    &|report| report["format_details"]["tracks"][0]["stream_index"] = json!(1),
    &|report| report["format_details"]["tracks"][0]["codec_identifier"] = json!("A_AAC"),
    &|report| report["format_details"]["tracks"][0]["track_number"] = json!("2"),
    &|report| report["streams"][0]["unique_identifier"] = json!("24"),
  ];
  for change in changes {
    assert_eq!(refusal(change), disagrees);
  }
  let twice = refusal(&|report| {
    let entry = report["format_details"]["tracks"][0].clone();
    report["format_details"]["tracks"].as_array_mut().unwrap().push(entry);
  });
  assert_eq!(twice, "the entries of tracks are not in the order of their streams");
}

#[test]
fn each_refusal_of_the_format_details_says_what_is_wrong() {
  let report = written(&document(vec![information_element(), tracks("A_OPUS")]));
  let refusal = |details: Option<Value>| {
    let mut changed = report.clone();
    match details {
      Some(details) => changed["format_details"] = details,
      None => drop(changed.as_object_mut().unwrap().remove("format_details")),
    }
    serde_json::from_value::<MediaReport>(changed).unwrap_err().to_string()
  };
  assert_eq!(
    refusal(None),
    "the record lacks the format details that its format always has"
  );
  let mut web = report["format_details"].clone();
  web["kind"] = json!("webm");
  web["document_type"] = json!("webm");
  for other in [web, json!({"kind":"future_details"})] {
    assert_eq!(
      refusal(Some(other)),
      "format details are of a kind that the format does not have"
    );
  }
}

/// A later schema table can correct a default, or give one to an element that has none in this version's.
#[test]
fn a_default_is_that_of_the_version_that_wrote_it() {
  let report = written(&document(vec![information_element(), tracks("A_OPUS")]));
  for (member, value) in [
    ("tracks/0/flag_enabled", "0"),
    ("tracks/0/flag_default", "0"),
    ("tracks/0/flag_forced", "1"),
    ("tracks/0/flag_lacing", "0"),
    ("tracks/0/flag_hearing_impaired", "0"),
    ("tracks/0/flag_commentary", "0"),
    ("document_type_version", "4"),
    ("document_type_read_version", "2"),
    ("timestamp_scale", "100"),
  ] {
    let path = format!("/format_details/{member}");
    let later = changed(&report, &[(&path, Some(json!({"value": value, "stored": false})))]);
    is_of_a_later_version(&later);
    let read = serde_json::from_value::<MediaReport>(later).unwrap();
    assert_eq!(read.check_consistency(), Err(OTHER_DEFAULT), "{member}");
    // An entry that is read alone keeps the rule too.
    if let Some(flag) = member.strip_prefix("tracks/0/") {
      let mut track = report["format_details"]["tracks"][0].clone();
      assert!(is_given::<MatroskaTrackDetails>(&track));
      track[flag] = json!({"value": value, "stored": false});
      assert!(!is_given::<MatroskaTrackDetails>(&track), "{member}");
    }
  }
}

/// An error holds such values in what it observed ahead of the tracks, and in its partial report behind them (the review
/// of plan revision 360).
#[test]
fn a_default_of_an_error_is_that_of_the_version_that_wrote_it() {
  let observed = probe_bytes(&document(vec![information_element()])).unwrap_err();
  let bytes = known(vec![information_element(), tracks("A_TEST")]);
  let source = Unmeasured {
    bytes: &bytes,
    fail: true,
  };
  let reported = Prober::new().probe_source(source).unwrap_err();
  for (error, holder, members) in [
    (
      observed,
      "observations",
      &["document_type_version", "document_type_read_version", "timestamp_scale"][..],
    ),
    (
      reported,
      "partial_report",
      &["document_type_version", "timestamp_scale", "tracks/0/flag_enabled"][..],
    ),
  ] {
    let record = serde_json::to_value(error.to_record()).unwrap();
    for member in members {
      let mut later = record.clone();
      let path = format!("/{holder}/format_details/{member}");
      let value = later.pointer_mut(&path).unwrap();
      assert_eq!(value["stored"], false, "{path}");
      value["value"] = json!("9");
      let read = serde_json::from_value::<ErrorRecord>(later.clone()).unwrap_or_else(|error| panic!("{error} {path}"));
      assert_eq!(serde_json::to_value(&read).unwrap(), later);
      assert_eq!(read.check_consistency(), Err(OTHER_DEFAULT), "{path}");
    }
  }
}

#[test]
fn each_fault_of_the_matroska_details_has_a_message_of_its_own() {
  let report = written(&document(vec![information_element(), tracks("A_OPUS")]));
  let further = |offset: u64| json!({"position": {"source_identifier": "0", "offset": offset}});
  let bytes = json!({"encoding": {"kind": "utf8"}, "data": "ff"});
  for (member, value, message) in [
    (
      "document_type",
      json!("webm"),
      "the document type of Matroska details is not their kind",
    ),
    (
      "undecoded_muxing_application",
      bytes,
      "a text of Matroska details holds a null, has both its forms, or keeps bytes of another encoding than UTF-8",
    ),
    (
      "segment_unique_identifier",
      json!("00"),
      "an identifier of a segment is not 16 bytes",
    ),
    (
      "next_segment",
      json!({}),
      "a linked segment has neither an identifier nor a filename",
    ),
    (
      "further_segments",
      json!([further(900), further(900)]),
      "further segments are not at rising positions behind the start of the primary input",
    ),
    (
      "further_segments",
      json!([further(0)]),
      "further segments are not at rising positions behind the start of the primary input",
    ),
    (
      "tracks/0/codec_identifier_data",
      json!("ff"),
      "a codec identifier is not printable ASCII, or its bytes do not give its text",
    ),
    (
      "tracks/0/track_number",
      json!("01"),
      "a decimal string is not canonical decimal within its width",
    ),
    (
      "tracks/0/version_notes",
      json!([note((0x55AF, 4, false), 0)]),
      "a version note has no element identifier with its marker, no place in the primary input or no possible bound",
    ),
  ] {
    let path = format!("/format_details/{member}");
    let error = serde_json::from_value::<MediaReport>(changed(&report, &[(&path, Some(value))])).unwrap_err();
    assert_eq!(error.to_string(), message, "{member}");
  }
}
