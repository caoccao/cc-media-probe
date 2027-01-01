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

//! What bounds a report and an error that a probe gives: the bytes that their details take, the size that the field of a
//! segment can state, and the place where an error stopped, for the reasons that it has
//! (`consistency-check.md` section 6; the review of plan revision 318).

#![cfg(feature = "serde")]

use super::cases::{document, information_element, tracks};
use super::explained::{FIRST, REASONS, known, reason, written};
use super::form::{gives, gives_with};
use super::raw::information_with;
use super::sources::Unmeasured;
use super::warnings::{DIAGNOSTICS, Fact, omitting, with};
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::{Limits, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

const OBSERVED: &str = "/observations/diagnostics";
const DETAILS: &str = "/observations/format_details";
/// The header of a document of the type matroska that states nothing else, and that of its segment.
const LEAST_START: usize = 21;

pub(super) fn warning(code: &str, offset: u64) -> Value {
  json!({"code": code, "message": "a message", "offset": offset, "severity": "warning", "source_identifier": "0"})
}

pub(super) fn is_record(value: &Value) -> bool {
  crate::given::is_given::<ErrorRecord>(value)
}

/// `record` with one more of its observed warnings.
fn warned(record: &Value, code: &str, offset: u64) -> Value {
  let mut record = record.clone();
  let list = record.pointer_mut(OBSERVED).unwrap().as_array_mut().unwrap();
  list.push(warning(code, offset));
  record
}

pub(super) fn failed(bytes: &[u8], limits: Limits) -> Value {
  let error = Prober::new().with_limits(limits).probe_bytes(bytes).unwrap_err();
  serde_json::to_value(error.to_record()).unwrap()
}

#[test]
fn an_error_of_these_formats_has_the_details_of_its_segment() {
  let record = failed(&document(vec![information_element()]), Limits::new());
  assert!(is_record(&record));
  for own in [None, Some(json!({"kind": "future_format"}))] {
    let mut other = record.clone();
    let observations = other["observations"].as_object_mut().unwrap();
    observations.remove("format_details");
    observations.extend(own.map(|own| ("format_details".to_owned(), own)));
    assert!(!crate::given::is_read::<ErrorRecord>(&other));
    // Another format needs none, and one of its own version keeps what it does not know.
    other["format"] = json!("ogg");
    assert!(is_record(&other), "{other}");
  }
}

/// However many entries lack an identity, each has the warning that a probe gives of it: no value tells of a missing
/// `CodecID`, and each other number has one of its own (the review of plan revision 323).
#[test]
fn many_entries_have_the_warnings_of_what_they_lack() {
  let of = |count: u8, lost: &[u32], left_out: u32| {
    let entry = |number: u8| {
      let fields = [
        (0xD7, vec![number]),
        (0x73C5, vec![number]),
        (0x83, vec![2]),
        (0x86, b"A_OPUS".to_vec()),
      ];
      let fields = fields.into_iter().filter(|(identifier, _)| *identifier != left_out);
      let fields = fields.map(|(identifier, data)| {
        let is_lost = lost.contains(&identifier);
        Element::new(identifier, if is_lost { vec![1; 9] } else { data })
      });
      Element::master(0xAE, fields.collect::<Vec<_>>())
    };
    let entries: Vec<Element> = (1..=count).map(entry).collect();
    let bytes = known(vec![information_element(), Element::master(0x1654_AE6B, entries)]);
    let report = written(&bytes);
    assert!(gives(&report));
    report
  };
  for count in [9, 10, 11, 12, 40] {
    let report = of(count, &[], 0x86);
    let own = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
    let missing = || own.iter().filter(|own| own["code"] == "matroska.missing_element");
    assert_eq!(missing().count(), usize::from(count));
    // The review's case has every code changed. One suffices.
    for most in [1, usize::from(count)] {
      let mut changed = report.clone();
      let list = changed.pointer_mut(DIAGNOSTICS).unwrap().as_array_mut().unwrap();
      let missing = list.iter_mut().filter(|own| own["code"] == "matroska.missing_element");
      missing
        .take(most)
        .for_each(|own| own["code"] = json!("matroska.invalid_value"));
      assert!(!gives(&changed), "{most} of {count}");
    }
    let lost = of(count, &[0x73C5, 0x83], 0);
    let own = lost.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
    assert_eq!(own.len(), 2 * usize::from(count));
    let mut fewer = lost.clone();
    fewer.pointer_mut(DIAGNOSTICS).unwrap().as_array_mut().unwrap().pop();
    assert!(!gives(&fewer), "{count}");
    assert!(gives(&omitting(&fewer, 1, 0)), "{count}");
  }
}

/// Nothing was observed behind the place where the probe stopped, and nothing of an input behind its end.
#[test]
fn an_error_observes_nothing_behind_its_stop() {
  let bytes = [&document(vec![information_element()])[..], &[0xEC, 0x90, 0, 0]].concat();
  let truncated = failed(&bytes, Limits::new());
  assert_eq!(truncated["reason"]["kind"], "truncated_input");
  assert_eq!(truncated["offset"], json!(bytes.len()));
  let limited = failed(&bytes, Limits::new().with_work_units(6));
  assert_eq!(limited["reason"]["limit"], "work_units");
  for record in [&truncated, &limited] {
    let stop = record["offset"].as_u64().unwrap();
    assert!(is_record(record));
    for code in [
      "matroska.invalid_value",
      "text.not_decoded",
      "matroska.missing_element",
      "matroska.repeated_segment",
      "matroska.damaged_structure",
      "matroska.webm_profile",
    ] {
      for offset in [stop + 1, 4_096, u64::from(u32::MAX)] {
        assert!(!is_record(&warned(record, code, offset)), "{code} {offset}");
      }
    }
    // The element had its header ahead of the stop, where the details leave that much of the segment open.
    let has_room = record["reason"]["kind"] == "truncated_input";
    assert_eq!(is_record(&warned(record, "matroska.invalid_value", stop - 2)), has_room);
    assert!(!is_record(&warned(record, "matroska.invalid_value", stop - 1)));
    let mut further = record.clone();
    further.pointer_mut(DETAILS).unwrap()["further_segments"] =
      json!([{"position": {"offset": 4_096, "source_identifier": "0"}}]);
    assert!(!is_record(&further));
    let mut nowhere = record.clone();
    nowhere.as_object_mut().unwrap().remove("offset");
    assert!(!crate::given::is_read::<ErrorRecord>(&nowhere));
  }
}

/// A source that failed ended the probe, whatever other reason its error has.
#[test]
fn a_source_failure_stands_beside_another_reason() {
  let bytes = document(vec![information_element()]);
  let source = Unmeasured {
    bytes: &bytes,
    fail: true,
  };
  let error = Prober::new().probe_source(source).unwrap_err();
  let mut record = serde_json::to_value(error.to_record()).unwrap();
  assert_eq!(record["kind"], "source_failed");
  let first = record
    .pointer_mut("/record/first_reasons")
    .unwrap()
    .as_array_mut()
    .unwrap();
  let own = first.iter_mut().find(|own| own["part"] == "discovery").unwrap();
  *own = reason("discovery", "damaged_structure", None);
  for own in [None, Some("damaged_structure")] {
    if let Some(own) = own {
      record["reason"] = json!({"kind": own});
    }
    assert!(is_record(&record), "{own:?}");
    assert!(
      !is_record(&warned(&record, "matroska.trailing_data", bytes.len() as u64 - 1)),
      "{own:?}"
    );
  }
}

/// A size of 2^56 - 1 has every bit of its field set, which says that it is unknown (RFC 8794 section 6.2), and what
/// the walk did not come to the end of has no other size.
#[test]
fn a_segment_that_was_not_walked_states_a_size_that_its_field_can_hold() {
  let time = Element::new(0x4489, 1_024_000.0_f64.to_be_bytes());
  let bytes = known(vec![information_with(vec![time]), tracks("A_TEST")]);
  let units = Prober::new().probe_stream(&bytes[..]).unwrap().usage().work_units();
  let mut held = 0;
  for units in 0..units {
    let prober = Prober::new().with_limits(Limits::new().with_work_units(units));
    let Ok(report) = prober.probe_stream(&bytes[..]) else {
      continue;
    };
    let report = serde_json::to_value(report).unwrap();
    if report["streams"][0]["header_status"]["reason"]["limit"] != "work_units" {
      continue;
    }
    let with = |numerator: u64, denominator: u64| {
      let rate = json!({"numerator": numerator, "denominator": denominator});
      gives_with(&report, &[("/bit_rate", Some(rate))])
    };
    assert!(!with(1 << 49, 1), "{units}");
    // Eight bytes fewer.
    assert!(with((1 << 53) - 1, 16), "{units}");
    held += 1;
  }
  assert!(held > 0);
}

/// A rate beyond the exact range over a second needs 2^50 bytes, whose size takes 8 octets, so the warning of it stands
/// 7 bytes behind the least start.
#[test]
fn a_missing_rate_needs_a_size_field_that_its_headers_leave_room_for() {
  let time = || Element::new(0x4489, 1000.0_f64.to_be_bytes());
  for padding in 0..12_usize {
    let mut fields = vec![Element::new(0x4282, b"matroska")];
    if padding >= 2 {
      fields.push(Element::new(0xEC, vec![0; padding - 2]));
    }
    let elements = [
      information_with(vec![time()]),
      tracks("A_TEST"),
      Element::new(0xEC, [0; 40]),
    ];
    let mut bytes = Element::master(0x1A45_DFA3, fields).build().unwrap();
    bytes.extend(Element::master(0x1853_8067, elements).build().unwrap());
    bytes.truncate(bytes.len() - 20);
    let mut report = written(&bytes);
    assert!(gives(&report));
    let limited = json!({"part": "timing", "reason": {"kind": "limit_exhausted", "limit": "retained_data"}});
    for name in ["bit_rate", "bit_rate_provenance"] {
      report.as_object_mut().unwrap().remove(name);
    }
    report["completeness"]["timing"] = json!("cut_short");
    for path in [REASONS, FIRST] {
      report
        .pointer_mut(path)
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(limited.clone());
    }
    let record = &mut report["completeness"]["record"];
    record["exhausted"] = json!(["retained_data"]);
    record["first_stopped"] = json!([{"limit": "retained_data", "part": "timing"}]);
    assert!(gives(&report), "{padding}");
    let more = if padding >= 2 { padding } else { 0 };
    let start = (LEAST_START + more) as u64;
    let own = json!([warning("value.beyond_exact_range", start)]);
    assert_eq!(gives_with(&report, &[(DIAGNOSTICS, Some(own))]), more >= 7, "{padding}");
  }
}

/// Each element that the details tell of has its bytes in the segment, whether or not its warning was kept.
#[test]
fn a_segment_holds_what_its_details_tell() {
  let link = [Element::new(0x3C_B923, [0; 16]), Element::new(0x3E_83BB, b"b.mkv")];
  let plain = vec![Element::new(0x4489, 1000.0_f64.to_be_bytes())];
  let undecoded = [plain.clone(), vec![Element::new(0x7BA9, [0xFF; 3])]].concat();
  let linked = [plain.clone(), link.to_vec()].concat();
  let dated = [
    plain.clone(),
    vec![Element::new(0x4461, [1; 8]), Element::new(0x4444, [7; 16])],
  ]
  .concat();
  for fields in [plain, undecoded, linked, dated] {
    let bytes = known(vec![information_with(fields), tracks("A_TEST")]);
    let report = written(&bytes);
    // Over a second, the bits of the segment are the rate.
    let own = report["bit_rate"]["numerator"].as_u64().unwrap() / 8;
    let of_bytes = |report: &Value, bytes: u64| {
      let rate = json!({"numerator": bytes * 8, "denominator": 1});
      gives_with(report, &[("/bit_rate", Some(rate))])
    };
    assert!(of_bytes(&report, own));
    for fewer in [1, 2, own - 5] {
      assert!(
        !of_bytes(&report, own - fewer),
        "{fewer} of {own}: {}",
        report["format_details"]
      );
    }
    // The review's case, whose warnings were omitted.
    let mut omitted = report.clone();
    let count = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap().len();
    omitted["diagnostics"] = json!([]);
    omitted["completeness"]["record"]["omitted_diagnostics"] = json!(count.to_string());
    omitted["completeness"]["record"]["exhausted"] = if count > 0 { json!(["diagnostics"]) } else { json!([]) };
    assert!(of_bytes(&omitted, own));
    assert!(!of_bytes(&omitted, 5));
  }
}

/// The header of the document holds its versions, one that was not kept for its length among them.
#[test]
fn an_input_holds_the_header_that_its_versions_take() {
  let bytes = with(&[Fact::Version, Fact::LongVersion]);
  let report = written(&bytes);
  assert!(gives(&report));
  let size = |length: usize| gives_with(&report, &[("/size", Some(json!(length)))]);
  assert!(size(bytes.len()));
  assert!(!size(bytes.len() - 1));
}

/// The bit rate is that of the whole segment, so a reason of one stream explains no missing one.
#[test]
fn a_reason_of_one_stream_explains_no_missing_time() {
  let mut report = written(&with(&[Fact::Duration]));
  for name in ["bit_rate", "bit_rate_provenance"] {
    report.as_object_mut().unwrap().remove(name);
  }
  report["completeness"]["timing"] = json!("cut_short");
  let record = &mut report["completeness"]["record"];
  record["exhausted"] = json!(["retained_data"]);
  record["first_stopped"] = json!([{"limit": "retained_data", "part": "timing"}]);
  let given = |stream: Option<usize>| {
    let mut own = json!({"part": "timing", "reason": {"kind": "limit_exhausted", "limit": "retained_data"}});
    if let Some(stream) = stream {
      own["stream"] = json!(stream);
    }
    let mut report = report.clone();
    for path in [REASONS, FIRST] {
      *report.pointer_mut(path).unwrap() = json!([own]);
    }
    gives(&report)
  };
  assert!(given(None));
  assert!(!given(Some(0)));
}
