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

//! Inventory, segment and identity cases for RFC 9559 sections 5.1 and 23.2.

use cc_media_probe::completeness::{DiscoveryStatus, Part, ReasonKind};
use cc_media_probe::details::{FormatDetails, MatroskaDetails};
use cc_media_probe::{Codec, ErrorKind, Format, Limits, MediaReport, Prober, StreamKind, probe_bytes, probe_stream};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

pub(super) fn header(document: &str) -> Vec<u8> {
  Element::master(0x1A45_DFA3, [Element::new(0x4282, document.as_bytes())])
    .build()
    .unwrap()
}

pub(super) fn information_element() -> Element {
  Element::master(
    0x1549_A966,
    [
      Element::new(0x7BA9, b"One"),
      Element::new(0x4D80, b"Mux"),
      Element::new(0x5741, b"Write"),
      Element::new(0x4489, 1250.5_f64.to_be_bytes()),
      Element::new(0x4461, (-1_i64).to_be_bytes()),
    ],
  )
}

pub(super) fn tracks(codec: &str) -> Element {
  Element::master(
    0x1654_AE6B,
    [Element::master(
      0xAE,
      [
        Element::unsigned(0xD7, 1),
        Element::unsigned(0x73C5, 23),
        Element::unsigned(0x83, 2),
        Element::new(0x86, codec.as_bytes()),
      ],
    )],
  )
}

pub(super) fn document(elements: Vec<Element>) -> Vec<u8> {
  let segment = Element::master(0x1853_8067, elements).with_unknown_size(1);
  [header("matroska"), segment.build().unwrap()].concat()
}

pub(super) fn details(report: &MediaReport) -> &MatroskaDetails {
  #[cfg(feature = "serde")]
  {
    let written = serde_json::to_string(report).unwrap();
    let read = serde_json::from_str::<MediaReport>(&written).unwrap_or_else(|error| panic!("{error} {written}"));
    assert_eq!(report, &read);
  }
  match report.format_details().unwrap() {
    FormatDetails::Matroska(segment) | FormatDetails::WebM(segment) => segment,
    other => panic!("{other:?}"),
  }
}

pub(super) fn has(report: &MediaReport, part: &Part, reason: &ReasonKind) -> bool {
  report
    .completeness()
    .reasons()
    .iter()
    .any(|entry| entry.part() == part && entry.reason().kind() == reason)
}

#[test]
fn segment_and_stream_identities_are_public() {
  let segment = Element::master(0x1853_8067, [information_element(), tracks("A_OPUS")])
    .build()
    .unwrap();
  for (name, format) in [("webm", Format::WebM), ("matroska", Format::Matroska)] {
    let bytes = [header(name), segment.clone()].concat();
    let report = probe_bytes(&bytes).unwrap();
    assert_eq!(report.format(), &format);
    assert_eq!(report.format_details().unwrap().as_str(), name);
    let segment = details(&report);
    assert_eq!(segment.document_type(), name);
    assert_eq!(segment.title(), Some("One"));
    assert_eq!(segment.date_utc(), Some(-1));
    assert_eq!(report.duration().unwrap().as_rational().to_f64(), 1.2505);
    assert!(report.bit_rate().is_some());
    assert_eq!(segment.track(0).unwrap().track_number(), Some(1));
    let stream = report.stream(0).unwrap();
    assert_eq!(stream.kind(), &StreamKind::Audio);
    assert_eq!(stream.unique_identifier().unwrap().as_str(), "23");
    assert_eq!(stream.codec().codec(), Some(&Codec::Opus));
    assert!(has(&report, &Part::Headers, &ReasonKind::UnsupportedStructure));
  }
}

#[test]
fn the_entire_tracks_header_and_no_more_reaches_the_inventory() {
  let bytes = document(vec![information_element(), tracks("A_TEST")]);
  let body = bytes.len() - tracks("A_TEST").build().unwrap().len() + 5;
  for cut in body - 4..body {
    let error = probe_bytes(&bytes[..cut]).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::NoStreamInventory);
    #[cfg(feature = "serde")]
    {
      let text = serde_json::to_string(&error.to_record()).unwrap();
      serde_json::from_str::<cc_media_probe::error::ErrorRecord>(&text)
        .unwrap_or_else(|error| panic!("{error} {text}"));
    }
  }
  for cut in body..bytes.len() {
    let report = probe_bytes(&bytes[..cut]).unwrap();
    assert!(has(&report, &Part::Discovery, &ReasonKind::TruncatedInput));
    assert_eq!(report.streams().len(), usize::from(cut >= body + 2));
    assert_eq!(details(&report).tracks().len(), report.streams().len());
  }
}

