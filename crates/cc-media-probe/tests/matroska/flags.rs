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

//! Byte-exact `TrackEntry` flags (RFC 9559 sections 5.1.4.1.4 to 5.1.4.1.12; RFC 8794 sections 6.1 and 15.1).

use super::boundaries::{everywhere, warns};
use super::cases::{details, document, information_element};
use cc_media_probe::completeness::{DiscoveryStatus, Part, ReasonKind};
use cc_media_probe::details::StoredValue;
use cc_media_probe::probe_bytes;
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const INVALID: &str = "matroska.invalid_value";
const VERSION: &str = "matroska.element_version";

pub(super) fn entry(kind: u64, flags: Vec<Element>) -> Element {
  let mut fields = vec![
    Element::unsigned(0xD7, 1),
    Element::unsigned(0x73C5, 1),
    Element::unsigned(0x83, kind),
    Element::new(0x86, b"X_TEST"),
  ];
  fields.extend(flags);
  Element::master(0xAE, fields)
}

pub(super) fn sample(name: &str, version: u64, kind: u64, flags: Vec<Element>) -> Vec<u8> {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, name), Element::unsigned(0x4287, version)],
  );
  let tracks = Element::master(0x1654_AE6B, [entry(kind, flags)]);
  let segment = Element::master(0x1853_8067, [information_element(), tracks]);
  [header.build().unwrap(), segment.build().unwrap()].concat()
}

fn value(flag: Option<&StoredValue<u64>>) -> Option<(u64, bool)> {
  flag.map(|flag| (*flag.value(), flag.is_stored()))
}

#[test]
fn only_a_whole_entry_supplies_omitted_flags_even_in_version_one() {
  let bytes = sample("matroska", 1, 17, vec![Element::new(0xEC, [0])]);
  for end in [bytes.len() - 1, bytes.len()] {
    for result in everywhere(&bytes[..end]) {
      let report = result.unwrap();
      let track = details(&report).track(0).unwrap();
      let whole = end == bytes.len();
      for flag in [track.flag_enabled(), track.flag_default(), track.flag_lacing()] {
        assert_eq!(value(flag), whole.then_some((1, false)));
      }
      assert_eq!(value(track.flag_forced()), whole.then_some((0, false)));
      let disposition = report.streams()[0].disposition();
      assert_eq!(disposition.is_enabled(), whole.then_some(true));
      assert_eq!(disposition.is_default(), whole.then_some(true));
      assert_eq!(disposition.is_forced(), whole.then_some(false));
      assert_eq!(disposition.is_original_language(), None);
      assert!(!warns(&report, VERSION));
    }
  }
}

#[test]
fn a_cut_keeps_only_the_flags_already_read_including_empty_elements() {
  let flags = vec![
    Element::new(0x88, []),
    Element::new(0x55AF, []),
    Element::unsigned(0xB9, 0),
    Element::unsigned(0x55AA, 1),
  ];
  let bytes = sample("matroska", 4, 17, flags);
  for left in 0..=12 {
    let report = probe_bytes(&bytes[..bytes.len() - left]).unwrap();
    let track = details(&report).track(0).unwrap();
    assert_eq!(value(track.flag_default()), (left <= 10).then_some((1, false)));
    assert_eq!(value(track.flag_commentary()), (left <= 7).then_some((0, true)));
    assert_eq!(value(track.flag_enabled()), (left <= 4).then_some((0, true)));
    assert_eq!(value(track.flag_forced()), (left == 0).then_some((1, true)));
    assert_eq!(track.flag_lacing().is_some(), left == 0);
    let flags = report.streams()[0].disposition();
    assert_eq!(flags.is_enabled(), (left <= 4).then_some(false));
    assert_eq!(flags.is_commentary(), (left <= 7).then_some(false));
  }
}

