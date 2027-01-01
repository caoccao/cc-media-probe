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

//! What a report says holds in one account of its input: the start of the first segment, what became of the input's
//! length, and what each omitted diagnostic is of (`consistency-check.md` section 6; the review of plan
//! revision 316).

#![cfg(feature = "serde")]

use super::cases::{document, information_element, tracks};
use super::explained::{FIRST, REASONS, known, reason, written};
use super::form::{gives, gives_with};
use super::given::{Verdict, verdict};
use super::raw::information_with;
use super::warnings::{DIAGNOSTICS, Fact, header_length, with};
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::{Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

const RECORD: &str = "/completeness/record";
const EXACT: &str = "value.beyond_exact_range";

fn list<'report>(report: &'report mut Value, path: &str) -> &'report mut Vec<Value> {
  report.pointer_mut(path).unwrap().as_array_mut().unwrap()
}

/// A warning of `code` at `offset`, of an element of the input.
fn warning(code: &str, offset: usize) -> Value {
  json!({"code": code, "message": "a message", "offset": offset, "severity": "warning", "source_identifier": "0"})
}

/// `report` without its reasons of that `kind`, which are none of its first ones.
fn without(report: &Value, kind: &str) -> Value {
  let mut changed = report.clone();
  let is_other = |own: &Value| own["reason"]["kind"] != kind;
  assert!(report.pointer(FIRST).unwrap().as_array().unwrap().iter().all(is_other));
  list(&mut changed, REASONS).retain(is_other);
  changed
}

/// The report of a stream of `bytes` or, with `is_known`, of the bytes themselves, within so many `units` of work.
fn within(bytes: &[u8], units: u64, is_known: bool) -> Option<Value> {
  let prober = Prober::new().with_limits(Limits::new().with_work_units(units));
  let report = if is_known {
    prober.probe_bytes(bytes)
  } else {
    prober.probe_stream(bytes)
  };
  Some(serde_json::to_value(report.ok()?).unwrap())
}

/// The warnings of the duration and the bit rate say where the segment starts, so its bytes end behind the input
/// however short its headers could be.
#[test]
fn a_segment_that_the_input_cuts_has_its_reason() {
  // The header states both versions, so that it is longer than a document of its type needs.
  let versions = [
    Element::new(0x4282, b"matroska"),
    Element::new(0x4287, [4]),
    Element::new(0x4285, [2]),
  ];
  let time = Element::new(0x4489, 1e300_f64.to_be_bytes());
  let elements = [
    information_with(vec![time]),
    tracks("A_TEST"),
    Element::new(0xEC, [0; 40]),
  ];
  let mut whole = Element::master(0x1A45_DFA3, versions).build().unwrap();
  whole.extend(Element::master(0x1853_8067, elements).build().unwrap());
  let units = probe_bytes(&whole).unwrap().usage().work_units();
  let mut held = 0;
  for cut in 1..40 {
    let bytes = &whole[..whole.len() - cut];
    for units in 0..units {
      let Some(report) = within(bytes, units, true) else {
        continue;
      };
      assert!(gives(&report));
      let has_a_rate = report["format_details"]["exact_values"].as_array().unwrap().len() == 2;
      let is_first = report.pointer(FIRST).unwrap()[0]["reason"]["kind"] == "truncated_input";
      if !has_a_rate || is_first {
        continue;
      }
      assert!(!gives(&without(&report, "truncated_input")), "{cut} {units}");
      held += 1;
    }
  }
  assert!(held > 0);
}

/// What ended the walk in the segment kept it from any data behind that, and no storage refused a length.
#[test]
fn an_omitted_diagnostic_explains_no_length_that_the_walk_never_met() {
  let bytes = with(&[]);
  let all = Prober::new().probe_stream(&bytes[..]).unwrap().usage().work_units();
  let mut held = 0;
  for units in 0..all {
    let Some(report) = within(&bytes, units, false) else {
      continue;
    };
    assert!(gives(&report));
    let mut changed = without(&report, "end_of_input_not_observed");
    let record = changed.pointer_mut(RECORD).unwrap();
    record["omitted_diagnostics"] = json!("1");
    record["exhausted"].as_array_mut().unwrap().push(json!("diagnostics"));
    assert!(!gives(&changed), "{units}");
    held += 1;
  }
  assert!(held > 5);
}

/// A segment behind the header of another one stands in no document of its own.
#[test]
fn a_repeated_segment_shares_no_byte_with_a_document() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let repeated = first[header_length(&first)..].to_vec();
  let bytes = [&first[..], &repeated, &first, &repeated].concat();
  let report = written(&bytes);
  let next = first.len() + repeated.len();
  let positions = &report["format_details"]["further_segments"];
  assert_eq!(
    positions,
    &json!([{"position": {"offset": next, "source_identifier": "0"}}])
  );
  let given = |offset: usize| {
    let warnings = json!([warning("matroska.repeated_segment", offset)]);
    gives_with(&report, &[(DIAGNOSTICS, Some(warnings))])
  };
  assert!(given(first.len()));
  for offset in next - 4..next + 10 {
    assert!(!given(offset), "{offset}");
  }
  assert!(given(next - 5) && given(next + 10));
}