#[test]
fn unknown_segment_and_cluster_end_at_confirmed_eof() {
  let cluster = Element::master(0x1F43_B675, [Element::unsigned(0xE7, 0)]).with_unknown_size(1);
  let bytes = document(vec![information_element(), tracks("A_TEST"), cluster]);
  for report in [probe_bytes(&bytes).unwrap(), probe_stream(bytes.as_slice()).unwrap()] {
    assert_eq!(report.completeness().discovery(), &DiscoveryStatus::Complete);
    assert_eq!(report.size(), Some(bytes.len() as u64));
    assert!(report.bit_rate().is_some());
    details(&report);
  }
}

#[test]
fn repeated_segments_and_independent_documents_differ() {
  let first = document(vec![information_element(), tracks("A_TEST")]);
  for independent in [true, false] {
    for unknown in [true, false] {
      let mut bytes = first.clone();
      if independent {
        bytes.extend(header("webm"));
      }
      let segment = Element::master(0x1853_8067, [tracks("A_OPUS")]);
      let next = if unknown { segment.with_unknown_size(1) } else { segment };
      bytes.extend(next.build().unwrap());
      let report = probe_bytes(&bytes).unwrap();
      assert!(has(&report, &Part::Discovery, &ReasonKind::FurtherSegmentsNotExamined));
      let later = details(&report).further_segments();
      assert_eq!(later.len(), usize::from(independent));
      if independent {
        assert_eq!(later[0].position().offset(), first.len() as u64);
      } else {
        assert_ne!(report.diagnostics(), []);
      }
    }
  }
}

#[test]
fn a_limit_on_bytes_of_known_length_does_not_obscure_the_end() {
  let bytes = document(vec![
    information_element(),
    tracks("A_TEST"),
    Element::new(0x1254_C367, []),
  ]);
  let whole = probe_bytes(&bytes).unwrap();
  let limits = Limits::new().with_work_units(whole.usage().work_units() - 1);
  let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
  assert!(has(&report, &Part::Discovery, &ReasonKind::LimitExhausted));
  assert!(!has(&report, &Part::Discovery, &ReasonKind::EndOfInputNotObserved));
  assert!(has(&whole, &Part::Tags, &ReasonKind::UnsupportedStructure));
}

#[test]
fn an_oversized_encoding_is_accepted_but_an_invalid_extent_is_not() {
  let header = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x42F3, 1)],
  )
  .build()
  .unwrap();
  let tracks = tracks("A_TEST").with_size_length(2);
  let segment = Element::master(0x1853_8067, [tracks.clone()]).build().unwrap();
  let body = header.len() + segment.len() - tracks.build().unwrap().len() + 6;
  let bytes = [header.clone(), segment].concat();
  let cut = probe_bytes(&bytes[..body]).unwrap();
  assert_eq!(cut.streams(), []);
  assert!(has(&cut, &Part::Discovery, &ReasonKind::TruncatedInput));
  assert!(
    cut
      .diagnostics()
      .iter()
      .any(|entry| entry.code().as_str() == "matroska.long_size")
  );
  for bad in [tracks.clone().with_unknown_size(1), tracks.with_size(1000)] {
    let bad = Element::master(0x1853_8067, [bad]).build().unwrap();
    let error = probe_bytes(&[header.clone(), bad].concat()).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::NoStreamInventory);
  }
  let empty = document(vec![Element::master(0x1654_AE6B, [])]);
  let report = probe_bytes(&empty).unwrap();
  assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
  assert_ne!(report.diagnostics(), []);
}

pub(super) fn seek(position: u64) -> Element {
  Element::master(
    0x114D_9B74,
    [Element::master(
      0x4DBB,
      [
        Element::new(0x53AB, 0x1654_AE6B_u32.to_be_bytes()),
        Element::unsigned(0x53AC, position),
      ],
    )],
  )
}

#[test]
fn recovery_needs_damage_a_matching_target_and_no_payload_overlap() {
  let size = seek(1).build().unwrap().len() as u64;
  let real = tracks("A_TEST").build().unwrap();
  let mut damaged = document(vec![seek(size + 1)]);
  damaged.push(0);
  damaged.extend_from_slice(&real);
  let report = probe_bytes(&damaged).unwrap();
  assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_TEST"));
  assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
  assert!(
    report
      .diagnostics()
      .iter()
      .any(|entry| entry.code().as_str() == "matroska.seek_recovery")
  );
  let mut wrong = document(vec![seek(size + 1)]);
  wrong.push(0);
  wrong.extend(information_element().build().unwrap());
  let mut overlap = document(vec![seek(size + 5), Element::new(0x1F43_B675, real)]);
  overlap.push(0);
  for bytes in [&wrong, &overlap] {
    assert_eq!(probe_bytes(bytes).unwrap_err().kind(), &ErrorKind::NoStreamInventory);
  }
  let enumerated = document(vec![seek(size + 1), tracks("A_OPUS")]);
  let report = probe_bytes(&enumerated).unwrap();
  assert!(
    report
      .diagnostics()
      .iter()
      .any(|entry| entry.code().as_str() == "matroska.seek_head_disagrees")
  );
  assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_OPUS"));
}

