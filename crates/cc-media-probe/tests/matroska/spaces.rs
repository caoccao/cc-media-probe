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

//! What one start of the first segment has to leave room for at once: the headers with their size fields, everything
//! that the segment holds, and what stands behind it (`consistency-check.md` section 6; the review of plan revision
//! 320).

use super::bounds::{failed, is_record, warning};
use super::cases::{information_element, tracks};
use super::elements::{changed, padding, rate, second};
use super::explained::{FIRST, REASONS, known, reason, written};
use super::form::{gives, gives_with};
use super::raw::{information_with, track_with};
use super::sources::Unmeasured;
use super::warnings::{DIAGNOSTICS, header_length, omitting};
use cc_media_probe::{Limits, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

/// The fewest bytes of the headers ahead of the data of a segment in a document of the type matroska.
const LEAST_START: usize = 21;

fn title(bytes: usize) -> Element {
  Element::new(0x7BA9, vec![b'a'; bytes])
}

fn document_with(header: Vec<Element>, elements: Vec<Element>) -> Vec<u8> {
  let mut fields = vec![Element::new(0x4282, b"matroska")];
  fields.extend(header);
  let mut bytes = Element::master(0x1A45_DFA3, fields).build().unwrap();
  bytes.extend(Element::master(0x1853_8067, elements).build().unwrap());
  bytes
}

/// A warning of each of so many names in the EBML header leaves as many starts of the segment, and few of these leave it
/// the bytes of its title. However many there are, what a probe gives reads.
#[test]
fn a_header_with_many_warnings_reads() {
  for count in [1, 63, 64, 65, 300, 3_000] {
    let names = (0..count).map(|_| {
      let fields = [Element::new(0x4283, [0xFF]), Element::new(0x4284, [1])];
      Element::master(0x4281, fields)
    });
    let elements = vec![information_with(vec![second(), title(950)]), tracks("A_TEST")];
    let bytes = document_with(names.collect(), elements);
    let limits = Limits::new().with_diagnostics(count);
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
    assert_eq!(report.diagnostics().len() as u64, count);
    let report = serde_json::to_value(report).unwrap();
    assert!(gives(&report), "{count}");
    // The header needs the bytes of each of them.
    let size = ("/size", Some(json!(bytes.len() / 2)));
    assert!(!gives_with(&report, &[size]) || count == 1, "{count}");
  }
}

/// The source failed at the first byte that the probe could not read, so everything that it told of ended by there.
#[test]
fn a_partial_report_ends_ahead_of_the_failure() {
  let first = known(vec![
    information_with(vec![second(), Element::new(0x7BA9, [0xFF])]),
    tracks("A_TEST"),
  ]);
  let two = first.repeat(2);
  let failure = |bytes: &[u8]| {
    let error = Prober::new()
      .probe_source(Unmeasured { bytes, fail: true })
      .unwrap_err();
    serde_json::to_value(error.to_record()).unwrap()
  };
  let record = failure(&two);
  assert!(is_record(&record));
  let at = |record: &Value, offset: usize| is_record(&changed(record, "offset", Some(json!(offset))));
  // The header of the second document and the one of its segment were read.
  assert!(at(&record, first.len() + 10));
  for offset in [first.len(), first.len() + 5, first.len() + 9] {
    assert!(!at(&record, offset), "{offset}");
  }
  let record = failure(&first);
  let stop = first.len();
  let with_warning = |original: &Value, code: &str, offset: usize| {
    let mut record = original.clone();
    let list = record.pointer_mut("/partial_report/diagnostics").unwrap();
    let list = list.as_array_mut().unwrap();
    list.retain(|own| own["code"] != code);
    list.push(warning(code, offset as u64));
    is_record(&record)
  };
  let with = |code, offset| with_warning(&record, code, offset);
  assert!(is_record(&record));
  assert!(with("text.not_decoded", stop - 4));
  for offset in stop - 3..=stop {
    assert!(!with("text.not_decoded", offset), "{offset}");
  }
  // The unpadded input ends with the last byte of a retained field.
  let damage = "matroska.damaged_structure";
  assert!(!with(damage, stop - 1));
  let padded = known(vec![
    information_with(vec![second(), Element::new(0x7BA9, [0xFF])]),
    tracks("A_TEST"),
    padding(0),
  ]);
  let record = failure(&padded);
  assert!(with_warning(&record, damage, padded.len() - 1));
  assert!(!with_warning(&record, damage, padded.len()));
}

/// The working memory ends a walk behind its last element alone where that one's warning was omitted, and never where the
/// source failed.
#[test]
fn a_stop_leaves_out_one_element_and_its_warning() {
  let fields = vec![Element::new(0x4444, [1; 16]), Element::new(0x4444, [2; 16])];
  let bytes = known(vec![information_with(fields)]);
  let mut record = failed(&bytes, Limits::new());
  record["reason"] = json!({"kind": "limit_exhausted", "limit": "working_memory"});
  record["record"]["exhausted"] = json!(["working_memory"]);
  record["record"]["first_stopped"] = json!([{"limit": "working_memory", "part": "discovery"}]);
  let at = |record: &Value, back: usize| is_record(&changed(record, "offset", Some(json!(bytes.len() - back))));
  assert!(at(&record, 0) && !at(&record, 1));
  record["record"]["omitted_diagnostics"] = json!("1");
  // An identifier has 19 bytes with its ID and its size.
  assert!(at(&record, 19) && !at(&record, 20) && !at(&record, 38));

  let error = Prober::new()
    .probe_source(Unmeasured {
      bytes: &bytes,
      fail: true,
    })
    .unwrap_err();
  let mut record = serde_json::to_value(error.to_record()).unwrap();
  assert!(is_record(&record));
  record["reason"] = json!({"kind": "limit_exhausted", "limit": "working_memory"});
  record["record"]["exhausted"] = json!(["working_memory"]);
  record["record"]["first_stopped"] = json!([{"limit": "working_memory", "part": "discovery"}]);
  record["record"]["omitted_diagnostics"] = json!("1");
  assert!(at(&record, 0) && !at(&record, 1));
}

/// A version that the probe kept had its byte ahead of the stop, and one without a number its header alone.
#[test]
fn a_kept_version_was_read_ahead_of_the_stop() {
  for (stored, bytes) in [(vec![0], 4), (vec![0; 9], 3)] {
    let header = vec![padding(9), Element::new(0x4287, stored)];
    let whole = document_with(header, vec![information_element()]);
    let mut held = 0;
    for units in 0..9 {
      let record = failed(&whole, Limits::new().with_work_units(units));
      let list = record.pointer("/observations/diagnostics").and_then(Value::as_array);
      let Some(place) = list.and_then(|list| list.iter().find(|own| own["code"] == "matroska.invalid_value")) else {
        continue;
      };
      // The first element of the `Info`.
      if record["observations"]["format_details"].get("title").is_some() {
        continue;
      }
      let place = place["offset"].as_u64().unwrap();
      assert!(is_record(&record));
      assert!(
        is_record(&changed(&record, "offset", Some(json!(place + bytes)))),
        "{bytes} {record}"
      );
      assert!(!is_record(&changed(&record, "offset", Some(json!(place + bytes - 1)))));
      held += 1;
    }
    assert!(held > 0);
  }
}

/// A segment without a bit rate states its size too where trailing data follow, in a field that its bytes fit.
#[test]
fn a_segment_without_a_rate_has_a_size_field_for_its_bytes() {
  let others = known(vec![information_with(vec![title(0)]), tracks("A_TEST")]);
  let of_the_others = others.len() - header_length(&others) - 5;
  for (bytes, start) in [(126, LEAST_START), (127, LEAST_START + 1)] {
    let own = vec![information_with(vec![title(bytes - of_the_others)]), tracks("A_TEST")];
    let whole = [&known(own)[..], &[0]].concat();
    let report = written(&whole);
    assert_eq!(
      report.pointer(DIAGNOSTICS).unwrap()[0]["code"],
      "matroska.trailing_data"
    );
    let ends_at = |end: usize| {
      let own = json!([warning("matroska.trailing_data", end as u64)]);
      gives_with(&report, &[(DIAGNOSTICS, Some(own)), ("/size", Some(json!(end + 1)))])
    };
    assert!(ends_at(start + bytes), "{bytes}");
    assert!(!ends_at(start + bytes - 1), "{bytes}");
    // Without them the end of the input ends a segment of unknown size.
    let without = |end: usize| gives_with(&report, &[(DIAGNOSTICS, Some(json!([]))), ("/size", Some(json!(end)))]);
    assert!(
      without(LEAST_START + bytes) && !without(LEAST_START + bytes - 1),
      "{bytes}"
    );
  }
}

/// The size of a segment whose rate is beyond the exact range over a second takes 8 octets, which stand behind whatever
/// a warning in the header tells of.
#[test]
fn the_size_field_of_a_missing_rate_stands_behind_the_header() {
  for between in 0..12_usize {
    let mut header = vec![Element::new(0x4287, [0])];
    if between >= 2 {
      header.push(padding(between - 2));
    }
    let elements = vec![information_with(vec![second()]), tracks("A_TEST"), padding(40)];
    let mut bytes = document_with(header, elements);
    bytes.truncate(bytes.len() - 20);
    let mut report = written(&bytes);
    assert!(gives(&report));
    for name in ["bit_rate", "bit_rate_provenance"] {
      report.as_object_mut().unwrap().remove(name);
    }
    report["completeness"]["timing"] = json!("cut_short");
    let limited = json!({"part": "timing", "reason": {"kind": "limit_exhausted", "limit": "retained_data"}});
    for path in [REASONS, FIRST] {
      let list = report.pointer_mut(path).unwrap().as_array_mut().unwrap();
      list.push(limited.clone());
    }
    let record = &mut report["completeness"]["record"];
    record["exhausted"] = json!(["retained_data"]);
    record["first_stopped"] = json!([{"limit": "retained_data", "part": "timing"}]);
    assert!(gives(&report), "{between}");
    let start = header_length(&bytes) + 5;
    let mut own = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap().clone();
    own.push(warning("value.beyond_exact_range", start as u64));
    let has_room = between >= 7;
    assert_eq!(
      gives_with(&report, &[(DIAGNOSTICS, Some(json!(own)))]),
      has_room,
      "{between}"
    );
  }
}

/// Another segment that nothing tells of has its own omitted warning and reason, and its own bytes.
#[test]
fn a_segment_that_nothing_tells_of_needs_what_it_has() {
  let bytes = known(vec![
    information_with(vec![second()]),
    track_with(0xD7, &[0]),
    padding(20),
  ]);
  let mut report = written(&bytes);
  let own = report["bit_rate"]["numerator"].as_u64().unwrap() / 8;
  let own = usize::try_from(own).unwrap();
  report["diagnostics"] = json!([]);
  // One byte more than a size field of one octet can state, right behind the least headers.
  let least = 127;
  assert!(own < least);
  let with = |more: usize, diagnostics: u64, reasons: u64| {
    let end = LEAST_START + least + more;
    let trailing = json!([warning("matroska.trailing_data", end as u64)]);
    gives_with(
      &omitting(&report, diagnostics, reasons),
      &[
        (DIAGNOSTICS, Some(trailing)),
        ("/size", Some(json!(end + 1))),
        rate(least),
      ],
    )
  };
  // The size field has the byte.
  assert!(with(1, 1, 0) && !with(0, 1, 0));
  // The omitted warning is that of the number, and only a second one can be of a segment, behind its five bytes.
  assert!(!with(0, 1, 1) && !with(0, 2, 1));
  assert!(with(5, 2, 1));
}

/// Whatever ended the walk came behind another segment, whether or not that one has a place in the report.
#[test]
fn a_segment_without_a_place_was_met_ahead_of_the_end() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  let repeated = first[header_length(&first)..].to_vec();
  let mut bytes = [&first[..], &repeated].concat();
  bytes.extend([0x1A, 0x45, 0xDF]);
  let report = written(&bytes);
  let reasons = report.pointer(REASONS).unwrap().as_array().unwrap().clone();
  assert_eq!(reasons[0], reason("discovery", "further_segments_not_examined", None));
  assert_eq!(reasons[1], reason("discovery", "truncated_input", None));
  let omitted = omitting(&report, 1, 0);
  let with = |own: [&Value; 2]| {
    gives_with(
      &omitted,
      &[
        (DIAGNOSTICS, Some(json!([]))),
        (REASONS, Some(json!(own))),
        (FIRST, Some(json!([own[0]]))),
      ],
    )
  };
  assert!(with([&reasons[0], &reasons[1]]));
  assert!(!with([&reasons[1], &reasons[0]]));
}

