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

//! What a report and an error say of values that the specification forbids beside the details that keep them: one
//! warning for each, which names the field and its rule, the damage of what it belongs to, and the external reference
//! that a link lost (plan Phase 5, tasks 1 and 12; `consistency-check.md` section 6).

use super::cases::{details, document, header, information_element, tracks};
use super::raw::{information_with, track_with};
use cc_media_probe::diagnostics::Severity;
use cc_media_probe::model::Identifier;
use cc_media_probe::{Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const INVALID: &str = "matroska.invalid_value";

/// The `Info` whose link of the elements `identifier` and `filename` stores the one without a bit set, and `name`.
fn linking(identifier: u32, filename: u32, name: &[u8], is_name_first: bool) -> Element {
  let mut link = vec![Element::new(identifier, [0; 16]), Element::new(filename, name)];
  if is_name_first {
    link.reverse();
  }
  information_with(link)
}

/// The filename alone names a segment beside an identifier without a bit set, so where the storage has no room for it,
/// the reference is among the omitted ones, whatever the details keep of the link.
#[test]
fn a_refused_filename_beside_an_identifier_without_a_bit_is_an_omitted_reference() {
  let names = [vec![b'n'; 40_000], vec![0xFF; 40_000]];
  for (identifier, filename) in [(0x003C_B923, 0x003C_83AB), (0x003E_B923, 0x003E_83BB)] {
    for name in &names {
      for is_name_first in [false, true] {
        let information = linking(identifier, filename, name, is_name_first);
        let bytes = document(vec![information, tracks("A_TEST")]);
        for limits in [
          Limits::new().with_retained_data(4_000),
          Limits::new().with_working_memory(30_000),
        ] {
          let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
          let segment = details(&report);
          let link = segment.previous_segment().or(segment.next_segment()).unwrap();
          assert!(link.unique_identifier().is_some());
          assert_eq!((link.filename(), link.undecoded_filename()), (None, None));
          assert_eq!(report.external_references(), []);
          assert_eq!(report.completeness().record().omitted_references(), 1);
        }
      }
    }
  }
}

/// Whatever the retained data refuses, a link that names a segment has its reference or is counted, and one that names
/// none is never counted.
#[test]
fn each_link_that_names_a_segment_has_its_reference_or_is_counted() {
  for (name, links) in [(Some(&b"before"[..]), 1), (None, 0)] {
    let link = [
      Some(Element::new(0x003C_B923, [0; 16])),
      name.map(|name| Element::new(0x003C_83AB, name)),
    ];
    let information = information_with(link.into_iter().flatten().collect());
    let bytes = document(vec![information, tracks("A_TEST")]);
    let used = probe_bytes(&bytes).unwrap().usage().retained_data();
    for limit in 0..=used {
      let limits = Limits::new().with_retained_data(limit);
      let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
      let omitted = report.completeness().record().omitted_references();
      assert_eq!(report.external_references().len() as u64 + omitted, links, "{limit}");
      details(&report);
    }
  }
}

/// The messages of the warnings of `code`.
fn messages<'report>(report: &'report MediaReport, code: &str) -> Vec<&'report str> {
  let warnings = report
    .diagnostics()
    .iter()
    .filter(|entry| entry.code().as_str() == code);
  warnings
    .map(|entry| {
      assert_eq!(entry.severity(), &Severity::Warning);
      entry.message()
    })
    .collect()
}