#[test]
fn selection_depends_on_the_kind_and_on_an_explicit_webm_forced_value() {
  for name in ["matroska", "webm"] {
    for kind in [1, 2, 17, 18, 33, 99] {
      for forced in [None, Some(0), Some(1)] {
        let mut flags = vec![Element::unsigned(0x88, 0), Element::unsigned(0x9C, 0)];
        flags.extend(forced.map(|value| Element::unsigned(0x55AA, value)));
        let report = probe_bytes(&sample(name, 4, kind, flags)).unwrap();
        let track = details(&report).track(0).unwrap();
        assert_eq!(value(track.flag_lacing()), Some((0, true)));
        assert_eq!(
          value(track.flag_forced()),
          Some((forced.unwrap_or(0), forced.is_some()))
        );
        let disposition = report.streams()[0].disposition();
        assert_eq!(disposition.is_default(), matches!(kind, 1 | 2 | 17).then_some(false));
        let applies = kind == 17 || (name == "webm" && matches!(kind, 1 | 2) && forced.is_some());
        assert_eq!(disposition.is_forced(), applies.then_some(forced == Some(1)));
        assert_eq!(report.completeness().discovery(), &DiscoveryStatus::Complete);
      }
    }
  }
}

#[test]
fn optional_flags_are_independent_and_a_newer_element_is_read_with_a_warning() {
  let identifiers = [0x55AB, 0x55AC, 0x55AD, 0x55AE, 0x55AF];
  for (index, identifier) in identifiers.into_iter().enumerate() {
    for version in [3, 4] {
      let bytes = sample("matroska", version, 1, vec![Element::unsigned(identifier, 1)]);
      let report = probe_bytes(&bytes).unwrap();
      let track = details(&report).track(0).unwrap();
      let fields = [
        track.flag_hearing_impaired(),
        track.flag_visual_impaired(),
        track.flag_text_descriptions(),
        track.flag_original(),
        track.flag_commentary(),
      ];
      let disposition = report.streams()[0].disposition();
      let flags = [
        disposition.is_hearing_impaired(),
        disposition.is_visually_impaired(),
        disposition.has_text_descriptions(),
        disposition.is_original_language(),
        disposition.is_commentary(),
      ];
      for (place, field) in fields.into_iter().enumerate() {
        assert_eq!(value(field), (index == place).then_some((1, true)));
        assert_eq!(flags[place], (index == place).then_some(true));
      }
      assert_eq!(warns(&report, VERSION), version == 3);
      if version == 3 {
        assert_eq!(report.diagnostics()[0].offset(), Some(bytes.len() as u64 - 4));
      }
      assert!(report.completeness().is_complete());
    }
  }
}

fn damaged() -> Vec<u8> {
  let flags = vec![
    Element::unsigned(0xB9, 2),
    Element::unsigned(0x88, 2),
    Element::unsigned(0x55AF, u64::MAX),
    Element::new(0x9C, [0; 9]),
    Element::unsigned(0x55AA, 1),
  ];
  sample("matroska", 4, 17, flags)
}

#[test]
fn invalid_flags_have_separate_warnings_and_one_damage_reason_without_stopping_the_entry() {
  let bytes = damaged();
  for result in everywhere(&bytes) {
    let report = result.unwrap();
    let track = details(&report).track(0).unwrap();
    assert_eq!(value(track.flag_enabled()), Some((2, true)));
    assert_eq!(value(track.flag_default()), Some((2, true)));
    assert_eq!(value(track.flag_commentary()), Some((u64::MAX, true)));
    assert_eq!(track.flag_lacing(), None);
    let disposition = report.streams()[0].disposition();
    assert_eq!(disposition.is_enabled(), None);
    assert_eq!(disposition.is_default(), None);
    assert_eq!(disposition.is_commentary(), None);
    assert_eq!(disposition.is_forced(), Some(true));
    let warnings = report.diagnostics();
    assert_eq!(warnings.len(), 4);
    let expected = [
      ("FlagEnabled", 32),
      ("FlagDefault", 29),
      ("FlagCommentary", 26),
      ("FlagLacing", 15),
    ];
    for (warning, (name, behind)) in warnings.iter().zip(expected) {
      assert_eq!(warning.code().as_str(), INVALID);
      assert!(warning.message().starts_with(name));
      assert_eq!(warning.offset(), Some(bytes.len() as u64 - behind));
    }
    let reasons = report.completeness().reasons();
    assert_eq!(reasons.len(), 1);
    assert_eq!(reasons[0].part(), &Part::Discovery);
    assert_eq!(reasons[0].stream(), Some(0));
    assert_eq!(reasons[0].reason().kind(), &ReasonKind::DamagedStructure);
  }
}

