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

//! The bytes of the elements that a report or an error tells of: ahead of the place where the probe stopped, between a
//! warning and what follows it, and in the segment (`consistency-check.md` section 6; the review of plan
//! revision 319).

#![cfg(feature = "serde")]

use super::bounds::{failed, is_record, warning};
use super::cases::{information_element, tracks};
use super::explained::{FIRST, REASONS, known, reason, written};
use super::form::{gives, gives_with};
use super::given::is_read;
use super::raw::{information_with, track_with};
use super::sources::Unmeasured;
use super::warnings::{DIAGNOSTICS, Fact, header_length, omitting, with};
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::{Limits, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

const FIRST_OBSERVED: &str = "/record/first_reasons";
const RATE: &str = "/bit_rate";

pub(super) fn second() -> Element {
  Element::new(0x4489, 1000.0_f64.to_be_bytes())
}

pub(super) fn padding(bytes: usize) -> Element {
  Element::new(0xEC, vec![0; bytes])
}

/// `record` with what `path` names replaced, or removed.
pub(super) fn changed(record: &Value, member: &str, value: Option<Value>) -> Value {
  let mut record = record.clone();
  let members = record.as_object_mut().unwrap();
  match value {
    Some(value) => members.insert(member.to_owned(), value),
    None => members.remove(member),
  };
  record
}

/// A segment of so many bytes over a second has that bit rate.
pub(super) fn rate(bytes: usize) -> (&'static str, Option<Value>) {
  let bits = bytes.checked_mul(8).unwrap();
  (RATE, Some(json!({"numerator": bits, "denominator": 1})))
}

/// The files hold nothing but what the details tell, so each stop between two elements is the least that they allow.
#[test]
fn an_error_stopped_behind_everything_that_it_observed() {
  let fields = vec![
    second(),
    Element::new(0x7BA9, b"a title"),
    Element::new(0x73A4, [1; 16]),
  ];
  let bytes = known(vec![information_with(fields)]);
  let mut held = 0;
  for units in 0..14 {
    let record = failed(&bytes, Limits::new().with_work_units(units));
    let Some(details) = record.pointer("/observations/format_details") else {
      continue;
    };
    assert!(is_record(&record), "{units}");
    let stop = record["offset"].as_u64().unwrap();
    if details.get("muxing_application").is_none() {
      continue;
    }
    for offset in 0..stop {
      assert!(
        !is_record(&changed(&record, "offset", Some(json!(offset)))),
        "{units} {offset}"
      );
    }
    held += 1;
  }
  assert!(held > 4);
}

/// The warning of a value that was kept can find no working memory, which stops the probe at the start of its element.
#[test]
fn the_working_memory_stops_a_probe_at_the_last_element_that_it_observed() {
  let bytes = known(vec![information_with(vec![Element::new(0x7BA9, [0xFF; 40])])]);
  let mut held = 0;
  for memory in 0..5_000 {
    let record = failed(&bytes, Limits::new().with_working_memory(memory));
    assert!(is_record(&record), "{memory} {record}");
    let title = record.pointer("/observations/format_details/undecoded_title");
    let stop = record["offset"].as_u64();
    if title.is_none() || record["reason"]["limit"] != "working_memory" {
      continue;
    }
    assert_eq!(stop.unwrap() + 43, bytes.len() as u64);
    // Everything ahead of that element was read.
    assert!(!is_record(&changed(&record, "offset", Some(json!(stop.unwrap() - 1)))));
    // No other limit ends a walk so.
    for limit in ["retained_data", "work_units"] {
      let own = json!({"kind": "limit_exhausted", "limit": limit});
      let mut other = changed(&record, "reason", Some(own));
      other["record"]["exhausted"].as_array_mut().unwrap().push(json!(limit));
      let stops = other["record"]["first_stopped"].as_array_mut().unwrap();
      stops.push(json!({"limit": limit, "part": "discovery"}));
      let end = json!(bytes.len());
      assert!(is_record(&changed(&other, "offset", Some(end))), "{limit}");
      assert!(!is_record(&other), "{limit}");
    }
    held += 1;
  }
  assert!(held > 0);
}

/// A probe of these formats names the place where it stopped, with what it had by then.
#[test]
fn an_error_of_a_walk_names_its_place() {
  let record = failed(&known(vec![information_element()]), Limits::new());
  assert!(is_record(&record));
  let bare = changed(&record, "observations", None);
  for own in [&record, &bare] {
    assert!(!is_read::<ErrorRecord>(&changed(own, "offset", None)));
  }
  assert!(!is_read::<ErrorRecord>(&bare));
  // Another format has neither so far.
  let other = changed(&changed(&bare, "offset", None), "format", Some(json!("ogg")));
  assert!(is_record(&other));
}

#[test]
fn a_source_failed_behind_what_its_error_holds() {
  let inventory = known(vec![information_element(), tracks("A_TEST")]);
  let bytes = known(vec![information_element()]);
  for (bytes, has_a_report) in [(&bytes, false), (&inventory, true)] {
    let error = Prober::new()
      .probe_source(Unmeasured { bytes, fail: true })
      .unwrap_err();
    assert_eq!(error.partial_report().is_some(), has_a_report);
    let record = serde_json::to_value(error.to_record()).unwrap();
    assert!(is_record(&record));
    let stop = record["offset"].as_u64().unwrap();
    assert_eq!(stop, bytes.len() as u64);
    assert!(!is_read::<ErrorRecord>(&changed(&record, "offset", None)));
    for offset in [0, 29, stop - 1] {
      assert!(!is_record(&changed(&record, "offset", Some(json!(offset)))), "{offset}");
    }
    assert!(is_record(&changed(&record, "offset", Some(json!(stop + 1)))));
  }
}

/// Each warning stands so far ahead of the end that its element fits, whose bytes the details tell.
#[test]
fn a_warning_has_the_bytes_of_its_element_behind_it() {
  let scale = Element::new(0x002A_D7B1, [0, 0]);
  let entry = |fields: &[(u32, &[u8])]| {
    let fields = fields.iter().map(|(identifier, data)| Element::new(*identifier, *data));
    Element::master(0x1654_AE6B, [Element::master(0xAE, fields.collect::<Vec<_>>())])
  };
  let sound = || tracks("A_TEST");
  for (code, information, tracks, least) in [
    ("text.not_decoded", vec![Element::new(0x7BA9, [0xFF])], sound(), 4),
    (
      "text.not_decoded",
      vec![Element::new(0x3C_83AB, [0xFF; 130])],
      sound(),
      135,
    ),
    (
      "matroska.invalid_value",
      vec![Element::new(0x73A4, [0; 16])],
      sound(),
      19,
    ),
    (
      "matroska.invalid_value",
      vec![Element::new(0x73A4, [1; 16]), Element::new(0x3C_B923, [0; 16])],
      sound(),
      20,
    ),
    ("matroska.invalid_value", vec![scale], sound(), 5),
    ("matroska.invalid_value", vec![Element::new(0x4489, [0; 4])], sound(), 7),
    ("matroska.invalid_value", vec![Element::new(0x4489, [])], sound(), 3),
    (
      "matroska.invalid_value",
      vec![Element::new(0x4489, [0xFF; 8])],
      sound(),
      11,
    ),
    ("matroska.invalid_value", vec![], track_with(0xD7, &[0]), 2),
    ("matroska.invalid_value", vec![], track_with(0x73C5, &[0]), 3),
    ("matroska.invalid_value", vec![], track_with(0x86, b"A_\xFFX"), 6),
    (
      "matroska.missing_element",
      vec![],
      entry(&[(0xD7, &[1]), (0x83, &[2]), (0x73C5, &[1])]),
      12,
    ),
    (
      "matroska.missing_element",
      vec![],
      entry(&[(0xD7, &[1]), (0x83, &[2]), (0x86, b"A_TEST")]),
      16,
    ),
  ] {
    let bytes = known(vec![information_with(information), tracks, padding(200)]);
    let report = written(&bytes);
    let own = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
    assert!(own.len() == 1 && own[0]["code"] == code, "{own:?}");
    let given = |offset: usize| gives_with(&report, &[("/diagnostics/0/offset", Some(json!(offset)))]);
    let latest = bytes.len() - least;
    assert!(given(latest) && given(latest - 1), "{own:?}");
    for offset in latest + 1..bytes.len() + 2 {
      assert!(!given(offset), "{own:?} {offset}");
    }
  }
}

/// A version that was not kept for its length has nine bytes behind its ID and its size.
#[test]
fn a_version_without_a_number_ends_ahead_of_the_segment() {
  let bytes = with(&[Fact::LongVersion, Fact::Time]);
  let report = written(&bytes);
  let start = header_length(&bytes) + 5;
  let all = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
  let index = all
    .iter()
    .position(|own| own["code"] == "matroska.invalid_value")
    .unwrap();
  let path = format!("/diagnostics/{index}/offset");
  let given = |offset: usize| gives_with(&report, &[(&path, Some(json!(offset)))]);
  assert_eq!((5..start).filter(|offset| given(*offset)).max(), Some(start - 17));
}

/// Data that start no document end no segment of unknown size, so the field ahead of the segment states its size.
#[test]
fn trailing_data_end_no_segment_of_unknown_size() {
  let elements = |more: usize| vec![information_with(vec![second()]), tracks("A_TEST"), padding(more)];
  let least = known(elements(0)).len() - 26 - 5;
  let whole = [&known(elements(126 - least))[..], &[0]].concat();
  let report = written(&whole);
  let start = whole.len() - 1 - 126;
  let with = |bytes: usize, start: usize, trails: bool| {
    let end = start + bytes;
    let own = if trails {
      vec![warning("matroska.trailing_data", end as u64)]
    } else {
      Vec::new()
    };
    let size = end + usize::from(trails);
    gives_with(
      &report,
      &[
        (DIAGNOSTICS, Some(json!(own))),
        ("/size", Some(json!(size))),
        rate(bytes),
      ],
    )
  };
  // The least headers of a document of this type have 21 bytes, with a size of one octet.
  assert!(start >= 21);
  assert!(with(126, 21, true) && !with(126, 20, true));
  assert!(with(127, 22, true) && !with(127, 21, true));
  // The end of the input ends one.
  assert!(with(127, 21, false));
}

/// A segment behind the header of another one has a header of five bytes, whether or not its warning was kept.
#[test]
fn an_omitted_segment_has_room_behind_the_first_one() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let bytes = [&first[..], &first[header_length(&first)..]].concat();
  let report = written(&bytes);
  assert_eq!(report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap().len(), 1);
  let with = |size: usize, omitted: u64, trailing: bool| {
    let trailing = trailing.then(|| warning("matroska.trailing_data", size as u64 - 1));
    let own: Vec<Value> = trailing.into_iter().collect();
    gives_with(
      &omitting(&report, omitted, 0),
      &[(DIAGNOSTICS, Some(json!(own))), ("/size", Some(json!(size)))],
    )
  };
  for trailing in [false, true] {
    let more = 5 + usize::from(trailing);
    for size in first.len()..first.len() + 9 {
      assert_eq!(with(size, 1, trailing), size >= first.len() + more, "{size} {trailing}");
      // Nothing else tells of it.
      assert!(!with(size, 0, trailing));
    }
  }
}