#[test]
fn a_warning_names_the_field_and_its_rule() {
  let not_zero = "the value must not be 0";
  for (identifier, data, expected) in [
    (0xD7, &[0][..], format!("TrackNumber: {not_zero}")),
    (0x73C5, &[0], format!("TrackUID: {not_zero}")),
    (0x83, &[0], format!("TrackType: {not_zero}")),
    (
      0xD7,
      &[0; 9],
      "TrackNumber: an integer must have at most 8 bytes".to_owned(),
    ),
    (
      0x86,
      b"A_\xFF",
      "CodecID: the text must hold printable ASCII alone".to_owned(),
    ),
  ] {
    let report = probe_bytes(&document(vec![information_element(), track_with(identifier, data)])).unwrap();
    assert_eq!(messages(&report, INVALID), [expected]);
  }
  let bit = "at least one bit must be set";
  let float = "a floating-point number must have 0, 4 or 8 bytes";
  let length = "the data must have the length that the specification gives the element";
  for (identifier, data, expected) in [
    (0x002A_D7B1, &[0][..], format!("TimestampScale: {not_zero}")),
    (
      0x4489,
      &[0; 8],
      "Duration: the value must be a finite number above 0".to_owned(),
    ),
    (0x4489, &[1; 5], format!("Duration: {float}")),
    (0x4461, &[1; 5], "DateUTC: a date must have 0 or 8 bytes".to_owned()),
    (0x73A4, &[0; 16], format!("SegmentUUID: {bit}")),
    (0x003C_B923, &[0; 16], format!("PrevUUID: {bit}")),
    (0x003E_B923, &[0; 16], format!("NextUUID: {bit}")),
    (0x003E_B923, &[1; 15], format!("NextUUID: {length}")),
    (0x4444, &[1; 15], format!("SegmentFamily: {length}")),
  ] {
    let information = information_with(vec![Element::new(identifier, data)]);
    let report = probe_bytes(&document(vec![information, tracks("A_TEST")])).unwrap();
    assert_eq!(messages(&report, INVALID), [expected]);
  }
  for (identifier, name) in [(0x4287, "DocTypeVersion"), (0x4285, "DocTypeReadVersion")] {
    let fields = [Element::new(0x4282, b"matroska"), Element::new(identifier, [0])];
    let head = Element::master(0x1A45_DFA3, fields).build().unwrap();
    let segment = Element::master(0x1853_8067, [information_element(), tracks("A_TEST")]);
    let report = probe_bytes(&[head, segment.build().unwrap()].concat()).unwrap();
    assert_eq!(messages(&report, INVALID), [format!("{name}: {not_zero}")]);
  }
}

#[test]
fn a_text_that_does_not_decode_is_named() {
  for (identifier, name) in [
    (0x7BA9, "Title"),
    (0x003C_83AB, "PrevFilename"),
    (0x003E_83BB, "NextFilename"),
  ] {
    let information = information_with(vec![Element::new(identifier, [0xFF])]);
    let report = probe_bytes(&document(vec![information, tracks("A_TEST")])).unwrap();
    let expected = format!("{name}: the stored text is not valid UTF-8");
    assert_eq!(messages(&report, "text.not_decoded"), [expected]);
  }
}

/// A type of 0 is outside the profile as any other that none of its codecs has, and breaks a rule of its own.
#[test]
fn a_type_of_0_is_outside_the_profile_too() {
  let segment = Element::master(0x1853_8067, [information_element(), track_with(0x83, &[0])]);
  let segment = segment.build().unwrap();
  for (name, warnings) in [("webm", 1), ("matroska", 0)] {
    let report = probe_bytes(&[header(name), segment.clone()].concat()).unwrap();
    assert_eq!(details(&report).track(0).unwrap().track_type(), Some(0));
    assert_eq!(messages(&report, "matroska.webm_profile").len(), warnings);
    assert_eq!(messages(&report, INVALID).len(), 1);
    assert_eq!(
      report.stream(0).unwrap().unique_identifier().map(Identifier::as_str),
      Some("23")
    );
  }
}

#[cfg(feature = "serde")]
mod reading {
  use super::super::explained::{FIRST, REASONS, known, reason};
  use super::super::form::{gives, gives_with, reads_with};
  use super::super::warnings::omitting;
  use super::{Element, document, information_element, information_with, track_with, tracks};
  use cc_media_probe::error::ErrorRecord;
  use cc_media_probe::{ErrorKind, Limits, Prober, probe_bytes};
  use serde_json::{Value, json};