#[test]
fn a_late_version_warning_fits_the_segment_even_with_padding_before_it() {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::new(0xEC, [0; 64])],
  );
  let flags = vec![Element::new(0xB9, []), Element::unsigned(0x55AE, 1)];
  let tracks = Element::master(0x1654_AE6B, [entry(2, flags)]);
  let segment = Element::master(0x1853_8067, [information_element(), tracks]);
  let bytes = [header.build().unwrap(), segment.build().unwrap()].concat();
  for left in [0, 1] {
    let report = probe_bytes(&bytes[..bytes.len() - left]).unwrap();
    let track = details(&report).track(0).unwrap();
    assert_eq!(value(track.flag_enabled()), Some((1, false)));
    assert_eq!(value(track.flag_original()), (left == 0).then_some((1, true)));
    assert_eq!(report.diagnostics().len(), 2);
    assert!(
      report
        .diagnostics()
        .iter()
        .all(|entry| entry.code().as_str() == VERSION)
    );
  }
}

#[test]
fn the_first_occurrence_and_the_chosen_copy_alone_supply_the_flags() {
  let first = entry(2, vec![Element::unsigned(0x88, 2), Element::unsigned(0x88, 1)]);
  let tracks = Element::master(0x1654_AE6B, [first]);
  let report = probe_bytes(&document(vec![tracks.clone()])).unwrap();
  assert_eq!(value(details(&report).tracks()[0].flag_default()), Some((2, true)));
  let other = Element::master(0x1654_AE6B, [entry(2, vec![Element::unsigned(0x88, 0)])]).with_checksum();
  let report = probe_bytes(&document(vec![tracks, other])).unwrap();
  assert_eq!(value(details(&report).tracks()[0].flag_default()), Some((0, true)));
  assert_eq!(report.streams()[0].disposition().is_default(), Some(false));
  assert_eq!(report.completeness().discovery(), &DiscoveryStatus::Complete);
}

#[cfg(feature = "serde")]
mod reading {
  use super::super::form::{gives, gives_with, reads_with};
  use super::super::interpretations::{codec, track};
  use super::super::warnings::omitting;
  use super::*;
  use cc_media_probe::{Limits, Prober};
  use serde_json::{Value, json};

  fn written(version: u64, flags: Vec<Element>) -> Value {
    let bytes = sample("matroska", version, 17, flags);
    serde_json::to_value(probe_bytes(&bytes).unwrap()).unwrap()
  }

  fn with_encodings(fields: Vec<Element>, limited: bool) -> Value {
    let mut children = vec![
      Element::unsigned(0xD7, 2),
      Element::unsigned(0x73C5, 2),
      Element::unsigned(0x83, 2),
      Element::new(0x6D80, []),
    ];
    children.extend(fields);
    let tracks = Element::master(0x1654_AE6B, [Element::master(0xAE, children), entry(2, vec![])]);
    let bytes = document(vec![information_element(), tracks]);
    let limits = if limited {
      Limits::new().with_working_memory(30_000)
    } else {
      Limits::new()
    };
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
    assert_eq!(report.streams().len(), 2);
    assert!(!report.streams()[0].protection().unwrap().is_fully_examined());
    assert_eq!(details(&report).tracks()[0].codec_identifier(), None);
    serde_json::to_value(report).unwrap()
  }

  #[test]
  fn a_storage_refusal_did_not_cut_an_entry_before_a_later_track() {
    let report = with_encodings(vec![Element::new(0x86, vec![b'x'; 40_000])], true);
    assert_eq!(
      report["streams"][0]["header_status"]["reason"]["limit"],
      "working_memory"
    );
    assert!(!gives_with(&report, &[("/format_details/tracks/0/flag_lacing", None)]));
  }

  #[test]
  fn one_interpretation_must_explain_all_mandatory_flags_of_an_entry() {
    let report = with_encodings(vec![Element::new(0xEC, [0; 24])], false);
    assert_eq!(report["diagnostics"].as_array().unwrap().len(), 1);
    assert_eq!(report["diagnostics"][0]["code"], "matroska.missing_element");
    // Either an empty FlagEnabled before a cut or a long FlagLacing in a whole entry needs a warning.
    let mut changed = report;
    changed["format_details"]["tracks"][0]
      .as_object_mut()
      .unwrap()
      .remove("flag_lacing");
    assert!(!gives(&changed));
    assert!(gives(&omitting(&changed, 1, 0)));
    for fields in [vec![Element::new(0x9C, [0; 9])], vec![Element::new(0xB9, [])]] {
      assert!(gives(&with_encodings(fields, false)));
    }
  }