fn entry(number: &[u8], unique: &[u8], codec: usize) -> Element {
  let fields = [
    (0x86, vec![b'A'; codec]),
    (0x83, vec![2]),
    (0xD7, number.to_vec()),
    (0x73C5, unique.to_vec()),
  ];
  Element::master(0xAE, fields.map(|(identifier, data)| Element::new(identifier, data)))
}

/// Each identity that is missing for its length has a warning with its own room, whatever the other entries lack.
#[test]
fn each_missing_identity_has_the_room_that_it_needs() {
  let entries = [entry(&[1; 9], &[1; 9], 6), entry(&[1], &[1; 9], 6)];
  let bytes = known(vec![
    information_element(),
    Element::master(0x1654_AE6B, entries),
    padding(20),
  ]);
  let report = written(&bytes);
  let all = report.pointer(DIAGNOSTICS).unwrap().as_array().unwrap();
  let places: Vec<u64> = all.iter().map(|own| own["offset"].as_u64().unwrap()).collect();
  let [number, unique, other] = places[..] else {
    panic!("{places:?}");
  };
  assert!(gives(&report));
  let with = |last: u64| {
    let own = [number, unique, last].map(|place| warning("matroska.invalid_value", place));
    gives_with(&report, &[(DIAGNOSTICS, Some(json!(own)))])
  };
  // The last identity follows both the 12-byte TrackUID and the next
  // TrackEntry header. The first number has only 11 bytes available.
  assert!(with(other) && with(unique + 14));
  for distance in 11..14 {
    assert!(!with(unique + distance));
  }
}