  /// A document whose only track stores four identities that it cannot have.
  fn four_faults() -> Vec<u8> {
    let fields = [(0xD7, &[0][..]), (0x73C5, &[0]), (0x83, &[0]), (0x86, b"A_\xFF")];
    let fields = fields.map(|(identifier, data)| Element::new(identifier, data));
    let entry = Element::master(0xAE, fields);
    document(vec![information_element(), Element::master(0x1654_AE6B, [entry])])
  }

  #[test]
  fn each_forbidden_value_has_a_warning_of_its_own() {
    let bytes = four_faults();
    let report = serde_json::to_value(probe_bytes(&bytes).unwrap()).unwrap();
    let warnings = report["diagnostics"].as_array().unwrap().clone();
    assert_eq!(warnings.len(), 4);
    let with = |warnings: &[Value]| gives_with(&report, &[("/diagnostics", Some(json!(warnings)))]);
    assert!(with(&warnings));
    for index in 0..4 {
      let mut fewer = warnings.clone();
      fewer.remove(index);
      assert!(!with(&fewer), "{index}");
      assert!(!with(&warnings[index..=index]), "{index}");
      // One element has one offset, so a warning that stands twice tells of one value.
      fewer.push(fewer[0].clone());
      assert!(!with(&fewer), "{index}");
      let mut changed = warnings.clone();
      for (severity, is_read) in [("information", false), ("error", false), ("notice", true)] {
        changed[index]["severity"] = json!(severity);
        assert_eq!(with(&changed), is_read, "{index} {severity}");
      }
    }
    // Those that a limit refused count too, each for one.
    for kept in 0..4_u64 {
      let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
      let report = serde_json::to_value(prober.probe_bytes(&bytes).unwrap()).unwrap();
      assert!(gives(&report));
      let omitted = "/completeness/record/omitted_diagnostics";
      assert_eq!(report.pointer(omitted), Some(&json!((4 - kept).to_string())));
      assert!(!gives(&omitting(&report, 3 - kept, 0)), "{kept}");
    }
  }

  /// A version that is missing for its length has a warning of its own, beside those of the values that are held.
  #[test]
  fn the_warning_of_a_value_excuses_no_missing_version() {
    let versions =
      ["document_type_version", "document_type_read_version"].map(|name| format!("/format_details/{name}"));
    let report = probe_bytes(&document(vec![information_element(), track_with(0xD7, &[0])])).unwrap();
    let report = serde_json::to_value(report).unwrap();
    for version in &versions {
      assert!(!gives_with(&report, &[(version, None)]), "{version}");
    }
    let fields = [Element::new(0x4282, b"matroska"), Element::new(0x4287, [0; 9])];
    let head = Element::master(0x1A45_DFA3, fields).build().unwrap();
    let segment = Element::master(0x1853_8067, [information_element(), tracks("A_TEST")]);
    let report = probe_bytes(&[head, segment.build().unwrap()].concat()).unwrap();
    let report = serde_json::to_value(report).unwrap();
    assert!(report.pointer(&versions[0]).is_none());
    assert!(!gives_with(&report, &[(&versions[1], None)]));
    let mut warning = report["diagnostics"][0].clone();
    warning["severity"] = json!("information");
    assert!(!gives_with(&report, &[("/diagnostics", Some(json!([warning])))]));
  }