#[test]
fn only_a_matching_checksum_can_replace_a_copy() {
  let first = tracks("A_FIRST");
  for checked in [true, false] {
    let next = tracks("A_SECOND");
    let next = if checked { next.with_checksum() } else { next };
    let bytes = document(vec![information_element(), first.clone(), next]);
    let report = probe_bytes(&bytes).unwrap();
    assert_eq!(report.streams().len(), 1);
    let codec = if checked { "A_SECOND" } else { "A_FIRST" };
    assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some(codec));
  }
}

#[test]
fn links_and_families_stay_in_the_first_segment() {
  let information = Element::master(
    0x1549_A966,
    [
      Element::new(0x73A4, [1; 16]),
      Element::new(0x4444, [2; 16]),
      Element::new(0x003C_B923, [3; 16]),
      Element::new(0x003C_83AB, b"before"),
      Element::new(0x003E_B923, [4; 16]),
      Element::new(0x003E_83BB, b"after"),
      Element::unsigned(0x002A_D7B1, 2000),
    ],
  );
  let bytes = document(vec![information, tracks("A_TEST")]);
  let report = probe_bytes(&bytes).unwrap();
  assert_eq!(report.external_references().len(), 2);
  let segment = details(&report);
  assert_eq!(segment.segment_families().len(), 1);
  assert_eq!(segment.previous_segment().unwrap().filename(), Some("before"));
  assert_eq!(segment.next_segment().unwrap().filename(), Some("after"));
  assert_eq!(*segment.timestamp_scale().unwrap().value(), 2000);
}

#[test]
fn deferred_work_is_scoped_to_the_requested_sections() {
  use cc_media_probe::completeness::SectionStatus;
  use cc_media_probe::model::SectionRequest;
  let bytes = document(vec![
    information_element(),
    tracks("A_TEST"),
    Element::new(0x1254_C367, []),
    Element::new(0x1043_A770, []),
    Element::new(0x1941_A469, []),
  ]);
  let report = Prober::new()
    .with_tags(SectionRequest::Skip)
    .probe_bytes(&bytes)
    .unwrap();
  assert_eq!(report.completeness().tags(), &SectionStatus::NotRequested);
  assert!(!has(&report, &Part::Tags, &ReasonKind::UnsupportedStructure));
  for part in [Part::Chapters, Part::Attachments] {
    assert!(has(&report, &part, &ReasonKind::UnsupportedStructure));
  }
  details(&report);
}

#[test]
fn timing_preserves_large_values_and_rounds_once_to_nanoseconds() {
  for ticks in [0.5, 1.5, f64::MAX] {
    let information = Element::master(
      0x1549_A966,
      [
        Element::unsigned(0x002A_D7B1, 1),
        Element::new(0x4489, ticks.to_be_bytes()),
      ],
    );
    let bytes = document(vec![information, tracks("A_TEST")]);
    let report = probe_bytes(&bytes).unwrap();
    details(&report);
    if ticks.to_bits() == f64::MAX.to_bits() {
      assert_eq!(report.duration(), None);
      assert_eq!(report.bit_rate(), None);
      assert_eq!(report.format_details().unwrap().exact_values().len(), 2);
    } else {
      assert_eq!(
        report.duration().unwrap().as_rational(),
        cc_media_probe::Rational::new(if ticks < 1.0 { 1 } else { 2 }, 1_000_000_000).unwrap()
      );
    }
  }
}

#[test]
fn refusing_a_declaration_or_a_nested_master_preserves_the_inventory() {
  let bytes = document(vec![information_element(), tracks("A_TEST")]);
  for limits in [
    Limits::new().with_streams(0),
    Limits::new().with_nesting_depth(2),
    Limits::new().with_retained_data(0),
  ] {
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
    assert_eq!(report.completeness().discovery(), &DiscoveryStatus::Incomplete);
    details(&report);
  }
}

