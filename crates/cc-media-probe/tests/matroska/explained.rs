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

//! What a report that a probe gives has a reason of discovery for, and what the reasons that it omitted can stand for
//! (`consistency-check.md` section 6; API section 5.3).

#![cfg(feature = "serde")]

use super::cases::{document, header, information_element, tracks};
use super::form::{gives, gives_with};
use cc_media_probe::{Limits, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

const SEGMENT: u32 = 0x1853_8067;
pub(super) const REASONS: &str = "/completeness/reasons";
pub(super) const FIRST: &str = "/completeness/record/first_reasons";

/// A track of `number` with the `fields` behind its number and its type.
fn entry(number: u64, fields: Vec<Element>) -> Element {
  let mut all = vec![Element::unsigned(0xD7, number), Element::unsigned(0x83, 2)];
  all.extend(fields);
  Element::master(0xAE, all)
}

pub(super) fn known(elements: Vec<Element>) -> Vec<u8> {
  [header("matroska"), Element::master(SEGMENT, elements).build().unwrap()].concat()
}

pub(super) fn written(bytes: &[u8]) -> Value {
  serde_json::to_value(probe_bytes(bytes).unwrap()).unwrap()
}

/// `report` with the first `kept` of its reasons alone, and `omitted` more that the retained data had no room for.
fn omitting(report: &Value, kept: usize, omitted: u64) -> Value {
  let mut report = report.clone();
  let completeness = &mut report["completeness"];
  completeness["reasons"].as_array_mut().unwrap().truncate(kept);
  completeness["record"]["omitted_reasons"] = json!(omitted.to_string());
  completeness["record"]["exhausted"] = json!(["retained_data"]);
  report
}

pub(super) fn reason(part: &str, kind: &str, stream: Option<usize>) -> Value {
  let mut reason = json!({"part": part, "reason": {"kind": kind}});
  if let Some(stream) = stream {
    reason["stream"] = json!(stream);
  }
  reason
}

/// What a report lacks once it is taken out.
fn losses() -> [Vec<(&'static str, Option<Value>)>; 3] {
  [
    vec![
      ("/streams/0/unique_identifier", None),
      ("/format_details/tracks/0/track_unique_identifier", None),
    ],
    vec![("/media_type", None)],
    vec![("/bit_rate", None), ("/bit_rate_provenance", None)],
  ]
}

#[test]
fn a_reason_omitted_for_another_part_explains_nothing_of_discovery() {
  let private = Element::master(
    0x1654_AE6B,
    [entry(
      1,
      vec![
        Element::unsigned(0x73C5, 7),
        Element::new(0x86, b"A_OPUS"),
        Element::new(0x63A2, [1; 4]),
      ],
    )],
  );
  let report = written(&known(vec![information_element(), private]));
  assert_eq!(report["completeness"]["discovery"], json!("complete"));
  assert_eq!(
    report.pointer(REASONS).unwrap(),
    &json!([reason("headers", "unsupported_structure", Some(0))])
  );
  let report = omitting(&report, 0, 1);
  assert!(gives(&report));
  for lost in losses() {
    assert!(!gives_with(&report, &lost), "{lost:?}");
  }
  // One omitted reason more is of discovery only where that fell short.
  let more = omitting(&report, 0, 2);
  for lost in losses() {
    assert!(!gives_with(&more, &lost), "{lost:?}");
  }
}

#[test]
fn each_stream_that_lacks_an_identity_has_a_reason_of_its_own() {
  let codec = || vec![Element::new(0x86, b"A_TEST")];
  let entries = (1..4).map(|number| entry(number, codec())).collect::<Vec<_>>();
  let report = written(&known(vec![
    information_element(),
    Element::master(0x1654_AE6B, entries),
  ]));
  let expected: Vec<Value> = (0..3)
    .map(|stream| reason("discovery", "damaged_structure", Some(stream)))
    .collect();
  assert_eq!(report.pointer(REASONS), Some(&Value::Array(expected)));
  for (kept, omitted, is_told) in [
    (3, 0, true),
    (2, 0, false),
    (2, 1, true),
    (1, 1, false),
    (1, 2, true),
    // The first reason of discovery is told by the record, which counts it all the same where the list lacks it.
    (0, 2, false),
    (0, 3, true),
  ] {
    assert_eq!(
      gives(&omitting(&report, kept, omitted)),
      is_told,
      "{kept} and {omitted}"
    );
  }
  // What the other streams lack leaves none for the audio type. The bit rate has none at all: the tags are complete, so
  // the probe walked the segment to its end.
  let [_, no_type, no_rate] = losses();
  assert!(!gives_with(&omitting(&report, 1, 2), &no_type));
  assert!(gives_with(&omitting(&report, 1, 3), &no_type));
  assert!(!gives_with(&omitting(&report, 1, 3), &no_rate));
}

#[test]
fn a_reason_that_hides_nothing_explains_nothing() {
  // A segment filename, which this version does not read, leaves the audio type and the bit rate as they are.
  let mut fields = vec![Element::new(0x7384, b"own name.mkv")];
  fields.extend([
    Element::new(0x4D80, b"Mux"),
    Element::new(0x5741, b"Write"),
    Element::new(0x4489, 1250.5_f64.to_be_bytes()),
  ]);
  let report = written(&known(vec![Element::master(0x1549_A966, fields), tracks("A_TEST")]));
  assert_eq!(
    report.pointer(REASONS).unwrap(),
    &json!([reason("discovery", "unsupported_structure", None)])
  );
  for lost in losses() {
    assert!(!gives_with(&report, &lost), "{lost:?}");
  }
  // A second document hides the audio type, and never the size of the first segment, which ended ahead of it.
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let report = written(&first.repeat(2));
  assert!(report.get("media_type").is_none());
  assert!(!gives_with(&report, &losses()[2]));
  assert!(!gives_with(&omitting(&report, 1, 1), &losses()[2]));
  // The end of an input that was not observed is never the whole cause.
  let limits = Limits::new().with_bytes_read(first.len() as u64);
  let report = Prober::new()
    .with_limits(limits)
    .probe_stream(first.as_slice())
    .unwrap();
  let report = serde_json::to_value(report).unwrap();
  let alone = json!([reason("discovery", "end_of_input_not_observed", None)]);
  assert!(!gives_with(
    &report,
    &[
      (REASONS, Some(alone.clone())),
      (FIRST, Some(alone)),
      ("/completeness/record/exhausted", Some(json!([]))),
      ("/completeness/record/first_stopped", Some(json!([]))),
    ]
  ));
}

#[test]
fn a_version_is_missing_for_a_length_that_no_number_has_or_for_damage() {
  let whole = known(vec![information_element(), tracks("A_TEST")]);
  let segment = &whole[header("matroska").len()..];
  let head = |behind: Vec<u8>| {
    let body = [Element::new(0x4282, b"matroska").build().unwrap(), behind].concat();
    [&Element::new(0x1A45_DFA3, body).build().unwrap()[..], segment].concat()
  };
  let invalid = head(Element::new(0x4287, [0; 9]).build().unwrap());
  let damaged = head(vec![0]);
  for bytes in [&invalid, &damaged] {
    let report = probe_bytes(bytes).unwrap();
    assert_eq!(super::cases::details(&report).document_type_version(), None);
  }
  for member in ["document_type_version", "document_type_read_version"] {
    let path = format!("/format_details/{member}");
    assert!(!gives_with(&written(&whole), &[(path.as_str(), None)]), "{member}");
  }
  assert!(!gives_with(&written(&invalid), &[("/diagnostics", Some(json!([])))]));
}

#[test]
fn another_document_has_the_reason_of_further_segments() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let report = written(&first.repeat(2));
  let further = json!([reason("discovery", "further_segments_not_examined", None)]);
  assert_eq!(report.pointer(REASONS), Some(&further));
  for other in [
    reason("discovery", "unsupported_structure", Some(0)),
    reason("discovery", "unsupported_structure", None),
    reason("discovery", "truncated_input", None),
    reason("discovery", "damaged_structure", None),
  ] {
    let only = [(REASONS, Some(json!([other]))), (FIRST, Some(json!([other])))];
    assert!(!gives_with(&report, &only), "{other}");
    // The reason that is missing can be the one that was omitted, beside no other that has to be, but for one that would
    // have ended the walk ahead of the other document.
    let mut omitted = report.clone();
    *omitted.pointer_mut(REASONS).unwrap() = json!([other]);
    *omitted.pointer_mut(FIRST).unwrap() = json!([other]);
    let is_first = other["reason"]["kind"] != "truncated_input";
    assert_eq!(gives(&omitting(&omitted, 1, 1)), is_first, "{other}");
    assert!(!gives(&omitting(&omitted, 0, 1)), "{other}");
  }
}

#[test]
fn what_ended_the_walk_is_a_reason_of_discovery() {
  let mut cut = document(vec![information_element(), tracks("A_TEST")]);
  cut.extend([0x1F, 0x43, 0xB6, 0x75, 0x90, 0]);
  let report = written(&cut);
  assert_eq!(
    report.pointer(FIRST).unwrap()[1],
    reason("tags", "truncated_input", None)
  );
  // The tags alone tell of the cut, beside a field that this version does not read.
  let own = reason("discovery", "unsupported_structure", None);
  let mut changed = report.clone();
  for list in [REASONS, FIRST] {
    changed.pointer_mut(list).unwrap()[0] = own.clone();
  }
  assert!(!gives(&changed));
  let kept = changed.pointer(REASONS).unwrap().as_array().unwrap().len();
  // That it took the audio type and the bit rate is of the same one reason that was omitted.
  assert!(gives(&omitting(&changed, kept, 1)));
  // Nothing ends a walk in a segment that another document follows.
  let further = reason("discovery", "further_segments_not_examined", None);
  let both = |list: &str| {
    let mut reasons = report.pointer(list).unwrap().as_array().unwrap().clone();
    reasons.insert(1, further.clone());
    Some(Value::Array(reasons))
  };
  assert!(!gives_with(&report, &[(REASONS, both(REASONS))]));
}

#[test]
fn a_bit_rate_fits_ahead_of_the_next_document() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let bytes = first.repeat(2);
  let report = written(&bytes);
  let next = report
    .pointer("/format_details/further_segments/0/position/offset")
    .unwrap();
  assert_eq!(next, &json!(first.len()));
  // The header of the document and that of the segment stand ahead of its data.
  let data = (header("matroska").len() + 5) as u64;
  let most = first.len() as u64 - data;
  let rate = |bytes: u64| json!({"numerator": bytes * 8 * 10_000, "denominator": 12_505});
  let with = |bytes: u64| {
    let rate = rate(bytes);
    let divisor = (1..=12_505_u64)
      .rev()
      .find(|divisor| 12_505 % divisor == 0 && (bytes * 80_000).is_multiple_of(*divisor))
      .unwrap();
    let lowest = |part: &str| json!(rate[part].as_u64().unwrap() / divisor);
    let reduced = json!({"numerator": lowest("numerator"), "denominator": lowest("denominator")});
    gives_with(&report, &[("/bit_rate", Some(reduced))])
  };
  assert!(with(most));
  for impossible in [0, 1, 4, most + 1, bytes.len() as u64, 1_000_000] {
    assert!(!with(impossible), "{impossible}");
  }
}