  #[test]
  fn a_new_kind_leaves_independent_dispositions_known() {
    let bytes = sample("matroska", 4, 33, vec![Element::unsigned(0x55AF, 1)]);
    let mut report = serde_json::to_value(probe_bytes(&bytes).unwrap()).unwrap();
    report["streams"][0]["kind"] = json!("future_kind");
    for member in ["commentary", "enabled"] {
      let path = format!("/streams/0/disposition/{member}");
      assert!(!gives_with(&report, &[(&path, Some(json!(false)))]));
    }
  }

  #[test]
  fn a_new_header_state_does_not_unsettle_protection() {
    let mut report = written(4, vec![Element::new(0xEC, [0; 24])]);
    report["streams"][0]["header_status"]["state"] = json!("future_state");
    assert!(!gives_with(
      &report,
      &[
        ("/format_details/tracks/0/flag_enabled", None),
        ("/streams/0/disposition/enabled", None),
      ]
    ));
  }

  #[test]
  fn newer_flags_have_room_for_their_identifiers_sizes_and_values() {
    for (flag, size) in [(Element::new(0x55AF, []), 3), (Element::unsigned(0x55AF, 1), 4)] {
      let report = written(3, vec![flag]);
      let place = report["diagnostics"][0]["offset"].as_u64().unwrap();
      for shift in 1..size {
        assert!(!gives_with(
          &report,
          &[("/diagnostics/0/offset", Some(json!(place + shift)))]
        ));
      }
    }
  }

  #[test]
  fn version_warnings_and_texts_bound_each_other() {
    let commentary = || Element::unsigned(0x55AF, 1);
    let text = || Element::new(0x25_8688, [0xff]);
    for flags in [
      vec![commentary(), Element::unsigned(0x55AB, 1)],
      vec![commentary(), text()],
      vec![text(), commentary()],
    ] {
      let report = written(3, flags);
      let place = report["diagnostics"][0]["offset"].as_u64().unwrap();
      for distance in 0..4 {
        assert!(!gives_with(
          &report,
          &[("/diagnostics/1/offset", Some(json!(place + distance)))]
        ));
      }
    }
  }

  #[test]
  fn both_warnings_of_a_newer_invalid_flag_stand_at_that_flag() {
    for (version, flag) in [(3, Element::unsigned(0x55AF, 2)), (1, Element::new(0xB9, [0; 9]))] {
      let report = written(version, vec![flag]);
      assert_eq!(report["diagnostics"][0]["code"], VERSION);
      assert_eq!(report["diagnostics"][1]["code"], INVALID);
      assert_eq!(report["diagnostics"][0]["offset"], report["diagnostics"][1]["offset"]);
      assert!(!gives_with(&report, &[("/diagnostics/0/offset", Some(json!(34)))]));
      for left_out in 0..2 {
        let mut changed = report.clone();
        changed["diagnostics"].as_array_mut().unwrap().remove(left_out);
        assert!(!gives(&changed));
        assert!(gives(&omitting(&changed, 1, 0)));
      }
    }
  }

  #[test]
  fn warnings_of_a_flag_cannot_be_assigned_to_another_stream() {
    let first = entry(17, vec![Element::unsigned(0x55AF, 2)]);
    let tracks = Element::master(0x1654_AE6B, [first, track(2, vec![codec()])]);
    let report = serde_json::to_value(probe_bytes(&document(vec![information_element(), tracks])).unwrap()).unwrap();
    assert!(gives(&report));
    assert_eq!(report["diagnostics"].as_array().unwrap().len(), 2);
    for (stream, indices) in [(0, vec![0, 1]), (1, vec![0]), (1, vec![1]), (1, vec![0, 1])] {
      let mut changed = report.clone();
      for index in indices {
        assert!(changed["diagnostics"][index].get("stream").is_none());
        changed["diagnostics"][index]["stream"] = json!(stream);
      }
      assert!(!gives(&changed));
    }
  }