/// Data that start no document count as the end of the input, behind which nothing is read.
#[test]
fn trailing_data_leave_no_end_unobserved() {
  let bytes = with(&[Fact::Trailing]);
  let measured = written(&bytes);
  let stream = serde_json::to_value(Prober::new().probe_stream(&bytes[..]).unwrap()).unwrap();
  assert!(stream.get("size").is_none());
  let limited = |name: &str| json!({"part": "discovery", "reason": {"kind": "limit_exhausted", "limit": name}});
  let with = |report: &Value, own: Value| {
    let mut report = report.clone();
    report.as_object_mut().unwrap().remove("media_type");
    report["completeness"]["discovery"] = json!("incomplete");
    if let Some(limit) = own["reason"].get("limit").cloned() {
      let record = report.pointer_mut(RECORD).unwrap();
      record["exhausted"] = json!([limit]);
      record["first_stopped"] = json!([{"limit": limit, "part": "discovery"}]);
    }
    list(&mut report, REASONS).push(own.clone());
    list(&mut report, FIRST).push(own);
    verdict::<MediaReport>(&report)
  };
  for report in [&measured, &stream] {
    assert!(gives(report));
    assert_eq!(
      with(report, reason("discovery", "damaged_structure", None)),
      Verdict::Given
    );
    assert_eq!(with(report, limited("working_memory")), Verdict::Given);
    for (kind, own) in [
      ("end_of_input_not_observed", Verdict::Later),
      ("truncated_input", Verdict::Later),
      // The entry of a source that failed says so, which the reader asks for.
      ("source_failed", Verdict::Malformed),
      ("range_unavailable", Verdict::Later),
    ] {
      assert_eq!(with(report, reason("discovery", kind, None)), own, "{kind}");
    }
    for limit in ["bytes_read", "work_units", "nesting_depth"] {
      assert_eq!(with(report, limited(limit)), Verdict::Later, "{limit}");
    }
  }
}

/// A quantity that the report has in its plain form is within the exact range, and one of which nothing says that it
/// is not has no warning.
#[test]
fn a_warning_of_the_exact_range_is_of_a_quantity_beyond_it() {
  let start = |bytes: &[u8]| header_length(bytes) + 5;
  for (facts, times) in [(&[][..], 0), (&[Fact::Duration], 0), (&[Fact::Time], 2)] {
    let bytes = with(facts);
    let report = written(&bytes);
    let own = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
    assert_eq!(own.len(), times);
    for offset in [0, start(&bytes)] {
      let mut more = own.clone();
      more.push(warning(EXACT, offset));
      assert!(
        !gives_with(&report, &[(DIAGNOSTICS, Some(json!(more)))]),
        "{facts:?} {offset}"
      );
    }
  }
}

/// The bit rate is computed from the duration, so a report that has it had the duration too.
#[test]
fn a_bit_rate_stands_beside_its_duration() {
  let report = written(&with(&[Fact::Duration]));
  let limited = json!([{"part": "timing", "reason": {"kind": "limit_exhausted", "limit": "retained_data"}}]);
  let cut = [
    ("/completeness/timing", Some(json!("cut_short"))),
    (REASONS, Some(limited.clone())),
    (FIRST, Some(limited)),
    ("/completeness/record/exhausted", Some(json!(["retained_data"]))),
    (
      "/completeness/record/first_stopped",
      Some(json!([{"limit": "retained_data", "part": "timing"}])),
    ),
  ];
  let [duration, rate] = [
    ["/duration", "/duration_provenance"],
    ["/bit_rate", "/bit_rate_provenance"],
  ]
  .map(|names| names.map(|name| (name, None)).to_vec());
  let given = |lost: &[(&'static str, Option<Value>)]| gives_with(&report, &[&cut[..], lost].concat());
  assert!(given(&[]));
  assert!(given(&rate));
  assert!(!given(&duration));
  assert!(given(&[&duration[..], &rate].concat()));
}

/// The storage alone keeps a quantity beyond the exact range from its other form.
#[test]
fn a_time_that_stands_nowhere_was_refused_by_the_storage() {
  let bytes = with(&[Fact::Time]);
  let limits = Limits::new().with_retained_data(u64::MAX);
  let most = Prober::new()
    .with_limits(limits)
    .probe_bytes(&bytes)
    .unwrap()
    .usage()
    .retained_data();
  let mut held = 0;
  for retained in (0..most).step_by(5) {
    let limits = Limits::new().with_retained_data(retained);
    let Ok(report) = Prober::new().with_limits(limits).probe_bytes(&bytes) else {
      continue;
    };
    let report = serde_json::to_value(report).unwrap();
    assert!(gives(&report), "{retained}");
    let is_warned = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap().len() == 2;
    let exact = report["format_details"]["exact_values"].as_array().unwrap().len();
    let own = report.pointer(REASONS).unwrap().as_array().unwrap();
    if !is_warned || exact == 2 || own.len() != 1 || own[0]["part"] != "timing" {
      continue;
    }
    let mut changed = report.clone();
    let record = changed.pointer_mut(RECORD).unwrap();
    record["exhausted"] = json!([]);
    record["first_stopped"] = json!([]);
    let other = json!([reason("timing", "unsupported_structure", None)]);
    *changed.pointer_mut(REASONS).unwrap() = other.clone();
    *changed.pointer_mut(FIRST).unwrap() = other;
    assert!(!gives(&changed), "{retained}");
    held += 1;
  }
  assert!(held > 0);
}

/// An error ends ahead of the tracks, before any quantity is computed.
#[test]
fn an_error_warns_of_no_quantity() {
  let record = serde_json::to_value(
    probe_bytes(&document(vec![information_element()]))
      .unwrap_err()
      .to_record(),
  );
  let record = record.unwrap();
  let given = |record: &Value| crate::given::is_given::<ErrorRecord>(record);
  assert!(given(&record));
  for offset in [0, 29] {
    let mut changed = record.clone();
    list(&mut changed, "/observations/diagnostics").push(warning(EXACT, offset));
    assert!(!given(&changed), "{offset}");
  }
}
