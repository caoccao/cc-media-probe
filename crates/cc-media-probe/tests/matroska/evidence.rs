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

//! Boundaries of the evidence for recovery, declaration, timing and retention (RFC 9559 sections 5.1 and 6.3).

use super::cases::{details, document, has, information_element, seek, tracks};
use cc_media_probe::completeness::{HeadersStatus, Part, ReasonKind, TimingStatus};
use cc_media_probe::{ErrorKind, Limit, Limits, Prober, StreamKind, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

pub(super) fn indexed(identifier: u32, position: u64) -> Element {
  Element::master(
    0x4DBB,
    [
      Element::new(0x53AB, identifier.to_be_bytes()),
      Element::unsigned(0x53AC, position),
    ],
  )
}

#[test]
fn an_indexed_cluster_excludes_its_blocks_even_when_their_entry_comes_first() {
  let payload = tracks("A_STALE").build().unwrap();
  let block = Element::new(0xA3, [vec![0x81, 0, 0, 0], payload.clone()].concat());
  let cluster = Element::master(0x1F43_B675, [block]).build().unwrap();
  for (after, label) in [
    (false, 0x1F43_B675),
    (true, 0x1F43_B675),
    (false, 0x1654_AE6B),
    (true, 0x1654_AE6B),
  ] {
    let index = |start| {
      let mut entries = vec![
        indexed(0x1654_AE6B, start + (cluster.len() - payload.len()) as u64),
        indexed(label, start),
      ];
      if after {
        entries.push(indexed(0x1654_AE6B, start + cluster.len() as u64));
      }
      Element::master(0x114D_9B74, entries)
    };
    let start = index(0).build().unwrap().len() as u64 + 1;
    let mut bytes = document(vec![index(start)]);
    bytes.push(0);
    bytes.extend(&cluster);
    if after {
      bytes.extend(tracks("A_REAL").build().unwrap());
      let report = probe_bytes(&bytes).unwrap();
      assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_REAL"));
      assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
    } else {
      assert_eq!(probe_bytes(&bytes).unwrap_err().kind(), &ErrorKind::NoStreamInventory);
    }
  }
}

#[test]
fn the_eighth_unit_pays_for_the_recovered_tracks_header() {
  let start = seek(0).build().unwrap().len() as u64 + 1;
  let mut bytes = document(vec![seek(start)]);
  bytes.push(0);
  bytes.extend(tracks("A_REAL").build().unwrap());
  let limited = |units| {
    Prober::new()
      .with_limits(Limits::new().with_work_units(units))
      .probe_bytes(&bytes)
  };
  assert_eq!(limited(7).unwrap_err().kind(), &ErrorKind::NoStreamInventory);
  let report = limited(8).unwrap();
  assert_eq!(report.streams(), []);
  assert_eq!(report.usage().work_units(), 8);
  assert!(has(&report, &Part::Discovery, &ReasonKind::LimitExhausted));
  assert!(
    report
      .diagnostics()
      .iter()
      .any(|entry| entry.code().as_str() == "matroska.seek_recovery")
  );
  details(&report);
}

#[test]
fn growing_either_index_can_reclaim_the_previous_cache_block() {
  for stored in [false, true] {
    let mut elements = vec![Element::new(0x1F43_B675, vec![0; 65_536])];
    if stored {
      let entries = (1..=600).map(|offset| indexed(0x1F43_B675, offset)).collect::<Vec<_>>();
      elements.push(Element::master(0x114D_9B74, entries));
    } else {
      elements.extend((0..600).map(|_| Element::new(0x1F43_B675, [])));
    }
    elements.push(tracks("A_TEST"));
    elements.push(Element::new(0x1F43_B675, vec![0; 65_536]));
    let bytes = document(elements);
    for bound in [130_000, 132_000, 135_000, 140_000, 155_000] {
      let report = Prober::new()
        .with_limits(Limits::new().with_working_memory(bound))
        .probe_reader(std::io::Cursor::new(&bytes))
        .unwrap();
      assert_eq!(report.streams().len(), 1);
      assert!(!report.completeness().record().exhausted(&Limit::WorkingMemory));
      details(&report);
    }
  }
}

#[test]
fn an_interrupted_declaration_has_no_proof_of_clear_protection_or_final_header() {
  let bytes = document(vec![tracks("A_TEST")]);
  for (limits, cut, cause) in [
    (
      Limits::new().with_nesting_depth(2),
      bytes.len(),
      ReasonKind::LimitExhausted,
    ),
    (Limits::new(), bytes.len() - 1, ReasonKind::TruncatedInput),
  ] {
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes[..cut]).unwrap();
    let stream = report.stream(0).unwrap();
    assert!(!stream.protection().unwrap().is_fully_examined());
    assert_eq!(report.completeness().headers(), &HeadersStatus::Incomplete);
    assert_eq!(stream.header_status().reason().unwrap().kind(), &cause);
    for part in [Part::Discovery, Part::Headers] {
      assert!(
        report
          .completeness()
          .reasons()
          .iter()
          .any(|entry| entry.part() == &part && entry.stream() == Some(0) && entry.reason().kind() == &cause)
      );
    }
    details(&report);
  }
}