  #[test]
  fn every_cut_of_mixed_flags_reads_back_with_partial_diagnostics() {
    let fields = vec![
      Element::new(0xB9, []),
      Element::new(0x55AF, []),
      Element::unsigned(0x55AE, u64::MAX),
      Element::new(0x25_8688, [0xFF]),
      Element::new(0x9C, [0; 9]),
      Element::unsigned(0x55AC, 1),
    ];
    for version in 1..=4 {
      let bytes = sample("matroska", version, 17, fields.clone());
      for kept in 0..=7 {
        let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
        for lost in 0..=36 {
          details(&prober.probe_bytes(&bytes[..bytes.len() - lost]).unwrap());
        }
      }
    }
  }

  #[test]
  fn a_newer_invalid_flag_requires_both_warnings_even_when_diagnostics_are_limited() {
    let bytes = sample("matroska", 1, 2, vec![Element::unsigned(0xB9, 2)]);
    for kept in 0..=2 {
      let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
      let report = prober.probe_bytes(&bytes).unwrap();
      assert_eq!(value(details(&report).tracks()[0].flag_enabled()), Some((2, true)));
      let mut written = serde_json::to_value(&report).unwrap();
      if kept == 2 {
        assert_eq!(written["diagnostics"][0]["code"], VERSION);
        assert_eq!(written["diagnostics"][1]["code"], INVALID);
        assert!(!gives_with(&written, &[("/diagnostics/0/offset", Some(json!(0)))]));
        written["diagnostics"].as_array_mut().unwrap().remove(0);
      } else {
        written = omitting(&written, 1 - kept, 0);
      }
      assert!(!gives(&written));
    }
  }

  #[test]
  fn the_disposition_agrees_with_the_flags_and_only_real_defaults_can_be_implicit() {
    let bytes = sample("matroska", 4, 17, vec![Element::unsigned(0x55AB, 1)]);
    let report = serde_json::to_value(probe_bytes(&bytes).unwrap()).unwrap();
    for (member, replacement) in [
      ("flag_forced", Some(json!({"value":"1","stored":false}))),
      ("flag_enabled", Some(json!({"value":"0","stored":false}))),
      ("flag_hearing_impaired", Some(json!({"value":"1","stored":false}))),
      ("flag_lacing", None),
    ] {
      let path = format!("/format_details/tracks/0/{member}");
      assert!(!gives_with(&report, &[(&path, replacement)]), "{member}");
    }
    let number = Some(json!({"value":1,"stored":true}));
    assert!(!reads_with(
      &report,
      &[("/format_details/tracks/0/flag_commentary", number)]
    ));
    for member in ["enabled", "forced", "hearing_impaired", "default"] {
      let path = format!("/streams/0/disposition/{member}");
      assert!(!gives_with(&report, &[(&path, None)]), "{member}");
    }
    let report = serde_json::to_value(probe_bytes(&damaged()).unwrap()).unwrap();
    assert_eq!(
      report["format_details"]["tracks"][0]["flag_commentary"]["value"],
      json!(u64::MAX.to_string())
    );
    assert!(!gives_with(
      &report,
      &[("/streams/0/disposition/default", Some(json!(true)))]
    ));
    assert!(!gives_with(
      &report,
      &[
        ("/completeness/discovery", Some(json!("complete"))),
        ("/completeness/reasons", Some(json!([]))),
        ("/completeness/record/first_reasons", Some(json!([]))),
      ]
    ));
  }

  #[test]
  fn each_flag_fault_needs_a_warning_or_an_omission_even_for_an_impossible_length() {
    let bytes = damaged();
    for kept in 0..=4 {
      let prober = Prober::new().with_limits(Limits::new().with_diagnostics(kept));
      let mut report = serde_json::to_value(prober.probe_bytes(&bytes).unwrap()).unwrap();
      assert!(gives(&report));
      let omitted = &mut report["completeness"]["record"]["omitted_diagnostics"];
      assert_eq!(*omitted, json!((4 - kept).to_string()));
      if kept == 4 {
        report["diagnostics"].as_array_mut().unwrap().pop();
      } else {
        report = omitting(&report, 3 - kept, 0);
      }
      assert!(!gives(&report));
    }
  }
}
