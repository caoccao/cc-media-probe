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

//! What a report has to say the same of in every place: for the reader (JSON guide sections 8 and 10), or for a probe of
//! this version alone (`consistency-check.md` section 6; RFC 9559 sections 5.1.2 and 5.1.4).

#![cfg(feature = "serde")]

use super::cases::{document, header, information_element, tracks};
use cc_media_probe::{Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use serde_json::{Value, json};

fn written(elements: Vec<Element>) -> Value {
  serde_json::to_value(probe_bytes(&document(elements)).unwrap()).unwrap()
}

/// Whether a probe of this version gives the report `value`, which the reader has to take.
pub(super) fn gives(value: &Value) -> bool {
  crate::given::is_given::<MediaReport>(value)
}

/// Whether the reader takes the report `value`, whoever gives it.
pub(super) fn reads(value: &Value) -> bool {
  crate::given::is_read::<MediaReport>(value)
}

/// Model a cut before the entry could establish any omitted defaults.
pub(super) fn remove_track_defaults(report: &mut Value, index: usize) {
  let track = report["format_details"]["tracks"][index].as_object_mut().unwrap();
  for name in ["flag_enabled", "flag_default", "flag_forced", "flag_lacing"] {
    assert_eq!(track.remove(name).unwrap()["stored"], false);
  }
  report["streams"][index]["disposition"] = json!({});
}

/// `report`, which a probe gives, once each member at `paths` has the value beside it, or is removed.
pub(super) fn changed(report: &Value, paths: &[(&str, Option<Value>)]) -> Value {
  assert!(gives(report));
  let mut changed = report.clone();
  for (path, value) in paths {
    let (parent, member) = path.rsplit_once('/').unwrap();
    let parent = changed.pointer_mut(parent).unwrap().as_object_mut().unwrap();
    match value {
      Some(value) => parent.insert(member.to_owned(), value.clone()),
      None => parent.remove(member),
    };
  }
  changed
}

/// Whether a probe of this version still gives `report` once it is `changed`.
pub(super) fn gives_with(report: &Value, paths: &[(&str, Option<Value>)]) -> bool {
  gives(&changed(report, paths))
}

/// Whether the reader still takes `report` once it is `changed`.
pub(super) fn reads_with(report: &Value, paths: &[(&str, Option<Value>)]) -> bool {
  reads(&changed(report, paths))
}

#[test]
fn a_report_of_these_formats_has_the_details_of_its_segment() {
  for name in ["matroska", "webm"] {
    let segment = Element::master(0x1853_8067, [information_element(), tracks("A_OPUS")]);
    let bytes = [header(name), segment.build().unwrap()].concat();
    let report = serde_json::to_value(probe_bytes(&bytes).unwrap()).unwrap();
    assert!(!reads_with(&report, &[("/format_details", None)]));
    let empty = [
      ("/format_details", None),
      ("/streams", Some(json!([]))),
      ("/media_type", None),
      ("/completeness/headers", Some(json!("complete"))),
      ("/completeness/reasons", Some(json!([]))),
      ("/completeness/record/first_reasons", Some(json!([]))),
    ];
    assert!(!reads_with(&report, &empty));
    assert!(!reads_with(&report, &empty[..1]));
    // Details of a kind that this version does not know are none of these formats either.
    assert!(!reads_with(
      &report,
      &[("/format_details/kind", Some(json!("future_container")))]
    ));
  }
}

#[test]
fn a_complete_discovery_has_a_track() {
  let report = written(vec![information_element(), tracks("A_TEST")]);
  let none = [
    ("/streams", Some(json!([]))),
    ("/format_details/tracks", Some(json!([]))),
  ];
  assert!(!gives_with(&report, &none));
  let mut empty = none.to_vec();
  empty.push(("/media_type", None));
  assert!(!gives_with(&report, &empty));
}

/// A second document leaves discovery open, which says nothing of what the first one lacks.
#[test]
fn a_lost_declaration_has_a_reason_of_its_own() {
  let first = document(vec![information_element(), tracks("A_TEST")]);
  let report = serde_json::to_value(probe_bytes(&first.repeat(2)).unwrap()).unwrap();
  assert_eq!(report["completeness"]["discovery"], json!("incomplete"));
  for lost in [
    vec![
      ("/streams", Some(json!([]))),
      ("/format_details/tracks", Some(json!([]))),
    ],
    vec![
      ("/streams/0/native_identifier", None),
      ("/format_details/tracks/0/track_number", None),
    ],
    vec![
      ("/streams/0/unique_identifier", None),
      ("/format_details/tracks/0/track_unique_identifier", None),
    ],
  ] {
    assert!(!gives_with(&report, &lost), "{lost:?}");
  }
}

#[test]
fn only_an_identifier_that_was_read_names_a_codec() {
  let report = written(vec![information_element(), tracks("A_TEST")]);
  let missing = [
    ("/format_details/tracks/0/codec_identifier", None),
    ("/streams/0/codec/raw_identifiers", Some(json!([]))),
  ];
  assert!(!gives_with(&report, &missing));
  let mut unnamed = missing.to_vec();
  unnamed.push(("/streams/0/codec/codec", None));
  assert!(!gives_with(&report, &unnamed));
  assert!(!reads_with(&report, &[("/streams/0/codec/codec", None)]));
}

#[test]
fn a_header_state_that_follows_from_the_codec_agrees_with_it() {
  let identification = "/streams/0/header_status/identification";
  for (codec, own, others) in [
    ("A_TEST", "unknown_codec", ["pending_parser"]),
    ("A_WAVPACK4", "pending_parser", ["unknown_codec"]),
    ("A_PCM/INT/LIT", "identification_only", ["unknown_codec"]),
  ] {
    let report = written(vec![information_element(), tracks(codec)]);
    assert_eq!(report.pointer(identification), Some(&json!(own)));
    for other in others {
      assert!(!gives_with(&report, &[(identification, Some(json!(other)))]), "{codec}");
    }
  }
  let report = written(vec![information_element(), tracks("A_WAVPACK4")]);
  assert!(!gives_with(
    &report,
    &[("/streams/0/codec/codec", Some(json!("unknown")))]
  ));
}

#[test]
fn an_exact_duration_is_the_one_that_the_segment_stores() {
  let information = Element::master(
    0x1549_A966,
    [
      Element::new(0x4489, f64::MAX.to_be_bytes()),
      Element::new(0x4D80, b"Mux"),
      Element::new(0x5741, b"Write"),
    ],
  );
  let report = written(vec![information, tracks("A_TEST")]);
  let values = "/format_details/exact_values";
  let exact = report.pointer(values).unwrap().as_array().unwrap().clone();
  assert_eq!(exact.len(), 2);
  let with = |exact: Vec<Value>| [(values, Some(Value::Array(exact)))];
  assert!(!gives_with(&report, &with(Vec::new())));
  assert!(!gives_with(&report, &with(vec![exact[1].clone()])));
  for doubled in [&exact[0], &exact[1]] {
    assert!(!reads_with(
      &report,
      &with([exact.clone(), vec![doubled.clone()]].concat())
    ));
  }
  let size = json!({
    "field": "size", "numerator": "9007199254740993", "inputs": [{"name": "length", "value": "9007199254740993"}],
  });
  let mut warnings = report["diagnostics"].as_array().unwrap().clone();
  let mut of_the_size = warnings[0].clone();
  of_the_size["offset"] = json!(0);
  let unwarned = warnings.clone();
  warnings.push(of_the_size);
  let sized_beside = |sizes: Vec<Value>, warnings: &[Value]| {
    let mut paths = vec![("/size", None), ("/diagnostics", Some(json!(warnings)))];
    paths.extend(with([exact.clone(), sizes].concat()));
    changed(&report, &paths)
  };
  let sized = |sizes: Vec<Value>| sized_beside(sizes, &warnings);
  assert!(gives(&sized(vec![size.clone()])));
  assert!(!gives(&sized_beside(vec![size.clone()], &unwarned)));
  assert!(!reads(&sized(vec![size.clone(), size.clone()])));
  for (path, value) in [
    ("/inputs/0/value", json!("9007199254740995")),
    ("/inputs/0/name", json!("other")),
    ("/inputs", json!([])),
  ] {
    let mut wrong = size.clone();
    *wrong.pointer_mut(path).unwrap() = value;
    assert!(!gives(&sized(vec![wrong])), "{path}");
  }
  for index in 0..3 {
    let mut inputs = exact[1]["inputs"].as_array().unwrap().clone();
    assert_eq!(inputs.len(), 3);
    inputs.remove(index);
    let path = "/format_details/exact_values/1/inputs";
    assert!(!gives_with(&report, &[(path, Some(Value::Array(inputs)))]), "{index}");
  }
  let mut more = exact[1]["inputs"].as_array().unwrap().clone();
  more.push(json!({"name": "other", "value": "1"}));
  assert!(!gives_with(
    &report,
    &[("/format_details/exact_values/1/inputs", Some(Value::Array(more)))]
  ));
  for (path, value) in [
    ("/format_details/exact_values/1/numerator", json!("9007199254740993")),
    ("/format_details/exact_values/1/denominator", json!("9007199254740993")),
    ("/format_details/exact_values/1/inputs/2/value", json!("1")),
    ("/format_details/exact_values/0/numerator", json!("9007199254740993")),
    ("/format_details/exact_values/0/denominator", json!("9007199254740993")),
    ("/format_details/exact_values/0/inputs/0/value", json!("1")),
    ("/format_details/exact_values/0/inputs/1/value", json!("1")),
    ("/format_details/exact_values/1/inputs/0/value", json!("1")),
    ("/format_details/exact_values/1/inputs", json!([])),
  ] {
    assert!(!gives_with(&report, &[(path, Some(value))]), "{path}");
  }
  for (path, value) in [
    ("/format_details/exact_values/1/inputs/2/value", json!("not a number")),
    ("/format_details/stored_duration/bits", json!("9218868437227405310")),
  ] {
    assert!(!reads_with(&report, &[(path, Some(value))]), "{path}");
  }
}

#[test]
fn a_media_type_is_one_of_its_document_and_its_streams() {
  let report = written(vec![information_element(), tracks("A_TEST")]);
  assert_eq!(report["media_type"], json!("audio/matroska"));
  for other in [
    "audio/webm",
    "video/matroska",
    "audio/flac",
    "audio/matroskaZZ",
    "audio/matroska-3d",
    "audio/",
  ] {
    assert!(!gives_with(&report, &[("/media_type", Some(json!(other)))]), "{other}");
  }
  // A complete discovery of audio alone has the type, and so has every report with a video stream.
  assert!(!gives_with(&report, &[("/media_type", None)]));
  let video = Element::master(
    0x1654_AE6B,
    [Element::master(
      0xAE,
      [
        Element::unsigned(0xD7, 1),
        Element::unsigned(0x73C5, 1),
        Element::unsigned(0x83, 1),
        Element::new(0x86, b"V_TEST"),
      ],
    )],
  );
  let report = written(vec![information_element(), video]);
  assert_eq!(report["media_type"], json!("video/matroska"));
  assert!(!gives_with(&report, &[("/media_type", None)]));
  for other in ["video/matroska3d", "video/webm", "audio/matroska", "video/matroska-3D"] {
    assert!(!gives_with(&report, &[("/media_type", Some(json!(other)))]), "{other}");
  }
  // The registered type of a stereoscopic track, which a later version can tell (RFC 9559 section 27.18.3).
  assert!(gives_with(
    &report,
    &[("/media_type", Some(json!("video/matroska-3d")))]
  ));
}

#[test]
fn an_audio_type_stands_beside_no_stream_that_can_be_missing() {
  let audio = |report: &Value| {
    assert!(report.get("media_type").is_none());
    gives_with(report, &[("/media_type", Some(json!("audio/matroska")))])
  };
  let elements = || vec![information_element(), tracks("A_TEST")];
  // A second segment under the same header, a second document, and an input that ends inside an element.
  let mut repeated = document(elements());
  repeated.extend(Element::master(0x1853_8067, elements()).build().unwrap());
  let two = [document(elements()), document(elements())].concat();
  let mut cut = document(elements());
  cut.extend([0x1F, 0x43, 0xB6, 0x75, 0x90, 0]);
  for bytes in [&repeated, &two, &cut] {
    assert!(!audio(&serde_json::to_value(probe_bytes(bytes).unwrap()).unwrap()));
  }
  // An input whose end no read showed, and limits that stopped the walk or refused a declaration.
  let whole = document(elements());
  let used = probe_bytes(&whole).unwrap().usage().clone();
  let twice = document(vec![
    information_element(),
    Element::master(
      0x1654_AE6B,
      vec![Element::master(0xAE, [Element::unsigned(0xD7, 1), Element::unsigned(0x83, 2)]); 2],
    ),
  ]);
  for (bytes, limits) in [
    (&whole, Limits::new().with_bytes_read(whole.len() as u64)),
    (&whole, Limits::new().with_work_units(used.work_units() - 1)),
    (&twice, Limits::new().with_streams(1)),
  ] {
    let report = Prober::new()
      .with_limits(limits)
      .probe_stream(bytes.as_slice())
      .unwrap();
    assert_eq!(report.streams().len(), 1);
    assert!(!audio(&serde_json::to_value(report).unwrap()));
  }
}

#[test]
fn each_linked_segment_has_its_reference() {
  let linked = Element::master(
    0x1549_A966,
    [
      Element::new(0x73A4, [1; 16]),
      Element::new(0x003C_B923, [3; 16]),
      Element::new(0x003C_83AB, b"before"),
      Element::new(0x003E_83BB, b"after"),
      Element::new(0x4D80, b"Mux"),
      Element::new(0x5741, b"Write"),
    ],
  );
  let report = written(vec![linked, tracks("A_TEST")]);
  assert_eq!(report["completeness"]["discovery"], json!("complete"));
  let references = report["external_references"].as_array().unwrap().clone();
  assert_eq!(references.len(), 2);
  let with = |references: Vec<Value>| [("/external_references", Some(Value::Array(references)))];
  assert!(!gives_with(&report, &with(vec![references[0].clone()])));
  assert!(!gives_with(&report, &with(vec![references[1].clone()])));
  assert!(!gives_with(&report, &with(Vec::new())));
  let doubled = vec![references[0].clone(), references[0].clone(), references[1].clone()];
  assert!(!gives_with(&report, &with(doubled)));
  let mut owned = references[0].clone();
  owned["owner"] = json!({"kind": "stream", "index": 0, "chapter_path": []});
  let gone = ("/format_details/previous_segment", None);
  assert!(!gives_with(&report, &with(vec![owned.clone(), references[1].clone()])));
  assert!(!gives_with(
    &report,
    &[with(vec![owned.clone(), references[1].clone()])[0].clone(), gone]
  ));
  assert!(!gives_with(&report, &with([references.clone(), vec![owned]].concat())));
  let mut nameless = references[0].clone();
  nameless.as_object_mut().unwrap().remove("role");
  assert!(!gives_with(
    &report,
    &with([references.clone(), vec![nameless]].concat())
  ));
  for (path, value) in [
    ("/external_references/0/location", Some(json!("elsewhere"))),
    ("/external_references/0/location", None),
    ("/external_references/0/identifier", None),
    (
      "/external_references/1/identifier",
      Some(json!("03030303030303030303030303030303")),
    ),
    ("/external_references/0/role", None),
    ("/external_references/0/kind", Some(json!("data_reference"))),
    ("/format_details/previous_segment", None),
    ("/format_details/next_segment", None),
    ("/format_details/next_segment/filename", Some(json!("elsewhere"))),
  ] {
    assert!(!gives_with(&report, &[(path, value)]), "{path}");
  }
}

#[test]
fn a_duration_is_the_one_that_the_segment_stores() {
  let report = written(vec![information_element(), tracks("A_TEST")]);
  assert_eq!(report["completeness"]["timing"], json!("established"));
  for paths in [
    vec![("/format_details/stored_duration", None)],
    vec![("/format_details/timestamp_scale", None)],
    vec![
      ("/format_details/stored_duration", None),
      ("/duration", None),
      ("/duration_provenance", None),
      ("/bit_rate", None),
      ("/bit_rate_provenance", None),
    ],
    vec![
      ("/duration", None),
      ("/duration_provenance", None),
      ("/bit_rate", None),
      ("/bit_rate_provenance", None),
    ],
    vec![("/completeness/timing", Some(json!("not_available_by_design")))],
    vec![("/duration", Some(json!({"numerator": 1, "denominator": 1})))],
    vec![(
      "/format_details/timestamp_scale",
      Some(json!({"stored": true, "value": "1000001"})),
    )],
    vec![("/creation_time", None)],
    vec![("/format_details/date_utc", None)],
  ] {
    assert!(!gives_with(&report, &paths), "{paths:?}");
  }
  // A segment that was walked whole has a rate, which is that of a whole number of bytes, no more than the input has.
  let no_rate = [("/bit_rate", None), ("/bit_rate_provenance", None)];
  assert!(!gives_with(&report, &no_rate));
  let bytes = report["size"].as_u64().unwrap();
  for (numerator, denominator) in [(1, 7), (1, 1), (bytes * 8 * 2_000, 2_501)] {
    let rate = json!({"numerator": numerator, "denominator": denominator});
    assert!(
      !gives_with(&report, &[("/bit_rate", Some(rate))]),
      "{numerator}/{denominator}"
    );
  }
  // The declared size of a segment that the input's end cut can be larger than the input.
  let mut cut = [
    header("matroska"),
    Element::master(0x1853_8067, [information_element(), tracks("A_TEST")])
      .with_size(100_000)
      .build()
      .unwrap(),
  ]
  .concat();
  cut.push(0xEC);
  let report = serde_json::to_value(probe_bytes(&cut).unwrap()).unwrap();
  assert!(report.get("bit_rate").is_some());
  assert!(gives(&report));
  let without = written(vec![tracks("A_TEST")]);
  assert_eq!(without["completeness"]["timing"], json!("not_available_by_design"));
  for timing in ["established", "not_applicable"] {
    assert!(!gives_with(&without, &[("/completeness/timing", Some(json!(timing)))]));
  }
}
