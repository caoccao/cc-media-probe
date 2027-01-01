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

//! What an omitted reason settles in a report that a probe gives, which is no more than one that is given, and where the
//! documents that a report lists can lie (`consistency-check.md` section 6; JSON guide section 7.2).

#![cfg(feature = "serde")]

use super::cases::{document, information_element, tracks};
use super::explained::{FIRST, REASONS, known, reason, written};
use super::form::{gives, gives_with};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

/// The reasons that a report states elsewhere are those that it would give (the review of plan revision 310).
#[test]
fn an_omitted_reason_settles_no_more_than_one_that_is_given() {
  let whole = written(&known(vec![information_element(), tracks("A_TEST")]));
  assert_eq!(whole["media_type"], json!("audio/matroska"));
  let first = json!([reason("discovery", "unsupported_structure", None)]);
  let own = |changes: Vec<(&'static str, Option<Value>)>| {
    let mut paths = vec![
      ("/completeness/discovery", Some(json!("incomplete"))),
      (REASONS, Some(first.clone())),
      (FIRST, Some(first.clone())),
      ("/completeness/record/exhausted", Some(json!(["retained_data"]))),
      ("/completeness/record/omitted_reasons", Some(json!("1"))),
    ];
    paths.extend(changes);
    gives_with(&whole, &paths)
  };
  assert!(own(vec![]));
  // An end that was not observed, and a limit that ended the walk, leave the streams open.
  assert!(!own(vec![("/size", None)]));
  for limit in ["bytes_read", "work_units", "nesting_depth"] {
    let exhausted = if limit == "bytes_read" {
      json!([limit, "retained_data"])
    } else {
      json!(["retained_data", limit])
    };
    let stopped = vec![
      ("/completeness/record/exhausted", Some(exhausted)),
      (
        "/completeness/record/first_stopped",
        Some(json!([{"limit": limit, "part": "discovery"}])),
      ),
    ];
    assert!(!own(stopped.clone()), "{limit}");
    let open = [&stopped[..], &[("/media_type", None)]].concat();
    assert!(own(open), "{limit}");
  }
  let streams = vec![
    (
      "/completeness/record/exhausted",
      Some(json!(["retained_data", "streams"])),
    ),
    (
      "/completeness/record/first_stopped",
      Some(json!([{"limit": "streams", "part": "discovery"}])),
    ),
    ("/completeness/record/omitted_declarations", Some(json!("1"))),
  ];
  assert!(!own(streams.clone()));
  let open = [&streams[..], &[("/media_type", None)]].concat();
  assert!(own(open));
}

/// Damage hides a version of the document type and the storage refuses a reference, so one reason is not both.
#[test]
fn damage_and_a_refusal_are_two_omitted_reasons() {
  let whole = written(&known(vec![information_element(), tracks("A_TEST")]));
  let first = json!([reason("discovery", "unsupported_structure", None)]);
  let own = |omitted: &str, has_a_version: bool, references: &str| {
    let mut changed = whole.clone();
    if !has_a_version {
      let details = changed["format_details"].as_object_mut().unwrap();
      details.remove("document_type_version");
    }
    let completeness = &mut changed["completeness"];
    completeness["discovery"] = json!("incomplete");
    completeness["reasons"] = first.clone();
    let record = &mut completeness["record"];
    record["first_reasons"] = first.clone();
    record["exhausted"] = json!(["retained_data"]);
    record["first_stopped"] = json!([{"limit": "retained_data", "part": "discovery"}]);
    record["omitted_reasons"] = json!(omitted);
    record["omitted_references"] = json!(references);
    gives(&changed)
  };
  for references in ["0", "1"] {
    assert!(own("1", true, references), "{references}");
    assert!(!own("1", false, references), "{references}");
    assert!(own("2", false, references), "{references}");
  }
}

/// A segment that declares more than the input has was cut, whatever else is told of the walk.
#[test]
fn a_bit_rate_beyond_the_input_tells_of_a_cut() {
  let mut bytes = known(vec![
    information_element(),
    tracks("A_TEST"),
    Element::new(0x1254_C367, [0; 40]),
  ]);
  bytes.truncate(bytes.len() - 30);
  let report = written(&bytes);
  let own = report.pointer(REASONS).unwrap().as_array().unwrap();
  assert_eq!(own[1], reason("discovery", "truncated_input", None));
  let damaged = |omitted: &str| {
    let mut changed = report.clone();
    for list in [REASONS, FIRST] {
      for own in changed.pointer_mut(list).unwrap().as_array_mut().unwrap() {
        own["reason"] = json!({"kind": "damaged_structure"});
      }
    }
    let record = &mut changed["completeness"]["record"];
    record["omitted_reasons"] = json!(omitted);
    record["exhausted"] = json!(["retained_data"]);
    gives(&changed)
  };
  assert!(!damaged("0"));
  assert!(damaged("1"));
}