/// An identity that is missing for its length lengthens the entry and the `Tracks`, whose size fields hold its bytes.
#[test]
fn a_missing_identity_widens_the_size_fields_around_it() {
  for codec in 95..125 {
    let elements = vec![
      information_with(vec![second()]),
      Element::master(0x1654_AE6B, [entry(&[1], &[1; 9], codec)]),
    ];
    let bytes = known(elements);
    let report = written(&bytes);
    let own = report["bit_rate"]["numerator"].as_u64().unwrap() / 8;
    let own = usize::try_from(own).unwrap();
    assert!(gives_with(&report, &[rate(own)]), "{codec}");
    assert!(!gives_with(&report, &[rate(own - 1)]), "{codec}");
  }
}

/// A warning in the header that is of no version tells of an element beside them.
#[test]
fn a_warning_beside_an_omitted_version_has_bytes_of_its_own() {
  // The version is the last element of the header, and its warning is that of another one of three bytes.
  let header = |more: usize| {
    let mut fields = vec![Element::new(0x4287, [0])];
    if more > 0 {
      fields.push(padding(more - 2));
    }
    document_with(fields, vec![information_element(), tracks("A_TEST")])
  };
  for more in [0, 2, 3, 4] {
    let bytes = header(more);
    let report = omitting(&written(&bytes), 1, 0);
    let start = header_length(&bytes);
    let own = json!([warning("matroska.invalid_value", start as u64 - 3)]);
    assert_eq!(gives_with(&report, &[(DIAGNOSTICS, Some(own))]), more >= 3, "{more}");
  }
}

