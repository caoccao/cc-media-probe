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

//! What the warnings of a report say of what its details hold and lack: each thing that a probe warns of has a warning
//! at the place of its own element, or an omitted one that stands for nothing else (JSON guide section 8; the review of
//! plan revision 314).

#![cfg(feature = "serde")]

use super::cases::{document, information_element, tracks};
use super::explained::{FIRST, REASONS, reason, written};
use super::form::{reads, reads_with};
use super::raw::{information_with, padded};
use cc_media_probe::error::ErrorRecord;
use cc_media_probe::{Limits, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

pub(super) const DIAGNOSTICS: &str = "/diagnostics";
const RECORD: &str = "/completeness/record";

/// What a document has that a probe warns of, each once but for the time, whose duration and bit rate it warns of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fact {
  /// A version of the document type of 0.
  Version,
  /// The other version, of a length that no number has, so that the details lack it.
  LongVersion,
  /// A `Title` that is no UTF-8.
  Title,
  /// A `Duration` that gives a time beyond the exact range.
  Time,
  /// A `TrackNumber` of 0.
  Number,
  /// An entry without a `CodecID`.
  Codec,
  /// An entry without a `TrackUID`.
  Unique,
  /// Data behind the segment, which hide the length of a stream.
  Trailing,
  /// A `Duration` of a second, of which nothing warns.
  Duration,
}

const FACTS: [Fact; 8] = [
  Fact::Version,
  Fact::LongVersion,
  Fact::Title,
  Fact::Time,
  Fact::Number,
  Fact::Codec,
  Fact::Unique,
  Fact::Trailing,
];

/// The entry of the track of `number`, without the element `left_out`.
fn entry(number: u8, stored: &[u8], left_out: u32) -> Element {
  let fields = [(0xD7, stored), (0x73C5, &[number][..]), (0x83, &[2]), (0x86, b"A_TEST")];
  let fields = fields.into_iter().filter(|(identifier, _)| *identifier != left_out);
  let fields = fields.map(|(identifier, data)| Element::new(identifier, data));
  Element::master(0xAE, fields.collect::<Vec<_>>())
}

/// A document of known sizes with each of `facts`.
pub(super) fn with(facts: &[Fact]) -> Vec<u8> {
  let has = |fact| facts.contains(&fact);
  let given = |fact, element: Element| has(fact).then_some(element);
  let versions = [
    given(Fact::Version, Element::new(0x4287, [0])),
    given(Fact::LongVersion, Element::new(0x4285, [0; 9])),
  ];
  let head = [Element::new(0x4282, b"matroska")]
    .into_iter()
    .chain(versions.into_iter().flatten());
  let information = [
    given(Fact::Title, Element::new(0x7BA9, [0xFF])),
    given(Fact::Time, Element::new(0x4489, 1e300_f64.to_be_bytes())),
    given(Fact::Duration, Element::new(0x4489, 1000.0_f64.to_be_bytes())),
  ];
  let left_out = |fact, identifier| if has(fact) { identifier } else { 0 };
  let entries = [
    entry(1, if has(Fact::Number) { &[0] } else { &[1] }, 0),
    entry(2, &[2], left_out(Fact::Codec, 0x86)),
    entry(3, &[3], left_out(Fact::Unique, 0x73C5)),
  ];
  let elements = [
    information_with(information.into_iter().flatten().collect()),
    Element::master(0x1654_AE6B, entries),
  ];
  let mut bytes = Element::master(0x1A45_DFA3, head.collect::<Vec<_>>()).build().unwrap();
  bytes.extend(Element::master(0x1853_8067, elements).build().unwrap());
  if has(Fact::Trailing) {
    bytes.push(0);
  }
  bytes
}

/// The report of a stream of `bytes`, which tells no length, under a limit of `kept` diagnostics.
fn streamed(bytes: &[u8], kept: u64) -> Value {
  let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
  serde_json::to_value(prober.probe_stream(bytes).unwrap()).unwrap()
}

/// `report` with so many `diagnostics` and `reasons` that a limit left out.
pub(super) fn omitting(report: &Value, diagnostics: u64, reasons: u64) -> Value {
  let mut report = report.clone();
  let record = report.pointer_mut(RECORD).unwrap();
  let limits = [(reasons, "retained_data"), (diagnostics, "diagnostics")];
  let exhausted: Vec<&str> = limits
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(_, name)| name)
    .collect();
  record["omitted_diagnostics"] = json!(diagnostics.to_string());
  record["omitted_reasons"] = json!(reasons.to_string());
  record["exhausted"] = json!(exhausted);
  report
}

