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

//! Where the warnings of a report, or of an error's observations, can stand: each at its element, and all of them in
//! one input (JSON guide section 8; the review of plan revision 315).

#![cfg(feature = "serde")]

use super::explained::written;
use super::form::reads_with;
use super::raw::information_with;
use super::warnings::{DIAGNOSTICS, Fact, header_length, omitting, with};
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::{Limits, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

const OBSERVED: &str = "/observations/diagnostics";
/// The ID and the size of a `Segment` of 90 bytes.
const SEGMENT_HEADER: [u8; 5] = [0x18, 0x53, 0x80, 0x67, 0xDA];
const INCOMPLETE_HEADER: &str = "matroska.incomplete_header";

/// The offsets at which `report` reads once its warning at `index` stands there.
fn places(report: &Value, index: usize, length: usize) -> Vec<usize> {
  let warnings = report.pointer(DIAGNOSTICS).unwrap();
  let is_read = |offset: &usize| {
    let mut changed = warnings.clone();
    changed[index]["offset"] = json!(offset);
    reads_with(report, &[(DIAGNOSTICS, Some(changed))])
  };
  (0..length.saturating_add(9)).filter(is_read).collect()
}

/// The place in the list of the warning whose code or message starts with `start`, and its offset.
fn warning(report: &Value, start: &str) -> (usize, usize) {
  let all = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
  let is_meant = |own: &Value| {
    ["code", "message"]
      .iter()
      .any(|name| own[*name].as_str().unwrap().starts_with(start))
  };
  let index = all.iter().position(is_meant).unwrap();
  let offset = all[index]["offset"].as_u64().unwrap();
  (index, usize::try_from(offset).unwrap())
}

/// A document with each of `facts` and a duration, whose bit rate gives the bytes of its segment.
fn timed(facts: &[Fact]) -> Vec<u8> {
  with(&[&[Fact::Duration], facts].concat())
}

/// The bytes of a segment say where its data start at the latest, whatever tells of them otherwise.
#[test]
fn a_version_is_warned_of_ahead_of_the_segment() {
  let bytes = timed(&[Fact::Version]);
  let report = written(&bytes);
  let (index, own) = warning(&report, "DocType");
  // The version has a byte behind its ID and its size.
  let latest = header_length(&bytes) - 4;
  let expected: Vec<usize> = (5..=latest).collect();
  assert!(expected.contains(&own));
  assert_eq!(places(&report, index, bytes.len()), expected);
}

#[test]
fn trailing_data_stand_behind_the_segment() {
  let bytes = [timed(&[]), vec![0; 6]].concat();
  let report = written(&bytes);
  assert_eq!(report["size"], json!(bytes.len()));
  let (index, own) = warning(&report, "matroska.trailing_data");
  let size = own - header_length(&bytes) - 5;
  // The least headers of a document of the type matroska are 21 bytes long.
  let expected: Vec<usize> = (21 + size..bytes.len()).collect();
  assert!(expected.contains(&own));
  assert_eq!(places(&report, index, bytes.len()), expected);
}

/// The two quantities name one place, which says where the data start, so each warning of an element has the bounds of
/// that start.
#[test]
fn a_time_and_a_rate_are_warned_of_at_one_place() {
  let bytes = with(&[Fact::Version, Fact::Time, Fact::Number, Fact::Title]);
  let report = written(&bytes);
  let start = header_length(&bytes) + 5;
  let all = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
  let exact: Vec<usize> = (0..all.len())
    .filter(|index| all[*index]["code"] == "value.beyond_exact_range")
    .collect();
  assert_eq!(exact.len(), 2);
  for index in exact {
    assert_eq!(places(&report, index, bytes.len()), [start]);
  }
  let (version, _) = warning(&report, "DocType");
  assert_eq!(
    places(&report, version, bytes.len()),
    (5..=start - 9).collect::<Vec<_>>()
  );
  let (title, _) = warning(&report, "text.not_decoded");
  // Info must precede Tracks. The title can follow any subset of
  // MuxingApp (6), WritingApp (8) and Duration (11), all intact.
  let inside = [0, 6, 8, 11, 14, 17, 19, 25].map(|before| start + 5 + before);
  assert_eq!(places(&report, title, bytes.len()), inside);
}

#[test]
fn no_two_elements_are_warned_of_at_one_place() {
  let bytes = with(&[Fact::Number, Fact::Codec, Fact::Unique, Fact::Title]);
  let report = written(&bytes);
  let all = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap().clone();
  assert_eq!(all.len(), 4);
  for (index, own) in all.iter().enumerate() {
    for other in all.iter().filter(|other| *other != own) {
      let other = usize::try_from(other["offset"].as_u64().unwrap()).unwrap();
      let read = places(&report, index, bytes.len());
      assert!((other - 1..=other + 1).all(|offset| !read.contains(&offset)), "{own}");
    }
  }
}

/// What the `EBML` header holds and what the segment holds are told apart by one start of the data for all warnings.
#[test]
fn the_warnings_have_one_layout() {
  let whole = with(&[Fact::Version, Fact::Number]);
  // The details tell of everything ahead of the padding but the byte of the number 0, which an element without data has
  // too. So the data start where they do, or as many bytes behind that.
  let padding = Element::new(0xEC, [0; 20]).build().unwrap();
  let start = header_length(&whole) + 5;
  let starts = start..=start + padding.len() + 1;
  let bytes = [whole, padding].concat();
  let report = written(&bytes);
  let mut warnings = report.pointer(DIAGNOSTICS).unwrap().clone();
  let [version, number] = ["DocType", "TrackNumber"].map(|name| warning(&report, name).0);
  let mut read = |own: usize, other: usize| {
    warnings[version]["offset"] = json!(own);
    warnings[number]["offset"] = json!(other);
    reads_with(&report, &[(DIAGNOSTICS, Some(warnings.clone()))])
  };
  // The version precedes the data by at least 9 bytes. TrackNumber follows the
  // Tracks and TrackEntry headers, which take at least 7 bytes together. Its
  // two bytes also precede two more entries of 20 bytes each. The 19
  // bytes of Info (header, MuxingApp and WritingApp) have to fit entirely
  // before Tracks or entirely after the third entry.
  let information = information_with(vec![]).build().unwrap().len();
  for own in (5..bytes.len() - 2).step_by(3) {
    for other in 5..bytes.len() - 2 {
      let suits = |setting: usize, value: usize| {
        // TrackUID (4), TrackType (3) and CodecID (8) must share
        // the two gaps on either side of the empty TrackNumber.
        let first = (setting + 9).max(*starts.start());
        first <= *starts.end()
          && [0, 3, 4, 7, 8, 11, 12, 15].iter().any(|before| {
            let after = 15 - before;
            let fits = |left, right| first + left + 7 + before <= value && value + 42 + after + right <= bytes.len();
            fits(information, 0) || fits(0, information)
          })
      };
      assert_eq!(
        read(own, other),
        suits(own, other) || suits(other, own),
        "{own} {other}"
      );
    }
  }
}

fn reads(record: &Value) -> bool {
  serde_json::from_value::<ErrorRecord>(record.clone()).is_ok()
}

fn failed(bytes: &[u8]) -> Value {
  serde_json::to_value(probe_bytes(bytes).unwrap_err().to_record()).unwrap()
}

/// `record` without the warnings of `code`, and with so many omitted ones.
fn without(record: &Value, code: &str, omitted: u64) -> Value {
  let mut record = record.clone();
  let list = record.pointer_mut(OBSERVED).unwrap().as_array_mut().unwrap();
  list.retain(|own| own["code"] != code);
  record["record"]["omitted_diagnostics"] = json!(omitted.to_string());
  record["record"]["exhausted"] = if omitted > 0 { json!(["diagnostics"]) } else { json!([]) };
  record
}

fn versioned(fields: Vec<Element>) -> Vec<u8> {
  let mut all = vec![Element::new(0x4282, b"matroska")];
  all.extend(fields);
  Element::master(0x1A45_DFA3, all).build().unwrap()
}

/// The error that the review of plan revision 315 read. The details lack what they lack in that of a header which the
/// input's end cut, so only a warning tells the two apart.
#[test]
fn an_error_warns_of_each_version_that_it_lacks() {
  let long = |identifier| Element::new(identifier, [0; 9]);
  for (fields, count) in [(vec![long(0x4285)], 1), (vec![long(0x4287), long(0x4285)], 2)] {
    let mut bytes = versioned(fields);
    bytes.extend(SEGMENT_HEADER);
    for information in [None, Some(information_with(vec![Element::new(0x7BA9, b"a")]))] {
      let is_known = information.is_some();
      bytes.extend(information.into_iter().flat_map(|own| own.build().unwrap()));
      let record = failed(&bytes);
      assert_eq!(record["reason"]["kind"], "truncated_input");
      assert!(reads(&record));
      assert!(!reads(&without(&record, "matroska.invalid_value", 0)));
      // One can be that of a header that was cut, unless something of the segment was observed.
      for omitted in 1..=3 {
        let is_told = omitted >= count || !is_known;
        assert_eq!(
          reads(&without(&record, "matroska.invalid_value", omitted)),
          is_told,
          "{count} {omitted}"
        );
      }
    }
  }
}

#[test]
fn a_header_that_was_cut_has_a_warning_of_its_own() {
  let header = versioned(vec![
    Element::new(0x4287, [4]),
    Element::new(0x4285, [2]),
    Element::new(0xEC, [0; 9]),
  ]);
  let first = versioned(Vec::new()).len();
  let whole = [&header[..], &SEGMENT_HEADER].concat();
  assert_eq!(failed(&whole).pointer(OBSERVED), Some(&json!([])));
  let mut held = 0;
  for length in first..header.len() {
    let record = failed(&header[..length]);
    let details = &record["observations"]["format_details"];
    let expected = json!([{
      "code": INCOMPLETE_HEADER,
      "message": "the EBML header was not read to its end",
      "offset": 0,
      "severity": "warning",
      "source_identifier": "0"
    }]);
    assert_eq!(record.pointer(OBSERVED), Some(&expected), "{length}");
    assert!(reads(&record), "{length}");
    let is_whole =
      details.get("document_type_version").is_some() && details.get("document_type_read_version").is_some();
    assert_eq!(reads(&without(&record, INCOMPLETE_HEADER, 0)), is_whole, "{length}");
    assert!(reads(&without(&record, INCOMPLETE_HEADER, 1)), "{length}");
    for offset in [1, 5, 40] {
      let mut moved = record.clone();
      moved.pointer_mut(OBSERVED).unwrap()[0]["offset"] = json!(offset);
      assert!(!reads(&moved), "{length} {offset}");
    }
    held += usize::from(!is_whole);
  }
  assert!(held > 0);
}

/// A limit that ends the probe in the header keeps the warning, or counts it.
#[test]
fn a_limit_that_ends_the_probe_in_the_header_tells_so() {
  let bytes = [&versioned(vec![Element::new(0x4285, [0; 9])])[..], &SEGMENT_HEADER].concat();
  let mut cut = 0;
  for kept in 0..2 {
    for units in 0..40 {
      let limits = Limits::new().with_work_units(units).with_diagnostics(kept);
      let error = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap_err();
      let record = serde_json::to_value(error.to_record()).unwrap();
      assert!(reads(&record), "{kept} {units} {record}");
      let Some(list) = record.pointer(OBSERVED) else {
        continue;
      };
      let own = list.as_array().unwrap();
      cut += usize::from(own.iter().any(|own| own["code"] == INCOMPLETE_HEADER));
    }
  }
  assert!(cut > 0);
}

/// A report has a segment, so its header was read.
#[test]
fn no_report_warns_of_a_header_that_was_cut() {
  let report = written(&with(&[]));
  let mut warning = written(&with(&[Fact::Number])).pointer(DIAGNOSTICS).unwrap()[0].clone();
  warning["code"] = json!(INCOMPLETE_HEADER);
  warning["offset"] = json!(0);
  assert!(!reads_with(&report, &[(DIAGNOSTICS, Some(json!([warning])))]));
  assert!(reads_with(&omitting(&report, 1, 0), &[]));
}