/// The reason of another segment is recorded as the walk meets it, ahead of whatever ends the walk behind it.
#[test]
fn what_ended_a_walk_came_behind_another_segment() {
  let first = known(vec![information_element()]);
  let repeated = first[header_length(&first)..].to_vec();
  for more in [&first, &repeated] {
    let mut bytes = [&first[..], more].concat();
    bytes.extend([0x1A, 0x45, 0xDF]);
    let record = failed(&bytes, Limits::new());
    let own = &record.pointer(FIRST_OBSERVED).unwrap()[0];
    assert_eq!(own, &reason("discovery", "further_segments_not_examined", None));
    assert!(is_record(&record));
    for (kind, is_first) in [
      ("truncated_input", false),
      ("range_unavailable", false),
      ("end_of_input_not_observed", false),
      ("damaged_structure", true),
      ("unsupported_structure", true),
    ] {
      let mut other = record.clone();
      other.pointer_mut(FIRST_OBSERVED).unwrap()[0] = reason("discovery", kind, None);
      assert_eq!(is_record(&other), is_first, "{kind}");
    }
    let mut none = record.clone();
    let list = none.pointer_mut(FIRST_OBSERVED).unwrap().as_array_mut().unwrap();
    list.retain(|own| own["part"] != "discovery");
    assert!(!is_record(&none));
  }
}