#[test]
fn each_thing_that_a_probe_warns_of_has_a_diagnostic_of_its_own() {
  for bits in (0..1_usize << FACTS.len()).step_by(3) {
    let is_meant = |place: &usize| bits & (1 << place) != 0;
    let facts: Vec<Fact> = (0..FACTS.len()).filter(is_meant).map(|place| FACTS[place]).collect();
    let bytes = with(&facts);
    let own = facts.len() + usize::from(facts.contains(&Fact::Time));
    for kept in 0..=own {
      let report = streamed(&bytes, kept as u64);
      let omitted = (own - kept) as u64;
      assert_eq!(report[&DIAGNOSTICS[1..]].as_array().unwrap().len(), kept, "{facts:?}");
      assert!(reads(&report), "{facts:?} {kept}");
      assert!(reads(&omitting(&report, omitted, 0)), "{facts:?} {kept}");
      assert!(
        omitted == 0 || !reads(&omitting(&report, omitted - 1, 0)),
        "{facts:?} {kept}"
      );
      for left_out in 0..kept {
        let mut fewer = report.clone();
        fewer[&DIAGNOSTICS[1..]].as_array_mut().unwrap().remove(left_out);
        assert!(!reads(&omitting(&fewer, omitted, 0)), "{facts:?} {kept} {left_out}");
        assert!(reads(&omitting(&fewer, omitted + 1, 0)), "{facts:?} {kept} {left_out}");
      }
    }
  }
}

/// The two reports that the review of plan revision 314 read.
#[test]
fn one_omitted_diagnostic_stands_for_no_two_things() {
  for facts in [[Fact::Version, Fact::Trailing], [Fact::Number, Fact::Codec]] {
    let report = streamed(&with(&facts), 0);
    assert!(reads(&report));
    assert!(!reads(&omitting(&report, 1, 0)), "{facts:?}");
  }
}

/// What is missing can have a diagnostic or a reason, and each omitted one gives one of them: a length its own reason,
/// every version the one of the damage that hid them.
#[test]
fn what_is_missing_shares_no_omitted_diagnostic_with_what_is_forbidden() {
  let whole = written(&padded(vec![information_element(), tracks("A_TEST")]).repeat(2));
  let zeros = json!("00".repeat(16));
  let versions = ["document_type_version", "document_type_read_version"];
  let [unobserved, damaged] =
    ["end_of_input_not_observed", "damaged_structure"].map(|kind| reason("discovery", kind, None));
  let mut held = 0;
  for case in 0..3_usize * 2 * 3 * 2 * 2 {
    let [missing, lacks_length, forbidden] = [case % 3, case / 3 % 2, case / 6 % 3];
    let [has_unobserved, has_damage] = [case / 18 % 2, case / 36];
    if has_unobserved > lacks_length {
      continue;
    }
    let mut report = whole.clone();
    let details = report["format_details"].as_object_mut().unwrap();
    for version in &versions[..missing] {
      details.remove(*version);
    }
    for name in &["segment_unique_identifier", "previous_segment"][..forbidden] {
      let link = json!({"unique_identifier": zeros});
      details.insert(
        (*name).to_owned(),
        if *name == "previous_segment" {
          link
        } else {
          zeros.clone()
        },
      );
    }
    if lacks_length > 0 {
      report.as_object_mut().unwrap().remove("size");
    }
    let reasons = report.pointer_mut(REASONS).unwrap().as_array_mut().unwrap();
    reasons.extend((has_unobserved > 0).then(|| unobserved.clone()));
    reasons.extend((has_damage > 0).then(|| damaged.clone()));
    assert_eq!(report.pointer(FIRST).unwrap().as_array().unwrap().len(), 1);
    for (diagnostics, reasons) in (0..6).flat_map(|diagnostics| (0..3).map(move |reasons| (diagnostics, reasons))) {
      // The length has a diagnostic or its reason, and the versions have one each or one reason.
      let is_told = [false, true].into_iter().any(|is_length_warned_of| {
        [false, true].into_iter().any(|are_versions_warned_of| {
          let of_the_length = if is_length_warned_of {
            (lacks_length, 0)
          } else {
            (0, lacks_length - has_unobserved)
          };
          let of_the_versions = if are_versions_warned_of {
            (missing, 0)
          } else {
            (0, usize::from(missing > 0 && has_damage == 0))
          };
          forbidden + of_the_length.0 + of_the_versions.0 <= diagnostics
            && of_the_length.1 + of_the_versions.1 <= reasons
        })
      });
      let changed = omitting(&report, diagnostics as u64, reasons as u64);
      assert_eq!(
        reads(&changed),
        is_told,
        "{case}: {missing} {lacks_length} {forbidden} beside {diagnostics} {reasons}"
      );
      held += 1;
    }
  }
  assert_eq!(held, 972);
}

