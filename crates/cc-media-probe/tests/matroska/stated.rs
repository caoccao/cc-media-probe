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

//! What a report says of its discovery outside the reasons that it gives: another segment, damage that only the index
//! got past, an entry cut short, and a size that the storage refused (JSON guide sections 7.2 and 8; API sections 5.3
//! and 11.4).

use super::boundaries::{everywhere, warns};
use super::cases::{details, document, has, information_element, tracks};
use cc_media_probe::completeness::{Part, ReasonKind};
use cc_media_probe::{Limit, Limits, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const SEGMENT: u32 = 0x1853_8067;
const REPEATED: &str = "matroska.repeated_segment";

/// The second segment is behind the header of the first one, and no memory that the walk read it within hides that.
#[test]
fn a_repeated_segment_is_told_beside_a_warning_without_room() {
  let first = document(vec![information_element(), tracks("A_TEST")]);
  let mut refused = 0;
  for is_known in [true, false] {
    let second = Element::master(SEGMENT, [tracks("A_OPUS")]);
    let second = if is_known { second } else { second.with_unknown_size(1) };
    let bytes = [&first[..], &second.build().unwrap()].concat();
    for whole in everywhere(&bytes) {
      let whole = whole.unwrap();
      assert!(warns(&whole, REPEATED));
      details(&whole);
    }
    let units = probe_bytes(&bytes).unwrap().usage().work_units();
    for memory in (1_000..6_000).step_by(8) {
      let limits = Limits::new().with_working_memory(memory);
      let Ok(report) = Prober::new().with_limits(limits).probe_bytes(&bytes) else {
        continue;
      };
      details(&report);
      // The header of the second segment costs the last unit.
      if report.usage().work_units() < units {
        continue;
      }
      let kind = ReasonKind::FurtherSegmentsNotExamined;
      assert!(has(&report, &Part::Discovery, &kind), "within {memory}");
      refused += u32::from(!warns(&report, REPEATED));
    }
  }
  assert!(refused > 0);
}

/// The working memory refuses the name of a linked segment and then, behind the codec, a number of the first entry. So
/// the walk ends in that entry for the very reason that the reference has, which the retained data then has no room
/// for.
#[test]
fn a_reason_that_two_records_tell_is_omitted_once() {
  let name = [Element::new(0x4282, b"matroska").build().unwrap(), vec![0]].concat();
  let fields = [
    Element::new(0x86, b"A_TEST"),
    Element::new(0x73C5, [1; 8]),
    Element::unsigned(0x83, 2),
    Element::unsigned(0xD7, 1),
  ];
  let link = Element::new(0x003C_83AB, vec![b'a'; 9_000]);
  // Every section but the tags is told ahead, and damage in the header of the document is discovery's first reason.
  let elements = [
    Element::new(0x1043_A770, []),
    Element::new(0x1941_A469, []),
    Element::master(0x1549_A966, [link]),
    Element::master(0x1654_AE6B, [Element::master(0xAE, fields)]),
  ];
  let bytes = [
    Element::new(0x1A45_DFA3, name).build().unwrap(),
    Element::master(SEGMENT, elements).build().unwrap(),
  ];
  let bytes = bytes.concat();
  let within = |memory: u64, retained: u64| {
    let limits = Limits::new().with_working_memory(memory).with_retained_data(retained);
    Prober::new().with_limits(limits).probe_bytes(&bytes).ok()
  };
  // The memory that holds one entry, and little more.
  let has_one = |memory: &u64| within(*memory, u64::MAX).is_some_and(|report| !report.streams().is_empty());
  let least = (2_000..9_000).step_by(4).find(has_one).unwrap();
  let mut both = 0;
  for memory in least - 4..least + 60 {
    for retained in (2_000..7_000).step_by(100) {
      let Some(report) = within(memory, retained) else {
        continue;
      };
      details(&report);
      let record = report.completeness().record();
      let mut reasons = report.completeness().reasons().iter();
      let is_told = reasons.any(|own| own.part() == &Part::Discovery && own.reason().limit().is_some());
      let is_cut = report.streams().first().is_some_and(|stream| {
        let limit = stream.header_status().reason().and_then(|own| own.limit());
        limit == Some(&Limit::WorkingMemory) && stream.codec().codec().is_some()
      });
      let is_alone = !is_told && record.omitted_references() == 1 && record.omitted_reasons() == 4;
      both += u32::from(is_cut && is_alone);
    }
  }
  assert!(both > 0);
}

#[cfg(feature = "serde")]
mod reading {
  use super::super::cases::seek;
  use super::super::explained::{FIRST, REASONS, known, reason, written};
  use super::super::form::{reads, reads_with, remove_track_defaults};
  use super::*;
  use serde_json::{Value, json};

  /// The report with `own` as its reasons and no other, `omitted` more, and discovery complete where none is of it.
  fn with_reasons(report: &Value, own: &[Value], omitted: u64) -> Value {
    let mut changed = report.clone();
    let completeness = &mut changed["completeness"];
    let is_open = own.iter().any(|reason| reason["part"] == "discovery");
    completeness["discovery"] = json!(if is_open { "incomplete" } else { "complete" });
    completeness["reasons"] = json!(own);
    let mut first: Vec<Value> = Vec::new();
    for reason in own {
      if first.iter().all(|known| known["part"] != reason["part"]) {
        first.push(reason.clone());
      }
    }
    completeness["record"]["first_reasons"] = json!(first);
    completeness["record"]["omitted_reasons"] = json!(omitted.to_string());
    if omitted > 0 {
      completeness["record"]["exhausted"] = json!(["retained_data"]);
    }
    changed
  }

  #[test]
  fn a_repeated_segment_needs_its_reason() {
    let first = known(vec![information_element(), tracks("A_TEST")]);
    for second in [
      Element::master(SEGMENT, [tracks("A_OPUS")]),
      Element::master(SEGMENT, []).with_unknown_size(1),
    ] {
      let report = written(&[&first[..], &second.build().unwrap()].concat());
      let further = reason("discovery", "further_segments_not_examined", None);
      assert_eq!(report.pointer(REASONS), Some(&json!([further])));
      assert_eq!(report["format_details"]["further_segments"], json!([]));
      assert!(reads(&with_reasons(&report, &[further], 0)));
      let mut complete = with_reasons(&report, &[], 0);
      assert!(!reads(&complete));
      complete["media_type"] = json!("audio/matroska");
      assert!(!reads(&complete));
      for other in ["unsupported_structure", "truncated_input", "damaged_structure"] {
        let own = [reason("discovery", other, None)];
        assert!(!reads(&with_reasons(&report, &own, 0)), "{other}");
        // What ends the walk is no first reason of a report that met another segment.
        assert_eq!(
          reads(&with_reasons(&report, &own, 1)),
          other != "truncated_input",
          "{other}"
        );
      }
      // The first segment ended ahead of it, so its size and its tags are known.
      for path in ["/bit_rate", "/media_type"] {
        let mut lacking = report.clone();
        lacking.as_object_mut().unwrap().remove(&path[1..]);
        assert_eq!(reads(&lacking), path == "/media_type", "{path}");
      }
      assert!(!reads_with(&report, &[("/media_type", Some(json!("audio/matroska")))]));
    }
  }

  #[test]
  fn an_element_behind_damage_needs_the_reason_of_the_damage() {
    let start = seek(1).build().unwrap().len() as u64 + 1;
    let mut bytes = document(vec![seek(start)]);
    bytes.push(0);
    bytes.extend(tracks("A_TEST").build().unwrap());
    let report = written(&bytes);
    let has_recovered = |entry: &Value| entry["code"] == "matroska.seek_recovery";
    assert!(report["diagnostics"].as_array().unwrap().iter().any(has_recovered));
    let own = report.pointer(REASONS).unwrap().as_array().unwrap().clone();
    assert_eq!(own[0], reason("discovery", "damaged_structure", None));
    let mut other = own.clone();
    other[0] = reason("discovery", "truncated_input", None);
    assert!(reads(&with_reasons(&report, &own, 0)));
    assert!(!reads(&with_reasons(&report, &other, 0)));
    assert!(reads(&with_reasons(&report, &other, 1)));
    // The damage hid what follows it, tags among it.
    let rest: Vec<Value> = own.into_iter().filter(|reason| reason["part"] != "tags").collect();
    let mut tagged = with_reasons(&report, &rest, 0);
    tagged["completeness"]["tags"] = json!("complete");
    assert!(!reads(&tagged));
  }

  #[test]
  fn an_entry_that_was_cut_short_has_its_cause_in_its_header() {
    // The input ends in the name, behind the codec.
    let fields = [
      Element::unsigned(0xD7, 1),
      Element::unsigned(0x73C5, 23),
      Element::unsigned(0x83, 2),
      Element::new(0x86, b"A_TEST"),
      Element::new(0x25_8688, b"Name"),
    ];
    let whole = document(vec![Element::master(0x1654_AE6B, [Element::master(0xAE, fields)])]);
    let report = written(&whole[..whole.len() - 3]);
    let header = &report["streams"][0]["header_status"];
    assert_eq!(header["reason"], json!({"kind": "truncated_input"}));
    let own = report.pointer(REASONS).unwrap().as_array().unwrap().clone();
    let of_the_headers = |reason: &Value| reason["part"] == "headers";
    assert!(own.iter().any(of_the_headers));
    let without: Vec<Value> = own.iter().filter(|reason| !of_the_headers(reason)).cloned().collect();
    let mut identified = with_reasons(&report, &without, 0);
    identified["completeness"]["headers"] = json!("complete");
    identified["streams"][0]["header_status"] = json!({"state": "identified", "identification": "unknown_codec"});
    assert!(!reads(&identified));
    // The limit that cut an entry short ended the walk, so nothing tells that the input has audio alone.
    assert!(!reads_with(&report, &[("/media_type", Some(json!("audio/matroska")))]));
    // A header whose cause is another one is none of that entry either.
    let mut damaged = with_reasons(&report, &own, 0);
    let other = json!({"kind": "damaged_structure"});
    damaged["streams"][0]["header_status"] = json!({"state": "malformed", "reason": other});
    for list in [REASONS, FIRST] {
      let list = damaged.pointer_mut(list).unwrap().as_array_mut().unwrap();
      list
        .iter_mut()
        .filter(|reason| of_the_headers(reason))
        .for_each(|reason| reason["reason"] = other.clone());
    }
    assert!(!reads(&damaged));
    // Without the reasons of the entry, an open protection is that of a structure which this version does not read.
    let open: Vec<Value> = without
      .iter()
      .filter(|reason| reason.get("stream").is_none())
      .cloned()
      .collect();
    let mut unread = identified.clone();
    // With a final header the entry was read whole, so its omitted flags have their defaults.
    let complete = written(&whole);
    unread["format_details"]["tracks"][0] = complete["format_details"]["tracks"][0].clone();
    unread["format_details"]["tracks"][0]
      .as_object_mut()
      .unwrap()
      .remove("codec_name");
    unread["streams"][0]["disposition"] = complete["streams"][0]["disposition"].clone();
    for (kind, is_one) in [
      ("unsupported_structure", true),
      ("damaged_structure", false),
      ("further_kind", true),
    ] {
      let mut all = open.clone();
      all.push(reason("discovery", kind, Some(0)));
      let mut changed = with_reasons(&unread, &all, 0);
      changed["completeness"]["headers"] = json!("complete");
      assert_eq!(reads(&changed), is_one, "{kind}");
    }
    unread = with_reasons(&unread, &open, 1);
    assert!(reads(&unread));
    // An identity that the entry lacks as well is missing for another reason.
    unread["streams"][0]
      .as_object_mut()
      .unwrap()
      .remove("native_identifier");
    let track = unread["format_details"]["tracks"][0].as_object_mut().unwrap();
    track.remove("track_number");
    assert!(!reads(&unread));
    assert!(reads(&with_reasons(&unread, &open, 2)));
  }

  /// The storage refuses a codec and the walk goes on, or it ends the walk there, of which the whole of discovery
  /// tells.
  #[test]
  fn a_protection_that_a_limit_of_the_storage_left_open_tells_of_the_end() {
    let entry = |number| {
      let fields = [
        Element::unsigned(0xD7, number),
        Element::unsigned(0x73C5, number),
        Element::unsigned(0x83, 2),
        Element::new(0x86, vec![b'A'; 9_000]),
      ];
      Element::master(0xAE, fields)
    };
    let bytes = document(vec![Element::master(0x1654_AE6B, [entry(1), entry(2)])]);
    let limits = Limits::new().with_retained_data(9_000);
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
    details(&report);
    let report = serde_json::to_value(&report).unwrap();
    assert_eq!(report["completeness"]["record"]["omitted_reasons"], json!("0"));
    let own = report.pointer(REASONS).unwrap().as_array().unwrap().clone();
    let open = json!({
      "declarations": [], "fully_examined": false, "has_sample_descriptions": false, "sample_descriptions": [],
    });
    for stream in [0, 1] {
      let mut left = report.clone();
      left["streams"][stream]["protection"] = open.clone();
      assert!(!reads(&left), "{stream}");
      // An encoding that was not read leaves it open too, whatever ended the header.
      let mut all = own.clone();
      all.push(reason("discovery", "unsupported_structure", Some(stream)));
      left["completeness"]["reasons"] = json!(all);
      assert!(reads(&left), "{stream}");
      // The walk ended in the last entry alone, ahead of any tags and of what else the input can hold.
      remove_track_defaults(&mut left, stream);
      left.as_object_mut().unwrap().remove("media_type");
      let mut all = own.clone();
      let whole = json!({"kind": "limit_exhausted", "limit": "retained_data"});
      all.extend(["discovery", "tags"].map(|part| json!({"part": part, "reason": whole})));
      left["completeness"]["reasons"] = json!(all);
      left["completeness"]["tags"] = json!("incomplete");
      let first = left["completeness"]["record"]["first_reasons"].as_array_mut().unwrap();
      first.push(all.last().unwrap().clone());
      assert_eq!(reads(&left), stream == 1, "{stream}");
    }
  }

  /// A size beyond the exact range stands nowhere only where a limit of the storage refused it, which has its pair.
  #[test]
  fn a_size_without_a_place_needs_a_limit_that_stopped_a_part() {
    let report = written(&known(vec![information_element(), tracks("A_TEST")]));
    let own = [reason("discovery", "unsupported_structure", None)];
    let mut lacking = with_reasons(&report, &own, 1);
    lacking.as_object_mut().unwrap().remove("size");
    lacking["diagnostics"] = json!([{
      "severity": "warning",
      "code": "value.beyond_exact_range",
      "message": "a value exceeds the exact range of the normalized field",
      "source_identifier": "0",
      "offset": 0,
    }]);
    lacking.as_object_mut().unwrap().remove("media_type");
    assert!(!reads(&lacking));
    for (limit, is_enough) in [("retained_data", true), ("work_units", false)] {
      let record = &mut lacking["completeness"]["record"];
      record["exhausted"] = json!(["retained_data"]);
      if !is_enough {
        record["exhausted"] = json!(["retained_data", limit]);
      }
      record["first_stopped"] = json!([{"limit": limit, "part": "discovery"}]);
      assert_eq!(reads(&lacking), is_enough, "{limit}");
    }
    lacking["completeness"]["record"]["omitted_reasons"] = json!("2");
    assert!(!reads(&lacking));
  }
}