#[cfg(feature = "serde")]
#[test]
fn the_shared_payload_rejects_conflicting_kinds_and_streams() {
  let bytes = document(vec![information_element(), tracks("A_TEST")]);
  let report = probe_bytes(&bytes).unwrap();
  let segment = details(&report);
  let serialized = serde_json::to_value(segment).unwrap();
  assert_eq!(
    serde_json::from_value::<MatroskaDetails>(serialized.clone()).unwrap(),
    *segment
  );
  for field in ["kind", "document_type"] {
    let mut conflicting = serialized.clone();
    conflicting[field] = serde_json::json!("webm");
    assert!(serde_json::from_value::<FormatDetails>(conflicting).is_err());
  }
  let mut changed = serde_json::to_value(&report).unwrap();
  changed["format_details"]["tracks"][0]["track_number"] = serde_json::json!("2");
  assert!(serde_json::from_value::<MediaReport>(changed).is_err());
}

#[test]
fn all_cuts_and_small_work_limits_round_trip() {
  let bytes = document(vec![
    information_element().with_checksum(),
    tracks("A_OPUS").with_checksum(),
  ]);
  let whole = probe_bytes(&bytes).unwrap();
  for budget in 0..=whole.usage().work_units() {
    let result = Prober::new()
      .with_limits(Limits::new().with_work_units(budget))
      .probe_bytes(&bytes);
    if let Ok(report) = result {
      details(&report);
    }
  }
  for cut in 0..=bytes.len() {
    match probe_bytes(&bytes[..cut]) {
      Ok(report) => {
        details(&report);
      }
      Err(error) => {
        #[cfg(feature = "serde")]
        {
          let text = serde_json::to_string(&error.to_record()).unwrap();
          serde_json::from_str::<cc_media_probe::error::ErrorRecord>(&text)
            .unwrap_or_else(|cause| panic!("{cause} {text}"));
        }
        assert!(error.partial_report().is_none());
      }
    }
  }
}

#[test]
fn webm_keeps_identity_but_warns_on_profile_deviations() {
  let segment = Element::master(
    0x1853_8067,
    [
      Element::master(0x1549_A966, [Element::new(0x73A4, [1; 16])]),
      tracks("A_FLAC"),
    ],
  )
  .build()
  .unwrap();
  let bytes = [header("webm"), segment].concat();
  let report = probe_bytes(&bytes).unwrap();
  let segment = details(&report);
  assert_eq!(segment.segment_unique_identifier(), None);
  assert_eq!(segment.track(0).unwrap().codec_identifier(), Some("A_FLAC"));
  let warnings = report
    .diagnostics()
    .iter()
    .filter(|entry| entry.code().as_str() == "matroska.webm_profile");
  assert_eq!(warnings.count(), 2);
}

#[test]
fn misplaced_tracks_and_malformed_sizes_do_not_reach_the_inventory() {
  let wrong_parent = Element::master(0x1549_A966, [tracks("A_TEST")]);
  let mut malformed = document(Vec::new());
  malformed.extend([0x16, 0x54, 0xAE, 0x6B, 0]);
  for bytes in [document(vec![wrong_parent]), malformed] {
    assert_eq!(probe_bytes(&bytes).unwrap_err().kind(), &ErrorKind::NoStreamInventory);
  }
}

#[test]
fn damaged_enumeration_cannot_replace_tracks_already_seen() {
  let kept = tracks("A_FIRST");
  let position = (seek(1).build().unwrap().len() + kept.build().unwrap().len() + 1) as u64;
  let mut bytes = document(vec![seek(position), kept]);
  bytes.push(0);
  bytes.extend(tracks("A_STALE").build().unwrap());
  let report = probe_bytes(&bytes).unwrap();
  assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_FIRST"));
  assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
}

#[test]
fn damaged_codec_identifiers_are_decoded_once() {
  let mut bytes = document(vec![information_element(), tracks("A_TEST")]);
  *bytes.last_mut().unwrap() = 0xff;
  let report = probe_bytes(&bytes).unwrap();
  let decoded = "A_TES\u{fffd}";
  assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some(decoded));
  let codec = report.streams()[0].codec();
  assert_eq!(codec.codec(), Some(&Codec::Unknown));
  assert_eq!(codec.raw_identifiers()[0].value(), decoded);
  assert_eq!(
    details(&report).track(0).unwrap().codec_identifier_data(),
    Some(&b"A_TES\xff"[..])
  );
  assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
}

#[test]
fn an_overrunning_cluster_cannot_supply_an_indexed_track_inventory() {
  let payload = tracks("A_STALE").build().unwrap();
  let length = payload.len() as u64;
  let cluster = Element::new(0x1F43_B675, payload).with_size(length + 1);
  let position = seek(0).build().unwrap().len() as u64 + 5;
  let segment = Element::master(0x1853_8067, [seek(position), cluster]);
  let bytes = [header("matroska"), segment.build().unwrap()].concat();
  assert_eq!(probe_bytes(&bytes).unwrap_err().kind(), &ErrorKind::NoStreamInventory);
}