/// The length of the EBML header with which `bytes` start.
pub(super) fn header_length(bytes: &[u8]) -> usize {
  let length = bytes.windows(4).position(|bytes| bytes == [0x18, 0x53, 0x80, 0x67]);
  length.unwrap()
}

#[test]
fn a_warning_stands_at_the_place_of_its_element() {
  let bytes = with(&FACTS);
  let report = written(&bytes);
  let warnings = report[&DIAGNOSTICS[1..]].as_array().unwrap().clone();
  assert_eq!(warnings.len(), FACTS.len() + 1);
  let start = json!(header_length(&bytes));
  for (index, warning) in warnings.iter().enumerate() {
    let with = |member: &str, value: Option<Value>| {
      let mut changed = warnings.clone();
      let warning = changed[index].as_object_mut().unwrap();
      match value {
        Some(value) => warning.insert(member.to_owned(), value),
        None => warning.remove(member),
      };
      reads_with(&report, &[(DIAGNOSTICS, Some(json!(changed)))])
    };
    assert!(with("offset", Some(warning["offset"].clone())));
    assert!(!with("offset", None), "{warning}");
    for offset in [bytes.len() as u64, 4_096, u64::from(u32::MAX)] {
      assert!(!with("offset", Some(json!(offset))), "{warning} at {offset}");
    }
    // The first segment starts behind the header, which has the versions alone, and nothing starts at the header.
    let is_of_a_version = warning["message"].as_str().unwrap().starts_with("DocType");
    assert!(!with("offset", Some(json!(0))), "{warning}");
    assert_eq!(with("offset", Some(json!(9))), is_of_a_version, "{warning}");
    assert!(warning["offset"].as_u64() < start.as_u64() || !is_of_a_version);
  }
}

/// What follows the first segment explains nothing in it.
#[test]
fn a_warning_behind_the_next_document_tells_nothing_of_the_first() {
  let first = with(&[Fact::Number]);
  let report = written(&first.repeat(2));
  let mut warnings = report[&DIAGNOSTICS[1..]].clone();
  // TrackNumber belongs to the first of three entries. Leave the other two
  // their 20 bytes each before the next document.
  warnings[0]["offset"] = json!(first.len() - 42);
  assert!(reads_with(&report, &[(DIAGNOSTICS, Some(warnings.clone()))]));
  for offset in [
    first.len() - 41,
    first.len() - 2,
    first.len() - 1,
    first.len(),
    first.len() + 40,
  ] {
    warnings[0]["offset"] = json!(offset);
    assert!(
      !reads_with(&report, &[(DIAGNOSTICS, Some(warnings.clone()))]),
      "{offset}"
    );
  }
}

#[test]
fn an_error_warns_of_what_it_observed_at_its_place() {
  let information = information_with(vec![Element::new(0x73A4, [0; 16]), Element::new(0x7BA9, [0xFF])]);
  let error = probe_bytes(&document(vec![information])).unwrap_err();
  let record = serde_json::to_value(error.to_record()).unwrap();
  let reads = |record: &Value| serde_json::from_value::<ErrorRecord>(record.clone()).is_ok();
  assert!(reads(&record));
  let list = "/observations/diagnostics";
  let count = record.pointer(list).unwrap().as_array().unwrap().len();
  assert_eq!(count, 2);
  for index in 0..count {
    let mut changed = record.clone();
    changed.pointer_mut(list).unwrap()[index]
      .as_object_mut()
      .unwrap()
      .remove("offset");
    assert!(!reads(&changed), "{index}");
    let mut fewer = record.clone();
    fewer.pointer_mut(list).unwrap().as_array_mut().unwrap().remove(index);
    assert!(!reads(&fewer), "{index}");
    fewer["record"]["omitted_diagnostics"] = json!("1");
    fewer["record"]["exhausted"] = json!(["diagnostics"]);
    assert!(reads(&fewer), "{index}");
  }
}