#[test]
fn a_known_size_is_beside_an_end_that_was_observed() {
  let bytes = known(vec![information_element(), tracks("A_TEST")]);
  let limits = Limits::new().with_bytes_read(bytes.len() as u64);
  let report = Prober::new()
    .with_limits(limits)
    .probe_stream(bytes.as_slice())
    .unwrap();
  let report = serde_json::to_value(report).unwrap();
  assert_eq!(
    report.pointer("/completeness/reasons/1"),
    Some(&reason("discovery", "end_of_input_not_observed", None))
  );
  for size in [bytes.len(), bytes.len() + 100] {
    assert!(!gives_with(&report, &[("/size", Some(json!(size)))]));
  }
  let exact = json!({
    "field": "size", "numerator": "9007199254740993", "inputs": [{"name": "length", "value": "9007199254740993"}],
  });
  assert!(!gives_with(
    &report,
    &[("/format_details/exact_values", Some(json!([exact])))]
  ));
  // Without a size, a report says why, or that other data follow the segment.
  let whole = written(&bytes);
  assert!(!gives_with(&whole, &[("/size", None)]));
  let trailing = [&bytes[..], &[0]].concat();
  let report = serde_json::to_value(cc_media_probe::probe_stream(trailing.as_slice()).unwrap()).unwrap();
  assert!(report.get("size").is_none());
  assert!(gives(&report));
  assert!(!gives_with(&report, &[("/diagnostics", Some(json!([])))]));
}

