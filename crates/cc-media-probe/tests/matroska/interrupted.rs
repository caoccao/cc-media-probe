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

//! What a report says of a `TrackEntry` that the walk did not read whole (API section 11.4; `consistency-check.md` section 6):
//! its damage beside what ended the walk later, and a protection that nothing settled.

use super::boundaries::everywhere;
use super::cases::{details, document, information_element};
use cc_media_probe::completeness::{HeaderState, Part, ReasonKind};
use cc_media_probe::{Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const TRACKS: u32 = 0x1654_AE6B;

fn fields(codec: &[u8]) -> Vec<Element> {
  vec![
    Element::unsigned(0xD7, 1),
    Element::unsigned(0x73C5, 23),
    Element::unsigned(0x83, 2),
    Element::new(0x86, codec),
  ]
}

fn built(elements: &[Element]) -> Vec<u8> {
  elements.iter().flat_map(|element| element.build().unwrap()).collect()
}

/// The reasons of discovery and of the headers, each with its stream.
fn reasons(report: &MediaReport, part: &Part) -> Vec<(ReasonKind, Option<usize>)> {
  let reasons = report.completeness().reasons().iter();
  let own = reasons.filter(|reason| reason.part() == part);
  own
    .map(|reason| (reason.reason().kind().clone(), reason.stream()))
    .collect()
}

/// The first bytes of `Tracks` with a checksum whose entry has damage behind its fields, and a long rest behind that.
fn damaged() -> (Vec<u8>, usize) {
  let entry = [built(&fields(b"A_TEST")), vec![0], vec![7; 3_000]].concat();
  let copy = Element::master(TRACKS, [Element::new(0xAE, entry)]).with_checksum();
  let bytes = document(vec![information_element(), copy]);
  let damage = bytes.len().saturating_sub(3_001);
  (bytes, damage)
}

#[test]
fn what_ends_the_walk_behind_the_damage_of_a_track_leaves_its_reason() {
  let (bytes, damage) = damaged();
  let limited = |bound: usize| Prober::new().with_limits(Limits::new().with_bytes_read(bound as u64));
  let open = |kind| (ReasonKind::clone(&kind), None);
  let of_the_stream = (ReasonKind::DamagedStructure, Some(0));
  let mut told = 0;
  for cut in [damage + 1, damage + 2, damage + 300, bytes.len() - 1] {
    let cuts = everywhere(&bytes[..cut]).map(|report| (report.unwrap(), ReasonKind::TruncatedInput));
    let used = probe_bytes(&bytes).unwrap().usage().bytes_read();
    let bound = usize::try_from(used).unwrap() - (bytes.len() - cut);
    let limits = [
      (limited(bound).probe_bytes(&bytes).unwrap(), ReasonKind::LimitExhausted),
      (
        limited(cut).probe_stream(bytes.as_slice()).unwrap(),
        ReasonKind::LimitExhausted,
      ),
    ];
    for (report, cause) in cuts.into_iter().chain(limits) {
      let of_discovery = reasons(&report, &Part::Discovery);
      assert!(of_discovery.contains(&open(cause)), "{of_discovery:?}");
      let own: Vec<_> = of_discovery.iter().filter(|(_, stream)| stream.is_some()).collect();
      assert_eq!(own, [&of_the_stream], "at {cut}");
      let stream = report.stream(0).unwrap();
      assert_eq!(stream.header_status().state(), &HeaderState::Malformed);
      assert!(!stream.protection().unwrap().is_fully_examined());
      details(&report);
      told += 1;
    }
  }
  assert_eq!(told, 24);
}

#[cfg(feature = "serde")]
mod reading {
  use super::super::cases::{header, tracks};
  use super::super::form::{gives, gives_with};
  use super::*;
  use serde_json::{Value, json};

  const PROTECTION: &str = "/streams/0/protection";

  fn written(bytes: &[u8]) -> Value {
    serde_json::to_value(probe_bytes(bytes).unwrap()).unwrap()
  }

  /// Whether a probe still gives `report` without a protection, and with one that was examined in full.
  fn can_be_settled(report: &Value) -> bool {
    assert!(gives(report));
    let settled = json!({
      "declarations": [{"scope": "packets", "scheme": {"namespace": "matroska_content_encryption_algorithm", "value": "5"}}],
      "fully_examined": true, "has_sample_descriptions": false, "sample_descriptions": [], "configuration_clear": true,
    });
    let without = gives_with(report, &[(PROTECTION, None)]);
    let with = gives_with(report, &[(PROTECTION, Some(settled))]);
    assert!(!with || without);
    without
  }

  #[test]
  fn an_entry_cut_short_has_a_protection_that_nothing_settled() {
    let whole = document(vec![information_element(), tracks("A_TEST")]);
    let entry = whole.len() - tracks("A_TEST").build().unwrap().len() + 7;
    // In every field of the entry, the codec's among them, and in front of the first one.
    for cut in entry..whole.len() {
      let report = written(&whole[..cut]);
      assert!(!can_be_settled(&report), "at {cut}");
      // Nor is it once the reasons were omitted, since the header says so.
      let mut omitted = report.clone();
      let completeness = &mut omitted["completeness"];
      let count = completeness["reasons"].as_array().unwrap().len();
      completeness["reasons"] = json!([]);
      completeness["record"]["omitted_reasons"] = json!(count.to_string());
      completeness["record"]["exhausted"] = json!(["retained_data"]);
      assert!(!can_be_settled(&omitted), "at {cut}");
    }
  }

  #[test]
  fn a_limit_and_damage_settle_no_protection() {
    let (bytes, damage) = damaged();
    assert!(!can_be_settled(&written(&bytes)));
    assert!(!can_be_settled(&written(&bytes[..damage + 9])));
    // Damage ahead of the codec, which a whole entry can lack too: the warning of a missing element says which.
    for place in 0..4 {
      let own = fields(b"A_TEST");
      let entry = [built(&own[..place]), vec![0], built(&own[place..])].concat();
      let tracks = Element::master(TRACKS, [Element::new(0xAE, entry)]);
      assert!(
        !can_be_settled(&written(&document(vec![information_element(), tracks]))),
        "{place}"
      );
    }
    let whole = document(vec![information_element(), tracks("A_TEST")]);
    for units in 1..probe_bytes(&whole).unwrap().usage().work_units() {
      let limits = Limits::new().with_work_units(units);
      let Ok(report) = Prober::new().with_limits(limits).probe_bytes(&whole) else {
        continue;
      };
      if report.streams().is_empty() {
        continue;
      }
      let is_whole = report.stream(0).unwrap().protection().is_none();
      assert_eq!(
        can_be_settled(&serde_json::to_value(&report).unwrap()),
        is_whole,
        "{units}"
      );
    }
  }

  #[test]
  fn a_whole_entry_has_none() {
    let own = fields(b"A_TEST");
    let without = |left: usize| [&own[..left], &own[left + 1..]].concat();
    for entry in (0..4).map(without).chain([own.clone()]) {
      let tracks = Element::master(TRACKS, [Element::master(0xAE, entry)]);
      let report = written(&document(vec![information_element(), tracks]));
      assert_eq!(report.pointer(PROTECTION), None);
      assert!(gives(&report));
    }
  }

  /// An open protection has a cause that names its stream, which this version always finds in the entry.
  #[test]
  fn an_open_protection_has_a_reason_of_its_stream() {
    let report = written(&document(vec![information_element(), tracks("A_TEST")]));
    let open = json!({
      "declarations": [], "fully_examined": false, "has_sample_descriptions": false, "sample_descriptions": [],
    });
    assert!(!gives_with(&report, &[(PROTECTION, Some(open.clone()))]));
    // Encodings, which this version does not read, leave it open.
    let mut entry = fields(b"A_TEST");
    entry.push(Element::master(0x6D80, []));
    let encoded = Element::master(TRACKS, [Element::master(0xAE, entry)]);
    let report = written(&document(vec![information_element(), encoded]));
    assert_eq!(report.pointer(PROTECTION), Some(&open));
    let own = &report["completeness"]["reasons"][0];
    assert_eq!(own["stream"], json!(0));
    let mut other = own.clone();
    other.as_object_mut().unwrap().remove("stream");
    let lists = |own: &Value, omitted: &str| {
      let mut changed = report.clone();
      let completeness = &mut changed["completeness"];
      completeness["reasons"] = json!([own]);
      completeness["record"]["first_reasons"] = json!([own]);
      completeness["record"]["omitted_reasons"] = json!(omitted);
      completeness["record"]["exhausted"] = json!(["retained_data"]);
      gives(&changed)
    };
    assert!(lists(own, "0"));
    assert!(!lists(&other, "0"));
    assert!(lists(&other, "1"));
  }

  /// A whole entry without its codec has the header's cause in discovery as well.
  #[test]
  fn a_header_without_a_codec_has_its_cause_in_discovery() {
    let tracks = Element::master(TRACKS, [Element::master(0xAE, fields(b"")[..3].to_vec())]);
    let report = written(&document(vec![information_element(), tracks]));
    let own = |part: &str| json!({"part": part, "reason": {"kind": "damaged_structure"}, "stream": 0});
    let reasons = "/completeness/reasons";
    let first = "/completeness/record/first_reasons";
    assert_eq!(
      report.pointer(reasons),
      Some(&json!([own("discovery"), own("headers")]))
    );
    for other in ["truncated_input", "unsupported_structure", "range_unavailable"] {
      let mut discovery = own("discovery");
      discovery["reason"]["kind"] = json!(other);
      let changed = json!([discovery, own("headers")]);
      let lists = [(reasons, Some(changed.clone())), (first, Some(changed))];
      assert!(!gives_with(&report, &lists), "{other}");
    }
  }

  /// What a header says of its entry is of discovery too, which names the stream and, where the walk ended, that.
  #[test]
  fn a_cut_header_has_its_reasons_of_discovery() {
    let whole = [
      header("matroska"),
      Element::master(0x1853_8067, vec![information_element(), tracks("A_TEST")])
        .build()
        .unwrap(),
    ]
    .concat();
    let report = written(&whole[..whole.len() - 1]);
    let own = report.pointer("/completeness/reasons").unwrap().as_array().unwrap();
    for (place, reason) in own
      .iter()
      .enumerate()
      .filter(|(_, reason)| reason["part"] == json!("discovery"))
    {
      let mut left = own.clone();
      left.remove(place);
      let first: Vec<Value> = ["discovery", "headers", "tags", "chapters", "attachments"]
        .iter()
        .filter_map(|part| left.iter().find(|reason| reason["part"] == json!(part)).cloned())
        .collect();
      let lists = [
        ("/completeness/reasons", Some(json!(left))),
        ("/completeness/record/first_reasons", Some(json!(first))),
      ];
      assert!(!gives_with(&report, &lists), "{reason}");
    }
  }
}