  /// No width of a duration gives a time without a scale that a segment can have.
  #[test]
  fn a_scale_that_gives_no_time_does_so_for_every_width() {
    let sound = serde_json::to_value(probe_bytes(&document(vec![information_element(), tracks("A_TEST")])).unwrap());
    let sound = sound.unwrap();
    for data in [&[0][..], &[1; 9]] {
      let duration = Element::new(0x4489, 1250.5_f64.to_be_bytes());
      let information = information_with(vec![Element::new(0x002A_D7B1, data), duration]);
      let report = probe_bytes(&document(vec![information, tracks("A_TEST")])).unwrap();
      let mut report = serde_json::to_value(report).unwrap();
      let duration = report.pointer_mut("/format_details/stored_duration").unwrap();
      duration["width"] = json!("extended");
      assert!(gives(&report));
      for members in [
        &["/duration", "/duration_provenance"][..],
        &["/bit_rate", "/bit_rate_provenance"],
        &["/duration", "/duration_provenance", "/bit_rate", "/bit_rate_provenance"],
      ] {
        let given: Vec<_> = members
          .iter()
          .map(|path| (*path, sound.pointer(path).cloned()))
          .collect();
        assert!(!gives_with(&report, &given), "{members:?} {data:?}");
      }
      let exact = json!([{
        "field": "duration", "numerator": "9007199254740993", "denominator": "2",
        "inputs": [{"name": "duration", "value": "1"}, {"name": "timestamp_scale", "value": "1"}],
      }]);
      assert!(!gives_with(&report, &[("/format_details/exact_values", Some(exact))]));
      for status in ["established", "not_available_by_design"] {
        assert!(!reads_with(&report, &[("/completeness/timing", Some(json!(status)))]));
      }
    }
    // A width that only a newer version knows gives any time beside a sound one.
    let mut newer = sound.clone();
    newer["format_details"]["stored_duration"]["width"] = json!("extended");
    assert!(gives(&newer));
  }

  /// Whether a probe gives the error record whose observations are those of `record`, with those first reasons.
  fn gives_reasons(record: &Value, reasons: &[Value]) -> bool {
    let mut changed = record.clone();
    changed["record"]["first_reasons"] = json!(reasons);
    crate::given::is_given::<ErrorRecord>(&changed)
  }

  #[test]
  fn an_error_tells_why_the_time_that_it_observed_is_none() {
    let scale = Element::new(0x002A_D7B1, [0]);
    let duration = Element::new(0x4489, f64::NAN.to_be_bytes());
    for (more, is_forbidden) in [
      (vec![scale.clone()], true),
      (vec![duration.clone()], true),
      (vec![scale, duration], true),
      (vec![Element::new(0x4489, 1250.5_f64.to_be_bytes())], false),
    ] {
      let error = probe_bytes(&document(vec![information_with(more)])).unwrap_err();
      assert_eq!(error.kind(), &ErrorKind::NoStreamInventory);
      let record = serde_json::to_value(error.to_record()).unwrap();
      let first = record["record"]["first_reasons"].as_array().unwrap().clone();
      assert!(gives_reasons(&record, &first));
      let others: Vec<Value> = first
        .iter()
        .filter(|reason| reason["part"] != json!("timing"))
        .cloned()
        .collect();
      assert_eq!(others.len() + usize::from(is_forbidden), first.len());
      assert_eq!(gives_reasons(&record, &others), !is_forbidden);
      for (kind, is_told) in [
        ("damaged_structure", true),
        ("future_reason", true),
        ("truncated_input", false),
      ] {
        let mut told = others.clone();
        told.push(reason("timing", kind, None));
        assert_eq!(gives_reasons(&record, &told), is_told || !is_forbidden, "{kind}");
      }
    }
  }

  /// Every diagnostic that excuses something is a warning.
  #[test]
  fn an_information_excuses_nothing() {
    let first = known(vec![information_element(), tracks("A_TEST")]);
    let trailing = [&first[..], &[0]].concat();
    let report = cc_media_probe::probe_stream(trailing.as_slice()).unwrap();
    let report = serde_json::to_value(report).unwrap();
    let mut diagnostics = report["diagnostics"].clone();
    assert_eq!(diagnostics[0]["code"], json!("matroska.trailing_data"));
    diagnostics[0]["severity"] = json!("information");
    assert!(!gives_with(&report, &[("/diagnostics", Some(diagnostics))]));
    for list in [REASONS, FIRST] {
      assert_eq!(report.pointer(list), Some(&json!([])));
    }
  }
}