/// An identity that is missing for its length alone has its bytes in the segment, and a warning of its own.
#[test]
fn an_identity_without_a_number_has_its_bytes_in_the_segment() {
  for (identifiers, least) in [
    (&[0xD7_u32][..], 11),
    (&[0x73C5], 12),
    (&[0x83], 11),
    (&[0x73C5, 0x83], 23),
  ] {
    let fields = [(0xD7, &[1][..]), (0x73C5, &[1]), (0x83, &[2]), (0x86, b"A_OPUS")];
    let fields = fields.map(|(identifier, data)| {
      let is_lost = identifiers.contains(&identifier);
      Element::new(identifier, if is_lost { vec![1; 9] } else { data.to_vec() })
    });
    let entries = Element::master(0x1654_AE6B, [Element::master(0xAE, fields)]);
    let bytes = known(vec![information_with(vec![second()]), entries]);
    let report = written(&bytes);
    let own = report["bit_rate"]["numerator"].as_u64().unwrap() / 8;
    let own = usize::try_from(own).unwrap();
    let with = |fewer: usize| {
      let size = ("/size", Some(json!(bytes.len() - fewer)));
      [gives_with(&report, &[rate(own - fewer)]), gives_with(&report, &[size])]
    };
    assert_eq!(with(0), [true; 2]);
    for fewer in 1..=least {
      assert_eq!(with(fewer), [false; 2], "{identifiers:x?} {fewer}");
    }
    let warnings = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
    assert_eq!(warnings.len(), identifiers.len());
    let mut less = report.clone();
    less.pointer_mut(DIAGNOSTICS).unwrap().as_array_mut().unwrap().pop();
    assert!(!gives(&less));
    assert!(gives(&omitting(&less, 1, 0)));
  }
}