/// A source of a known length that fails at one place.
struct Failing<'bytes> {
  bytes: &'bytes [u8],
  at: usize,
}

impl cc_media_probe::source::PositionalSource for Failing<'_> {
  fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> std::io::Result<usize> {
    let own = self.bytes[..self.at]
      .get(usize::try_from(position).unwrap()..)
      .unwrap_or_default();
    if own.is_empty() {
      return Err(std::io::ErrorKind::BrokenPipe.into());
    }
    let count = own.len().min(buffer.len());
    buffer[..count].copy_from_slice(&own[..count]);
    Ok(count)
  }

  fn length(&mut self) -> std::io::Result<Option<u64>> {
    Ok(Some(self.bytes.len() as u64))
  }
}

/// The header of a number that is none tells so, and nothing reads its data. So a source can fail inside the last one of
/// an entry that was read whole, whose warning has the bytes behind that place too, and no other value has them.
#[test]
fn a_number_without_a_value_reaches_behind_the_failure() {
  let fields = [
    (0x86, b"A_\xFF".to_vec()),
    (0x83, vec![0]),
    (0x73C5, vec![0]),
    (0xD7, vec![1; 9]),
  ];
  let fields = fields.map(|(identifier, data)| Element::new(identifier, data));
  let bytes = known(vec![
    information_element(),
    Element::master(0x1654_AE6B, [Element::master(0xAE, fields)]),
  ]);
  let last = bytes.len() - 11;
  for at in last + 2..=bytes.len() {
    let error = Prober::new().probe_source(Failing { bytes: &bytes, at });
    let record = match error {
      Ok(report) => {
        assert!(gives(&serde_json::to_value(report).unwrap()), "{at}");
        continue;
      }
      Err(error) => serde_json::to_value(error.to_record()).unwrap(),
    };
    assert!(is_record(&record), "{at}");
    let warnings = record
      .pointer("/partial_report/diagnostics")
      .unwrap()
      .as_array()
      .unwrap();
    assert_eq!(warnings.last().unwrap()["offset"], json!(last));
    // The value ahead of it was read, so it stands ahead of the failure with its bytes.
    let moved = |place: usize| {
      let mut record = record.clone();
      let count = warnings.len();
      record.pointer_mut("/partial_report/diagnostics").unwrap()[count - 2]["offset"] = json!(place);
      is_record(&record)
    };
    assert!(moved(last - 4) && !moved(last - 1), "{at}");
  }
}