fn declaration(children: Vec<Element>) -> Element {
  Element::master(0x1654_AE6B, [Element::master(0xAE, children)])
}

#[test]
fn the_kind_comes_from_the_declaration_then_the_codec() {
  for (number, codec, expected) in [(18, "B_VOBBTN", StreamKind::Buttons), (2, "A_OPUS", StreamKind::Audio)] {
    let bytes = document(vec![declaration(vec![
      Element::new(0x86, codec),
      Element::unsigned(0x83, number),
    ])]);
    for cut in [0, 3] {
      let report = probe_bytes(&bytes[..bytes.len() - cut]).unwrap();
      assert_eq!(report.streams()[0].kind(), &expected);
      details(&report);
    }
  }
  let missing = probe_bytes(&document(vec![declaration(vec![Element::unsigned(0x83, 2)])])).unwrap();
  assert!(has(&missing, &Part::Headers, &ReasonKind::DamagedStructure));
  details(&missing);
}

#[test]
fn audio_alone_needs_evidence_for_the_whole_input() {
  let mut bytes = document(vec![information_element(), tracks("A_TEST")]);
  assert!(probe_bytes(&bytes).unwrap().media_type().is_some());
  bytes.extend(document(vec![declaration(vec![Element::unsigned(0x83, 1)])]));
  let report = probe_bytes(&bytes).unwrap();
  assert!(has(&report, &Part::Discovery, &ReasonKind::FurtherSegmentsNotExamined));
  assert_eq!(report.media_type(), None);
  details(&report);
}

#[test]
fn invalid_duration_retains_its_bits_without_a_normalized_value() {
  for value in [
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::from_bits(0x7ff8_0000_0000_0001),
    -0.0,
    -1.0,
  ] {
    let information = Element::master(0x1549_A966, [Element::new(0x4489, value.to_be_bytes())]);
    let report = probe_bytes(&document(vec![information, tracks("A_TEST")])).unwrap();
    assert_eq!(details(&report).stored_duration().unwrap().bits(), value.to_bits());
    assert_eq!(report.duration(), None);
    assert_eq!(report.bit_rate(), None);
    assert_eq!(report.completeness().timing(), &TimingStatus::CutShort);
    assert!(
      report
        .diagnostics()
        .iter()
        .any(|entry| entry.code().as_str() == "matroska.invalid_value")
    );
  }
}

#[test]
fn unprocessed_segment_and_private_data_leave_their_own_part_incomplete() {
  for deferred in [Element::new(0x7384, b"file"), Element::master(0x6924, [])] {
    let bytes = document(vec![Element::master(0x1549_A966, [deferred]), tracks("A_TEST")]);
    let report = probe_bytes(&bytes).unwrap();
    assert!(has(&report, &Part::Discovery, &ReasonKind::UnsupportedStructure));
    details(&report);
  }
  let bytes = document(vec![declaration(vec![
    Element::unsigned(0xD7, 1),
    Element::unsigned(0x73C5, 1),
    Element::unsigned(0x83, 2),
    Element::new(0x86, b"A_PCM/INT/LIT"),
    Element::new(0x63A2, [1]),
  ])]);
  let report = probe_bytes(&bytes).unwrap();
  assert!(has(&report, &Part::Headers, &ReasonKind::UnsupportedStructure));
  assert_eq!(report.completeness().headers(), &HeadersStatus::Incomplete);
  details(&report);
}

#[test]
fn a_copy_that_does_not_fit_costs_no_omitted_declaration() {
  let bytes = document(vec![tracks("A_TEST"), tracks("A_TEST")]);
  let charge = probe_bytes(&bytes).unwrap().usage().retained_data();
  let report = Prober::new()
    .with_limits(Limits::new().with_retained_data(charge))
    .probe_bytes(&bytes)
    .unwrap();
  assert_eq!(report.streams().len(), 1);
  assert_eq!(report.completeness().record().omitted_declarations(), 0);
  assert!(!report.completeness().record().exhausted(&Limit::RetainedData));
  assert!(report.completeness().is_complete());
  details(&report);
}

#[test]
fn failed_link_storage_counts_each_missing_reference_once() {
  let linked = |links: Vec<Element>| {
    let mut fields = vec![Element::new(0x4D80, b"Mux"), Element::new(0x5741, b"Write")];
    fields.extend(links);
    document(vec![tracks("A_TEST"), Element::master(0x1549_A966, fields)])
  };
  let base = probe_bytes(&linked(Vec::new())).unwrap().usage().retained_data();
  let previous = Element::new(0x003C_B923, [3; 16]);
  for bytes in [
    linked(vec![previous.clone()]),
    linked(vec![previous, Element::new(0x003C_83AB, b"previous")]),
  ] {
    for bound in (base..=base + 400).step_by(5) {
      let report = Prober::new()
        .with_limits(Limits::new().with_retained_data(bound))
        .probe_bytes(&bytes)
        .unwrap();
      assert_eq!(
        report.external_references().len() as u64 + report.completeness().record().omitted_references(),
        1
      );
      details(&report);
    }
  }
}

