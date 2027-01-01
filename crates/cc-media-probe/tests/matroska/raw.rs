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

//! Values that the specification forbids: the details of a report keep each as the file stores it, no field of the
//! common model takes it, and a warning names it (plan Phase 5, task 1; RFC 9559 sections 5.1.2 and 5.1.4.1; RFC 8794
//! sections 7.4 and 11.2.7).

use super::cases::{details, document, has, information_element, tracks};
use cc_media_probe::completeness::{Part, ReasonKind, TimingStatus};
use cc_media_probe::details::{FormatDetails, LinkedSegment, MatroskaDetails, StoredValue};
use cc_media_probe::model::Identifier;
use cc_media_probe::{Limits, MediaReport, Prober, StreamKind, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

/// An identifier of a segment without a bit set.
const NO_SEGMENT: &str = "00000000000000000000000000000000";

/// The four identities of a `TrackEntry`, each with its bytes.
const IDENTITIES: [(u32, &[u8]); 4] = [(0xD7, &[7]), (0x73C5, &[23]), (0x83, &[2]), (0x86, b"A_OPUS")];

/// A `Tracks` of one entry, whose identity `changed` stores `data`.
pub(super) fn track_with(changed: u32, data: &[u8]) -> Element {
  let fields = IDENTITIES.map(|(identifier, own)| {
    let stored = if identifier == changed { data } else { own };
    Element::new(identifier, stored)
  });
  Element::master(0x1654_AE6B, [Element::master(0xAE, fields)])
}

/// A document of known size whose header and whose segment have padding, so that a test can give its report more than the
/// file holds.
#[cfg(feature = "serde")]
pub(super) fn padded(mut elements: Vec<Element>) -> Vec<u8> {
  let padding = || Element::new(0xEC, [0; 80]);
  elements.push(padding());
  let header = Element::master(0x1A45_DFA3, [Element::new(0x4282, b"matroska"), padding()]);
  let segment = Element::master(0x1853_8067, elements);
  [header.build().unwrap(), segment.build().unwrap()].concat()
}

/// An `Info` with the fields that it must have, and with `more`.
pub(super) fn information_with(more: Vec<Element>) -> Element {
  let mut fields = vec![Element::new(0x4D80, b"Mux"), Element::new(0x5741, b"Write")];
  fields.extend(more);
  Element::master(0x1549_A966, fields)
}

fn warns(report: &MediaReport) -> bool {
  let mut codes = report.diagnostics().iter().map(|entry| entry.code().as_str());
  codes.any(|code| code == "matroska.invalid_value")
}

/// Whether discovery has damage of the only stream.
fn is_damaged(report: &MediaReport) -> bool {
  report.completeness().reasons().iter().any(|entry| {
    entry.part() == &Part::Discovery
      && entry.stream() == Some(0)
      && entry.reason().kind() == &ReasonKind::DamagedStructure
  })
}

#[test]
fn an_identity_of_0_stands_in_the_details_alone() {
  // Stored as a byte, as more of them, and as an element without data, which holds 0 (RFC 8794 section 6.1).
  for data in [&[0][..], &[0, 0, 0], &[]] {
    for changed in [0xD7, 0x73C5, 0x83] {
      let report = probe_bytes(&document(vec![information_element(), track_with(changed, data)])).unwrap();
      let (track, stream) = (details(&report).track(0).unwrap(), report.stream(0).unwrap());
      let unique = track.track_unique_identifier().map(Identifier::as_str);
      let stored = (track.track_number(), unique, track.track_type());
      let native = stream.native_identifier().map(Identifier::as_str);
      let normalized = (native, stream.unique_identifier().map(Identifier::as_str));
      let expected = match changed {
        0xD7 => ((Some(0), Some("23"), Some(2)), (None, Some("23"))),
        0x73C5 => ((Some(7), Some("0"), Some(2)), (Some("7"), None)),
        _ => ((Some(7), Some("23"), Some(0)), (Some("7"), Some("23"))),
      };
      assert_eq!((stored, normalized), expected, "{changed:x} {data:?}");
      // Without a type that a track can have, the codec gives the kind.
      assert_eq!(stream.kind(), &StreamKind::Audio);
      assert!(warns(&report) && is_damaged(&report));
    }
  }
}

#[test]
fn a_number_whose_length_no_number_has_is_not_kept() {
  let bytes = document(vec![information_element(), track_with(0xD7, &[0; 9])]);
  let report = probe_bytes(&bytes).unwrap();
  assert_eq!(details(&report).track(0).unwrap().track_number(), None);
  assert!(warns(&report) && is_damaged(&report));
}

#[test]
fn a_type_gives_its_kind_and_stays_as_stored() {
  for (stored, kind) in [
    (1, StreamKind::Video),
    (2, StreamKind::Audio),
    (17, StreamKind::Subtitle),
    (18, StreamKind::Buttons),
    (33, StreamKind::Data),
    (99, StreamKind::Unknown),
  ] {
    let bytes = document(vec![information_element(), track_with(0x83, &[stored])]);
    let report = probe_bytes(&bytes).unwrap();
    assert_eq!(details(&report).track(0).unwrap().track_type(), Some(u64::from(stored)));
    assert_eq!(report.stream(0).unwrap().kind(), &kind);
    assert!(!warns(&report));
  }
}

#[test]
fn a_scale_of_0_gives_no_time() {
  let information = information_with(vec![
    Element::new(0x002A_D7B1, [0]),
    Element::new(0x4489, 1250.5_f64.to_be_bytes()),
  ]);
  let report = probe_bytes(&document(vec![information, tracks("A_TEST")])).unwrap();
  let segment = details(&report);
  let scale = segment.timestamp_scale().unwrap();
  assert_eq!((*scale.value(), scale.is_stored()), (0, true));
  assert!(segment.stored_duration().is_some());
  assert_eq!((report.duration(), report.bit_rate()), (None, None));
  assert_eq!(report.completeness().timing(), &TimingStatus::CutShort);
  assert!(has(&report, &Part::Timing, &ReasonKind::DamagedStructure) && warns(&report));
}

#[test]
fn a_version_of_0_is_the_one_that_the_header_stores() {
  let stored = |segment: &MatroskaDetails| {
    let version = |field: Option<&StoredValue<u64>>| field.map(|field| (*field.value(), field.is_stored()));
    (
      version(segment.document_type_version()),
      version(segment.document_type_read_version()),
    )
  };
  for (changed, expected) in [
    (0x4287, (Some((0, true)), Some((1, false)))),
    (0x4285, (Some((1, false)), Some((0, true)))),
  ] {
    let fields = [Element::new(0x4282, b"matroska"), Element::new(changed, [0])];
    let header = Element::master(0x1A45_DFA3, fields).build().unwrap();
    let segment = Element::master(0x1853_8067, [information_element(), tracks("A_TEST")]);
    let bytes = [header, segment.build().unwrap()].concat();
    let report = probe_bytes(&bytes).unwrap();
    assert_eq!(stored(details(&report)), expected);
    assert!(warns(&report));
    // The observations of an error have it too.
    let error = probe_bytes(&bytes[..60]).unwrap_err();
    let observed = error.observations().unwrap();
    let Some(FormatDetails::Matroska(segment)) = observed.format_details() else {
      panic!("{observed:?}");
    };
    assert_eq!(stored(segment), expected);
  }
}

#[test]
fn an_identifier_without_a_bit_names_no_segment() {
  let information = information_with(vec![
    Element::new(0x73A4, [0; 16]),
    Element::new(0x003C_B923, [0; 16]),
    Element::new(0x003E_B923, [0; 16]),
    Element::new(0x003E_83BB, b"after"),
  ]);
  let report = probe_bytes(&document(vec![information, tracks("A_TEST")])).unwrap();
  let segment = details(&report);
  let text = |link: Option<&LinkedSegment>| {
    let identifier = link.and_then(LinkedSegment::unique_identifier);
    identifier.map(|identifier| identifier.as_str().to_owned())
  };
  assert_eq!(
    segment.segment_unique_identifier().map(Identifier::as_str),
    Some(NO_SEGMENT)
  );
  for link in [segment.previous_segment(), segment.next_segment()] {
    assert_eq!(text(link).as_deref(), Some(NO_SEGMENT));
  }
  // The filename alone names a segment, so that link has a reference and the other one none.
  let [reference] = report.external_references() else {
    panic!("{:?}", report.external_references());
  };
  assert_eq!((reference.identifier(), reference.location()), (None, Some("after")));
  assert!(warns(&report));
  assert_eq!(report.completeness().record().omitted_references(), 0);
}

#[test]
fn a_damaged_codec_identifier_keeps_its_bytes() {
  for (stored, text, bytes) in [
    (&b"A_OP\xffS"[..], "A_OP\u{fffd}S", Some(&b"A_OP\xffS"[..])),
    (b"A_\xc3\xa9\x07", "A_\u{fffd}\u{fffd}\u{fffd}", Some(b"A_\xc3\xa9\x07")),
    (b"A_\x01\0\xff", "A_\u{fffd}", Some(b"A_\x01")),
    (b"A_OPUS\0\xff", "A_OPUS", None),
    (b"A_OPUS", "A_OPUS", None),
  ] {
    let report = probe_bytes(&document(vec![information_element(), track_with(0x86, stored)])).unwrap();
    let track = details(&report).track(0).unwrap();
    assert_eq!(
      (track.codec_identifier(), track.codec_identifier_data()),
      (Some(text), bytes)
    );
    assert_eq!(
      (warns(&report), is_damaged(&report)),
      (bytes.is_some(), bytes.is_some())
    );
  }
}

/// Whatever the storage refuses, the text of a damaged `CodecID` never stands without its bytes, and each value that is
/// kept is the stored one.
#[test]
fn a_refused_value_is_absent_and_never_changed() {
  let information = information_with(vec![Element::new(0x73A4, [0; 16]), Element::new(0x003C_B923, [0; 16])]);
  let fields = [(0xD7, &[0][..]), (0x73C5, &[0]), (0x83, &[0]), (0x86, b"A_OP\xffS")];
  let fields = fields.map(|(identifier, data)| Element::new(identifier, data));
  let bytes = document(vec![
    information,
    Element::master(0x1654_AE6B, [Element::master(0xAE, fields)]),
  ]);
  let whole = probe_bytes(&bytes).unwrap();
  let used = whole.usage().retained_data();
  assert_eq!(probe_with(&bytes, Limits::new().with_retained_data(used)), whole);
  for limits in (0..used)
    .map(|limit| Limits::new().with_retained_data(limit))
    .chain((0..whole.usage().peak_working_memory()).map(|limit| Limits::new().with_working_memory(limit)))
  {
    let Ok(report) = Prober::new().with_limits(limits).probe_bytes(&bytes) else {
      continue;
    };
    for track in details(&report).tracks() {
      assert!([None, Some(0)].contains(&track.track_number()));
      assert_eq!(
        track.codec_identifier().is_some(),
        track.codec_identifier_data().is_some()
      );
    }
    assert_eq!(report.external_references(), []);
  }
}

fn probe_with(bytes: &[u8], limits: Limits) -> MediaReport {
  Prober::new().with_limits(limits).probe_bytes(bytes).unwrap()
}

#[cfg(feature = "serde")]
mod reading {
  use super::super::form::{gives_with, reads, reads_with};
  use super::{Element, NO_SEGMENT, document, information_element, information_with, padded, track_with, tracks};
  use cc_media_probe::{Limits, Prober, probe_bytes};
  use serde_json::{Value, json};

  fn written(elements: Vec<Element>) -> Value {
    serde_json::to_value(probe_bytes(&document(elements)).unwrap()).unwrap()
  }

  /// `report` without its diagnostics, which it does not count as omitted.
  fn silent(report: &Value) -> bool {
    gives_with(report, &[("/diagnostics", Some(json!([])))])
  }

  /// `report` without the reasons that name `kind`.
  fn without(report: &Value, kind: &str) -> Value {
    let mut changed = report.clone();
    for list in ["/completeness/reasons", "/completeness/record/first_reasons"] {
      let list = changed.pointer_mut(list).unwrap().as_array_mut().unwrap();
      list.retain(|reason| reason["reason"]["kind"] != json!(kind));
    }
    changed
  }

  #[test]
  fn a_forbidden_identity_has_its_damage_and_its_warning() {
    for (changed, member, own) in [
      (0xD7, "track_number", Some("/streams/0/native_identifier")),
      (0x73C5, "track_unique_identifier", Some("/streams/0/unique_identifier")),
      (0x83, "track_type", None),
    ] {
      let report = written(vec![information_element(), track_with(changed, &[0])]);
      let path = format!("/format_details/tracks/0/{member}");
      assert_eq!(report.pointer(&path), Some(&json!("0")));
      assert!(!silent(&report), "{member}");
      // Nothing else tells of the damage.
      assert!(!reads(&without(&report, "damaged_structure")), "{member}");
      if let Some(own) = own {
        assert!(!reads_with(&report, &[(own, Some(json!("0")))]), "{member}");
        assert!(!reads_with(&report, &[(&path, Some(json!("5")))]), "{member}");
      }
      for value in ["00", "-1", "", "18446744073709551616"] {
        assert!(!reads_with(&report, &[(&path, Some(json!(value)))]), "{member} {value}");
      }
      // The reason of the damage is that of the missing identity, so a probe gives either form, where the segment has the bytes of
      // a number that is none.
      assert!(!gives_with(&report, &[(&path, None)]), "{member}");
      let bytes = padded(vec![information_element(), track_with(changed, &[0])]);
      let report = serde_json::to_value(probe_bytes(&bytes).unwrap()).unwrap();
      assert!(gives_with(&report, &[(&path, None)]), "{member}");
    }
  }

  #[test]
  fn a_kind_is_that_of_the_type_or_of_the_codec() {
    let kind = "/streams/0/kind";
    for (stored, other) in [(1, "audio"), (2, "video"), (17, "data"), (0, "video")] {
      let report = written(vec![information_element(), track_with(0x83, &[stored])]);
      assert!(!reads_with(&report, &[(kind, Some(json!(other)))]), "{stored}");
      assert!(!gives_with(
        &report,
        &[("/format_details/tracks/0/track_type", Some(json!("18")))]
      ));
    }
  }

  #[test]
  fn a_forbidden_time_cuts_the_timing_short() {
    let scale = vec![Element::new(0x002A_D7B1, [0])];
    let duration = vec![Element::new(0x4489, f64::NAN.to_be_bytes())];
    for more in [scale, duration] {
      let report = written(vec![information_with(more), tracks("A_TEST")]);
      assert_eq!(report["completeness"]["timing"], json!("cut_short"));
      assert!(!silent(&report));
      assert!(!reads(&without(&report, "damaged_structure")));
      let timing = |status: &str| reads_with(&report, &[("/completeness/timing", Some(json!(status)))]);
      assert!(!timing("established") && !timing("not_available_by_design"));
    }
    let report = written(vec![information_element(), tracks("A_TEST")]);
    for stored in [
      json!({"value": "0", "stored": true}),
      json!({"value": "0", "stored": false}),
    ] {
      assert!(!gives_with(
        &report,
        &[("/format_details/timestamp_scale", Some(stored))]
      ));
    }
  }

  /// A warning of its own, or one of those that the report counts as omitted.
  #[test]
  fn a_forbidden_version_or_segment_has_its_warning() {
    let bytes = padded(vec![information_element(), tracks("A_TEST"), Element::new(0x4DBB, [])]);
    let report = serde_json::to_value(probe_bytes(&bytes).unwrap()).unwrap();
    let prober = Prober::new().with_limits(Limits::new().with_diagnostics(0));
    let omitting = serde_json::to_value(prober.probe_bytes(&bytes).unwrap()).unwrap();
    assert_eq!(omitting["completeness"]["record"]["omitted_diagnostics"], json!("1"));
    for (member, value) in [
      ("document_type_version", json!({"value": "0", "stored": true})),
      ("document_type_read_version", json!({"value": "0", "stored": true})),
      ("segment_unique_identifier", json!(NO_SEGMENT)),
      ("previous_segment", json!({"unique_identifier": NO_SEGMENT})),
    ] {
      let path = format!("/format_details/{member}");
      let forbidden = [(path.as_str(), Some(value))];
      assert!(!gives_with(&report, &forbidden), "{member}");
      assert!(gives_with(&omitting, &forbidden), "{member}");
    }
  }

  #[test]
  fn the_bytes_of_a_codec_identifier_give_its_text() {
    let report = written(vec![information_element(), track_with(0x86, b"A_OP\xffS")]);
    let data = "/format_details/tracks/0/codec_identifier_data";
    assert_eq!(report.pointer(data), Some(&json!("415f4f50ff53")));
    assert!(!silent(&report));
    assert!(!reads(&without(&report, "damaged_structure")));
    for value in [
      None,
      Some("415f4f505553"),
      Some("415f4f50ff54"),
      Some("415f4f50ff"),
      Some("415f4f50ff5300"),
      Some("415F4F50FF53"),
      Some(""),
    ] {
      assert!(
        !reads_with(&report, &[(data, value.map(|value| json!(value)))]),
        "{value:?}"
      );
    }
    // Any other byte outside printable ASCII gives the same text.
    assert!(gives_with(&report, &[(data, Some(json!("415f4f500a53")))]));
    let sound = written(vec![information_element(), track_with(0x86, b"A_OPUS")]);
    assert!(!reads_with(&sound, &[(data, Some(json!("415f4f505553")))]));
  }
}