/// A length beyond the exact range of a JSON number.
const VAST: u64 = (1 << 53) + 1;

/// An input of that length, with nothing but zeros behind its first bytes.
struct Vast(Vec<u8>);

impl cc_media_probe::source::PositionalSource for Vast {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> std::io::Result<usize> {
    let left = usize::try_from(VAST.saturating_sub(position))
      .unwrap_or(usize::MAX)
      .min(buffer.len());
    for (place, byte) in (position..).zip(&mut buffer[..left]) {
      let own = usize::try_from(place).ok().and_then(|place| self.0.get(place));
      *byte = own.copied().unwrap_or_default();
    }
    Ok(left)
  }

  fn length(&mut self) -> std::io::Result<Option<u64>> {
    Ok(Some(VAST))
  }
}

#[test]
fn a_size_that_the_storage_had_no_room_for_is_told_by_its_warning() {
  // Padding up to the end, whose size takes 8 bytes as that of the segment does.
  let elements = tracks("A_TEST").build().unwrap();
  let start = header("matroska").len() as u64 + 12;
  let padding = VAST - start - elements.len() as u64 - 9;
  let padding = Element::new(0xEC, []).with_size(padding).build().unwrap();
  let segment = Element::new(SEGMENT, [elements, padding].concat()).with_size(VAST - start);
  let bytes = [header("matroska"), segment.build().unwrap()].concat();
  let mut refused = 0;
  let used = cc_media_probe::probe_source(Vast(bytes.clone())).unwrap();
  let used = used.usage().retained_data();
  for retained in (used - 800..used).step_by(10) {
    let limits = Limits::new().with_retained_data(retained);
    let Ok(report) = Prober::new().with_limits(limits).probe_source(Vast(bytes.clone())) else {
      continue;
    };
    assert_eq!(report.size(), None);
    let mut diagnostics = report.diagnostics().iter();
    let is_kept = diagnostics.any(|entry| entry.code().as_str() == "value.beyond_exact_range");
    super::cases::details(&report);
    let record = report.completeness().record();
    let has_all = record.omitted_diagnostics() == 0 && record.omitted_reasons() == 0;
    let mut exact = report.format_details().unwrap().exact_values().iter();
    if !is_kept || !has_all || exact.any(|value| value.field() == "size") {
      continue;
    }
    refused += 1;
    let report = serde_json::to_value(&report).unwrap();
    assert!(!gives_with(&report, &[("/diagnostics", Some(json!([])))]));
  }
  assert!(refused > 0);
}

#[test]
fn a_size_holds_the_documents_that_the_report_lists() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let report = written(&first.repeat(3));
  let place = |index: usize| format!("/format_details/further_segments/{index}/position/offset");
  let length = first.len();
  // A document takes ten bytes at the least, and the first one those of its name and of its tracks beside them.
  let least = header("matroska").len() + 10;
  for (index, position, fits) in [
    (0, least, false),
    (0, 2 * length - 10, true),
    (0, 2 * length - 9, false),
    (1, length + 9, false),
    (1, 3 * length - 10, true),
    (1, 3 * length - 9, false),
  ] {
    let path = place(index);
    let changed = gives_with(&report, &[(path.as_str(), Some(json!(position)))]);
    // The bit rate holds the first position to the segment that it gives.
    assert_eq!(changed, fits, "{index} at {position}");
  }
  // What the details tell of the track is all that this one holds.
  let bytes = document(vec![tracks("A_TEST")]);
  let (whole, least) = (written(&bytes), bytes.len());
  assert!(whole.get("bit_rate").is_none());
  assert!(gives_with(&whole, &[("/size", Some(json!(least)))]));
  assert!(!gives_with(&whole, &[("/size", Some(json!(least - 1)))]));
}