#[cfg(feature = "serde")]
#[test]
fn a_report_and_its_standalone_details_check_every_known_identity_and_default() {
  use cc_media_probe::details::MatroskaDetails;
  let bytes = document(vec![information_element(), tracks("A_TEST")]);
  let report = probe_bytes(&bytes).unwrap();
  let original = serde_json::to_value(&report).unwrap();
  let mut changed = original.clone();
  changed["format_details"]["tracks"][0]["codec_identifier"] = serde_json::json!("A_OPUS");
  assert!(serde_json::from_value::<cc_media_probe::MediaReport>(changed).is_err());
  let segment = original["format_details"].clone();
  for (member, value) in [
    ("document_type_version", "1000"),
    ("document_type_read_version", "0"),
    ("timestamp_scale", "0"),
    ("timestamp_scale", "100"),
  ] {
    let mut changed = segment.clone();
    changed[member] = serde_json::json!({"stored":false,"value":value});
    assert!(serde_json::from_value::<MatroskaDetails>(changed).is_err());
  }
  let mut changed = segment;
  changed["tracks"][0]["codec_identifier"] = serde_json::json!("🎬");
  assert!(serde_json::from_value::<MatroskaDetails>(changed).is_err());
}

#[test]
fn a_cut_and_a_refused_read_name_the_missing_byte() {
  let bytes = document(vec![
    Element::master(0x1549_A966, [Element::new(0x7BA9, vec![b'x'; 200])]),
    tracks("A_TEST"),
  ]);
  for offset in [59, 96, 101] {
    let limited = Prober::new().with_limits(Limits::new().with_bytes_read(offset as u64));
    let cut = &bytes[..offset];
    for error in [
      probe_bytes(cut).unwrap_err(),
      cc_media_probe::probe_stream(cut).unwrap_err(),
      limited.probe_stream(bytes.as_slice()).unwrap_err(),
    ] {
      assert_eq!(error.kind(), &ErrorKind::NoStreamInventory);
      assert_eq!(error.offset(), Some(offset as u64));
    }
  }
}

#[test]
fn rejected_exact_values_return_their_entire_charge() {
  let information = Element::master(
    0x1549_A966,
    [
      Element::new(0x4D80, b"Mux"),
      Element::new(0x5741, b"Write"),
      Element::new(0x4489, f64::MAX.to_be_bytes()),
    ],
  );
  let bytes = document(vec![information, tracks("A_TEST")]);
  let mut previous = None;
  let mut seen = [false; 3];
  // Include both the refusal of the first exact value and enough room for both and their diagnostics.
  let full = probe_bytes(&bytes).unwrap().usage().retained_data();
  for bound in (4_050..=full).step_by(7).chain([full]) {
    let report = Prober::new()
      .with_limits(Limits::new().with_retained_data(bound))
      .probe_bytes(&bytes)
      .unwrap();
    let count = report.format_details().unwrap().exact_values().len();
    seen[count] = true;
    if count < 2 {
      assert_eq!(report.completeness().timing(), &TimingStatus::CutShort);
      assert_eq!(
        report.completeness().record().first_stopped(&Limit::RetainedData),
        Some(&Part::Timing)
      );
    }
    let signature = (count, report.diagnostics().len(), report.completeness().reasons().len());
    let charged = report.usage().retained_data();
    if let Some((last, total)) = previous
      && last == signature
    {
      assert_eq!(charged, total, "retained limit {bound}");
    }
    previous = Some((signature, charged));
    details(&report);
  }
  assert!(seen.into_iter().all(|found| found));
}

#[test]
fn failure_to_store_a_warning_stops_the_walk_but_a_diagnostic_cap_does_not() {
  let bytes = document(vec![
    tracks("A_TEST"),
    Element::master(0x1549_A966, []),
    Element::new(0x1254_C367, []),
  ]);
  let mut refused = false;
  for bound in (1_000..=10_000).step_by(100) {
    let Ok(report) = Prober::new()
      .with_limits(Limits::new().with_working_memory(bound))
      .probe_bytes(&bytes)
    else {
      continue;
    };
    if report.completeness().record().omitted_diagnostics() > 0 {
      assert_eq!(
        report.completeness().record().first_stopped(&Limit::WorkingMemory),
        Some(&Part::Discovery)
      );
      assert!(!has(&report, &Part::Tags, &ReasonKind::UnsupportedStructure));
      details(&report);
      refused = true;
      break;
    }
  }
  assert!(refused);
  let report = Prober::new()
    .with_limits(Limits::new().with_diagnostics(0))
    .probe_bytes(&bytes)
    .unwrap();
  assert!(has(&report, &Part::Tags, &ReasonKind::UnsupportedStructure));
  assert!(report.completeness().record().omitted_diagnostics() > 0);
  details(&report);
}
