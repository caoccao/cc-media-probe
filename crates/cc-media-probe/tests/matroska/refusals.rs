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

//! What the storage refused of a timing, what an error ended for, what an omitted warning takes of the input, and what
//! an encoding that was not read leaves open (`consistency-check.md` section 6; the review of plan revision 317).

#![cfg(feature = "serde")]

use super::cases::{document, information_element, tracks};
use super::explained::{REASONS, known, reason, written};
use super::form::gives;
use super::given::{Verdict, verdict};
use super::warnings::{DIAGNOSTICS, Fact, header_length, with};
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::{Limits, MediaReport, Prober};
use serde_json::{Value, json};

const EXACT: &str = "/format_details/exact_values";
const RECORD: &str = "/completeness/record";
const OBSERVED: &str = "/observations/diagnostics";

fn limited(part: &str, limit: &str) -> Value {
  json!({"part": part, "reason": {"kind": "limit_exhausted", "limit": limit}})
}

/// `report` whose timing was cut short for `own`, and whose discovery fell short for `other`, with so many omitted
/// diagnostics and reasons, where the retained data stopped `stopped` first.
fn cut(report: &Value, own: &Value, other: Option<&Value>, stopped: Option<&str>, omitted: [u64; 2]) -> Value {
  let mut report = report.clone();
  let completeness = &mut report["completeness"];
  completeness["timing"] = json!("cut_short");
  if other.is_some() {
    completeness["discovery"] = json!("incomplete");
  }
  let given: Vec<&Value> = other.into_iter().chain([own]).collect();
  completeness["reasons"] = json!(given);
  let [diagnostics, reasons] = omitted;
  let mut exhausted = Vec::new();
  if stopped.is_some() || reasons > 0 {
    exhausted.push("retained_data");
  }
  if diagnostics > 0 {
    exhausted.push("diagnostics");
  }
  let stops = stopped.map(|part| json!({"limit": "retained_data", "part": part}));
  let record = &mut completeness["record"];
  record["first_reasons"] = json!(given);
  record["first_stopped"] = json!(stops.into_iter().collect::<Vec<_>>());
  record["exhausted"] = json!(exhausted);
  record["omitted_diagnostics"] = json!(diagnostics.to_string());
  record["omitted_reasons"] = json!(reasons.to_string());
  report
}

fn list<'report>(report: &'report mut Value, path: &str) -> &'report mut Vec<Value> {
  report.pointer_mut(path).unwrap().as_array_mut().unwrap()
}

/// `report` without the exact value of `field`, or its plain one.
fn without(report: &Value, field: &str) -> Value {
  let mut report = report.clone();
  list(&mut report, EXACT).retain(|own| own["field"] != field);
  let members = report.as_object_mut().unwrap();
  members.remove(field);
  members.remove(&format!("{field}_provenance"));
  report
}

/// The storage alone keeps a quantity of a segment that has a time from the report, whether its warning is there, was
/// omitted, or never was.
#[test]
fn a_quantity_that_stands_nowhere_was_refused_by_the_storage() {
  let damage = reason("timing", "damaged_structure", None);
  let storage = limited("timing", "retained_data");
  for (fact, warnings) in [(Fact::Time, 2), (Fact::Duration, 0)] {
    let whole = written(&with(&[fact]));
    for fields in [&["duration"][..], &["bit_rate"], &["duration", "bit_rate"]] {
      // Within the exact range the duration is computed ahead of the rate, and is there wherever that one is.
      if fact == Fact::Duration && fields == ["duration"] {
        continue;
      }
      let lacking = fields
        .iter()
        .fold(whole.clone(), |report, field| without(&report, field));
      for omitted in 0..=warnings {
        let mut report = lacking.clone();
        list(&mut report, DIAGNOSTICS).truncate(warnings - omitted);
        let omitted = omitted as u64;
        assert!(
          gives(&cut(&report, &storage, None, Some("timing"), [omitted, 0])),
          "{fields:?} {omitted}"
        );
        assert!(
          !gives(&cut(&report, &damage, None, None, [omitted, 0])),
          "{fields:?} {omitted}"
        );
        assert!(
          gives(&cut(&report, &damage, None, Some("timing"), [omitted, 1])),
          "{fields:?} {omitted}"
        );
      }
    }
  }
}

/// The reason of a refused quantity is of the timing, so it is none that discovery has.
#[test]
fn a_refused_quantity_has_an_omitted_reason_of_its_own() {
  let report = without(&written(&with(&[Fact::Time])), "bit_rate");
  let damage = reason("timing", "damaged_structure", None);
  let other = reason("discovery", "unsupported_structure", None);
  // The reader asks for the reason of a limit that stopped a part, and the check for that of the quantity too.
  for (reasons, own) in [(0, Verdict::Malformed), (1, Verdict::Later), (2, Verdict::Given)] {
    let report = cut(&report, &damage, Some(&other), Some("discovery"), [0, reasons]);
    assert_eq!(verdict::<MediaReport>(&report), own, "{reasons}");
  }
}

/// The bits of the input over a second are few, so their rate has its plain form.
#[test]
fn a_rate_that_the_input_bounds_is_not_beyond_the_exact_range() {
  let bytes = with(&[Fact::Duration]);
  let storage = limited("timing", "retained_data");
  let warned = |report: &Value| {
    let mut report = report.clone();
    let start = header_length(&bytes) + 5;
    list(&mut report, DIAGNOSTICS).push(json!({
      "code": "value.beyond_exact_range", "message": "a message", "offset": start, "severity": "warning",
      "source_identifier": "0",
    }));
    report
  };
  let report = cut(
    &without(&written(&bytes), "bit_rate"),
    &storage,
    None,
    Some("timing"),
    [0, 0],
  );
  assert!(gives(&report));
  assert!(!gives(&warned(&report)));
}