#[test]
fn a_link_that_was_not_kept_has_a_limit_of_discovery() {
  let mut fields = vec![
    Element::new(0x4D80, b"Mux"),
    Element::new(0x5741, b"Write"),
    Element::new(0x73A4, [1; 16]),
  ];
  fields.push(Element::new(0x003C_B923, [3; 16]));
  let whole = written(&known(vec![Element::master(0x1549_A966, fields), tracks("A_TEST")]));
  assert_eq!(whole["completeness"]["discovery"], json!("complete"));
  let refused = |part: &str, stream: Option<usize>| {
    let mut own = reason(part, "limit_exhausted", stream);
    own["reason"]["limit"] = json!("retained_data");
    own
  };
  let with = |section: &'static str, status: &str, own: Vec<Value>, omitted: u64| {
    let first = own[..1].to_vec();
    let exhausted = json!([{"limit": "retained_data", "part": own[0]["part"]}]);
    gives_with(
      &whole,
      &[
        ("/external_references", Some(json!([]))),
        (section, Some(json!(status))),
        (REASONS, Some(json!(own))),
        (FIRST, Some(json!(first))),
        ("/completeness/record/exhausted", Some(json!(["retained_data"]))),
        ("/completeness/record/first_stopped", Some(exhausted)),
        ("/completeness/record/omitted_references", Some(json!("1"))),
        ("/completeness/record/omitted_reasons", Some(json!(omitted.to_string()))),
      ],
    )
  };
  let discovery = "/completeness/discovery";
  assert!(with(discovery, "incomplete", vec![refused("discovery", None)], 0));
  for (section, part) in [
    ("/completeness/chapters", "chapters"),
    ("/completeness/attachments", "attachments"),
  ] {
    for omitted in [0, 1, 5] {
      assert!(
        !with(section, "incomplete", vec![refused(part, None)], omitted),
        "{part}"
      );
    }
  }
  // Nor is it one of a stream alone, beside which the one that is missing was omitted.
  assert!(!with(discovery, "incomplete", vec![refused("discovery", Some(0))], 0));
  assert!(with(discovery, "incomplete", vec![refused("discovery", Some(0))], 1));
}

#[test]
fn no_document_lies_past_the_largest_offset() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let report = written(&first.repeat(3));
  let size = |length: u64| json!([{"field": "size", "numerator": length.to_string(), "inputs": [{"name": "length", "value": length.to_string()}]}]);
  let warning = json!({
    "severity": "warning", "code": "value.beyond_exact_range", "message": "beyond", "source_identifier": "0", "offset": 0,
  });
  let with = |places: [u64; 2], length: u64| {
    let mut changed = report.clone();
    changed.as_object_mut().unwrap().remove("size");
    changed["diagnostics"] = json!([warning]);
    changed["format_details"]["exact_values"] = size(length);
    for (index, place) in places.iter().enumerate() {
      let position = &mut changed["format_details"]["further_segments"][index]["position"];
      let position = position.as_object_mut().unwrap();
      position.remove("offset");
      if *place < 1 << 53 {
        position.insert("offset".to_owned(), json!(place));
      } else {
        position.insert("offset_exact".to_owned(), json!(place.to_string()));
      }
    }
    gives(&changed)
  };
  let next = first.len() as u64;
  assert!(with([next, 2 * next], u64::MAX));
  assert!(with([next, u64::MAX - 10], u64::MAX));
  for places in [
    [next, u64::MAX],
    [next, u64::MAX - 9],
    [u64::MAX - 1, u64::MAX],
    [u64::MAX - 12, u64::MAX - 5],
  ] {
    assert!(!with(places, u64::MAX), "{places:?}");
  }
}

/// A second document is met only behind the whole first segment, so nothing cut a section of that one short, whatever
/// ended the walk later (the review of plan revision 360).
#[test]
fn a_segment_that_was_walked_to_its_end_has_no_section_cut_short() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let second = document(vec![information_element(), tracks("A_TEST")]);
  let report = written(&[first, second].concat());
  let further = reason("discovery", "further_segments_not_examined", None);
  assert_eq!(report.pointer(REASONS), Some(&json!([further])));
  let cut = |part: &str| reason(part, "truncated_input", None);
  let behind = json!([further, cut("discovery")]);
  assert!(gives_with(&report, &[(REASONS, Some(behind))]));
  for section in ["tags", "chapters", "attachments"] {
    let status = format!("/completeness/{section}");
    let paths = [
      (status.as_str(), Some(json!("incomplete"))),
      (REASONS, Some(json!([further, cut("discovery"), cut(section)]))),
      (FIRST, Some(json!([further, cut(section)]))),
    ];
    assert!(!gives_with(&report, &paths), "{section}");
  }
}