/// A warning of a value that the details do not have is of an element beside theirs.
#[test]
fn a_warning_of_nothing_in_the_details_takes_bytes_of_its_own() {
  let bytes = known(vec![information_with(vec![second()]), tracks("A_TEST"), padding(9)]);
  let report = written(&bytes);
  let end = bytes.len();
  for (code, each) in [
    ("matroska.invalid_value", 2),
    ("matroska.missing_element", 2),
    ("text.not_decoded", 4),
  ] {
    let with = |count: usize, masters: &[usize]| {
      let extra = (1..=count).map(|place| end - place * each);
      let own = masters
        .iter()
        .copied()
        .chain(extra)
        .map(|place| warning(code, place as u64));
      gives_with(&report, &[(DIAGNOSTICS, Some(json!(own.collect::<Vec<_>>())))])
    };
    // The padding has 11 bytes. A warning attributed to an existing
    // master must leave its fields intact, even when it is unassigned.
    let most = 11 / each;
    let mut masters = Vec::new();
    if code == "matroska.missing_element" {
      let information = header_length(&bytes) + 5;
      let inventory = information + information_with(vec![second()]).build().unwrap().len();
      masters.extend([information, inventory, inventory + 5]);
      assert!(!with(most + masters.len(), &[]));
    }
    assert!(with(most, &masters), "{code}");
    assert!(!with(most + 1, &masters), "{code}");
  }
}

/// An element without data is a 0 of double precision (RFC 8794 section 7.3 gives no other length its width).
#[test]
fn a_zero_of_single_precision_has_its_bytes() {
  for (data, width, least) in [
    (vec![0; 4], "single", 0),
    (vec![0; 8], "double", 8),
    (vec![], "double", 0),
  ] {
    let bytes = known(vec![
      information_with(vec![Element::new(0x4489, data)]),
      tracks("A_TEST"),
    ]);
    let report = written(&bytes);
    assert_eq!(report["format_details"]["stored_duration"]["width"], width);
    let size = |fewer: usize| gives_with(&report, &[("/size", Some(json!(bytes.len() - fewer)))]);
    assert!(size(0) && size(least), "{width}");
    assert!(!size(least + 1), "{width}");
  }
}

/// A first reason that would have ended the walk stands beside no other segment in a report either.
#[test]
fn a_report_met_another_segment_ahead_of_what_ended_its_walk() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let mut bytes = first.repeat(2);
  bytes.extend([0x1A, 0x45, 0xDF]);
  let report = written(&bytes);
  let reasons = report.pointer(REASONS).unwrap().as_array().unwrap().clone();
  assert_eq!(reasons.len(), 2);
  assert!(gives(&report));
  let swapped = json!([reasons[1], reasons[0]]);
  let first = json!([reasons[1]]);
  assert!(!gives_with(&report, &[(REASONS, Some(swapped)), (FIRST, Some(first))]));
}