fn is_record(value: &Value) -> bool {
  crate::given::is_given::<ErrorRecord>(value)
}

/// What ended a probe is in its error and in the record of the limits, whatever discovery met first.
#[test]
fn an_error_that_ended_early_met_no_trailing_data() {
  let bytes = document(vec![information_element()]);
  let mut held = 0;
  for units in 0..12 {
    let limits = Limits::new().with_work_units(units);
    let error = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap_err();
    let mut record = serde_json::to_value(error.to_record()).unwrap();
    if record.pointer(OBSERVED).is_none() || record["reason"]["limit"] != "work_units" {
      continue;
    }
    let first = record.pointer_mut("/record/first_reasons").unwrap();
    let discovery = first
      .as_array_mut()
      .unwrap()
      .iter_mut()
      .find(|own| own["part"] == "discovery");
    *discovery.unwrap() = reason("discovery", "damaged_structure", None);
    assert!(is_record(&record), "{units}");
    list(&mut record, OBSERVED).push(json!({
      "code": "matroska.trailing_data", "message": "a message", "offset": bytes.len() - 1, "severity": "warning",
      "source_identifier": "0",
    }));
    assert!(!is_record(&record), "{units}");
    held += 1;
  }
  assert!(held > 3);
}

/// An error ends ahead of every quantity and of the tracks.
#[test]
fn an_error_observes_no_quantity() {
  let error = Prober::new()
    .probe_bytes(&document(vec![information_element()]))
    .unwrap_err();
  let mut record = serde_json::to_value(error.to_record()).unwrap();
  record["record"]["omitted_diagnostics"] = json!("1");
  record["record"]["exhausted"] = json!(["diagnostics"]);
  assert!(is_record(&record));
  let own = written(&with(&[Fact::Time]));
  let size = json!({
    "field": "size", "numerator": "9007199254740993", "inputs": [{"name": "length", "value": "9007199254740993"}],
  });
  let quantities = own.pointer(EXACT).unwrap().as_array().unwrap();
  for quantity in quantities.iter().chain([&size]) {
    let mut changed = record.clone();
    changed["observations"]["format_details"]["exact_values"] = json!([quantity]);
    assert!(!is_record(&changed), "{quantity}");
  }
}

/// Trailing data take a byte behind everything else, whether or not their warning is there.
#[test]
fn omitted_trailing_data_have_room_behind_the_last_document() {
  let whole = written(&known(vec![information_element(), tracks("A_TEST")]).repeat(2));
  let with = |back: u64, omitted: u64| {
    let mut report = without(&whole, "size");
    report["format_details"]["further_segments"][0]["position"] =
      json!({"offset_exact": (u64::MAX - back).to_string(), "source_identifier": "0"});
    let record = report.pointer_mut(RECORD).unwrap();
    record["omitted_diagnostics"] = json!(omitted.to_string());
    record["exhausted"] = json!(["diagnostics"]);
    report
  };
  assert!(gives(&with(11, 1)));
  assert!(!gives(&with(10, 1)));
  // The end that was not observed takes none.
  let mut unobserved = with(10, 1);
  list(&mut unobserved, REASONS).push(reason("discovery", "end_of_input_not_observed", None));
  assert!(gives(&unobserved));
}

/// Without the next encoding or word that there is none, the encodings were not read whole, which discovery tells of
/// the stream.
#[test]
fn an_unknown_next_encoding_has_a_reason_of_its_stream() {
  let whole = written(&known(vec![information_element(), tracks("A_TEST")]));
  let with = |next: Value, own: Option<Value>, omitted: u64| {
    let mut report = whole.clone();
    let mut declaration = json!({
      "scheme": {"namespace": "matroska_content_encryption_algorithm", "value": "5"}, "scope": "encoding_settings",
    });
    declaration
      .as_object_mut()
      .unwrap()
      .extend(next.as_object().unwrap().clone());
    report["streams"][0]["protection"] = json!({
      "declarations": [declaration], "fully_examined": true, "has_sample_descriptions": false,
      "sample_descriptions": [],
    });
    let completeness = &mut report["completeness"];
    if let Some(own) = own {
      completeness["discovery"] = json!("incomplete");
      completeness["reasons"] = json!([own]);
      completeness["record"]["first_reasons"] = json!([own]);
    }
    if omitted > 0 {
      completeness["record"]["omitted_reasons"] = json!(omitted.to_string());
      completeness["record"]["exhausted"] = json!(["retained_data"]);
    }
    gives(&report)
  };
  assert!(with(json!({"has_next_encoding": false}), None, 0));
  assert!(with(json!({"has_next_encoding": true, "encoding_order": 3}), None, 0));
  assert!(!with(json!({}), None, 0));
  let own = |kind: &str, stream: Option<usize>| Some(reason("discovery", kind, stream));
  assert!(with(json!({}), own("damaged_structure", Some(0)), 0));
  assert!(!with(json!({}), own("unsupported_structure", Some(0)), 0));
  assert!(!with(json!({}), own("damaged_structure", None), 0));
  assert!(with(json!({}), own("damaged_structure", None), 1));
}
