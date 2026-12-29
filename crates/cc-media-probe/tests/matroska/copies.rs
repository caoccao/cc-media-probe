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

//! What damage, an invalid value and a limit say of a copy and of what it leaves (RFC 8794 sections 6.1, 7 and
//! 11.1.17, RFC 9559 sections 5.1.2 and 5.1.4).

use super::boundaries::warns;
use super::cases::{details, document, has, information_element, tracks};
use super::evidence::indexed;
use cc_media_probe::completeness::{DiscoveryStatus, Part, ReasonKind, TimingStatus};
use cc_media_probe::{Limit, Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const TRACKS: u32 = 0x1654_AE6B;
const INFORMATION: u32 = 0x1549_A966;

/// The master element of `identifier` with the children of `whole` and a byte behind them that starts no element.
fn damaged(identifier: u32, whole: &Element) -> Element {
  let bytes = whole.build().unwrap();
  let mut body = bytes.get(5..).unwrap().to_vec();
  body.push(0);
  Element::new(identifier, body)
}

/// The causes of discovery, each with the stream that it names.
pub(super) fn discovery(report: &MediaReport) -> Vec<(ReasonKind, Option<usize>)> {
  let reasons = report.completeness().reasons().iter();
  reasons
    .filter(|reason| reason.part() == &Part::Discovery)
    .map(|reason| (reason.reason().kind().clone(), reason.stream()))
    .collect()
}

#[test]
fn damage_in_a_copy_that_another_replaces_leaves_no_shortfall() {
  let (information, second) = (information_element(), tracks("A_SECOND"));
  let first_tracks = damaged(TRACKS, &tracks("A_FIRST"));
  let first_information = damaged(INFORMATION, &information);
  for (elements, codec) in [
    (
      vec![
        information.clone(),
        first_tracks.clone(),
        second.clone().with_checksum(),
      ],
      "A_SECOND",
    ),
    (
      vec![
        second.clone(),
        first_information.clone(),
        information.clone().with_checksum(),
      ],
      "A_SECOND",
    ),
    // A damaged later copy replaces nothing, and takes nothing from the first.
    (
      vec![information.clone(), second.clone(), first_tracks.clone()],
      "A_SECOND",
    ),
    (
      vec![information.clone(), second.clone(), first_information.clone()],
      "A_SECOND",
    ),
  ] {
    let report = probe_bytes(&document(elements)).unwrap();
    assert_eq!(report.completeness().reasons(), []);
    assert!(report.completeness().is_complete());
    assert!(warns(&report, "matroska.damaged_structure"));
    assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some(codec));
    assert_eq!(report.duration().unwrap().as_rational().to_f64(), 1.2505);
  }
  // Without a copy whose checksum matches, the first stands with its damage.
  let kept = probe_bytes(&document(vec![information, first_tracks, second.clone()])).unwrap();
  assert_eq!(discovery(&kept), [(ReasonKind::DamagedStructure, None)]);
  assert_eq!(details(&kept).track(0).unwrap().codec_identifier(), Some("A_FIRST"));
  let kept = probe_bytes(&document(vec![second, first_information])).unwrap();
  assert_eq!(discovery(&kept), [(ReasonKind::DamagedStructure, None)]);
  assert_eq!(kept.completeness().timing(), &TimingStatus::CutShort);
}

#[test]
fn damage_in_a_track_entry_names_its_stream_alone() {
  let whole = Element::master(0xAE, [Element::unsigned(0xD7, 1), Element::new(0x86, b"A_FIRST")]);
  let mut body = whole.build().unwrap().get(2..).unwrap().to_vec();
  body.push(0);
  let second = Element::master(
    0xAE,
    [
      Element::unsigned(0xD7, 2),
      Element::unsigned(0x73C5, 2),
      Element::unsigned(0x83, 2),
      Element::new(0x86, b"A_SECOND"),
    ],
  );
  let entries = Element::master(TRACKS, [Element::new(0xAE, body), second]);
  let report = probe_bytes(&document(vec![information_element(), entries])).unwrap();
  assert_eq!(discovery(&report), [(ReasonKind::DamagedStructure, Some(0))]);
  assert_eq!(report.streams().len(), 2);
  details(&report);
}

#[test]
fn a_track_that_lacks_an_identity_leaves_its_stream_alone_open() {
  let fields = || {
    vec![
      Element::unsigned(0xD7, 2),
      Element::unsigned(0x73C5, 2),
      Element::unsigned(0x83, 2),
      Element::new(0x86, b"A_SECOND"),
    ]
  };
  let first = Element::master(
    0xAE,
    [
      Element::unsigned(0xD7, 1),
      Element::unsigned(0x73C5, 1),
      Element::unsigned(0x83, 2),
      Element::new(0x86, b"A_FIRST"),
    ],
  );
  for place in 0..4 {
    let mut lacking = fields();
    lacking.remove(place);
    let mut wrong = fields();
    let (identifier, value) = [(0xD7, 0), (0x73C5, 0), (0x83, 0), (0x86, 0xFF)][place];
    wrong[place] = Element::new(identifier, [value]);
    let mut endless = fields();
    // An integer is no longer than 8 bytes, and a CodecID is printable.
    endless[place] = Element::new(identifier, vec![1; 9]);
    for second in [lacking, wrong, endless] {
      let entries = Element::master(TRACKS, [first.clone(), Element::master(0xAE, second)]);
      let report = probe_bytes(&document(vec![information_element(), entries])).unwrap();
      assert_eq!(report.streams().len(), 2);
      assert_eq!(discovery(&report), [(ReasonKind::DamagedStructure, Some(1))], "{place}");
      details(&report);
    }
  }
}

#[test]
fn a_damaged_index_takes_nothing_from_a_whole_enumeration() {
  for inside_an_entry in [false, true] {
    let index = |start: u64| {
      let entry = indexed(INFORMATION, start).build().unwrap();
      let body = if inside_an_entry {
        let mut broken = indexed(TRACKS, 1).build().unwrap().get(3..).unwrap().to_vec();
        broken.push(0);
        [entry, Element::new(0x4DBB, broken).build().unwrap()].concat()
      } else {
        [entry, vec![0]].concat()
      };
      Element::new(0x114D_9B74, body)
    };
    let start = index(1).build().unwrap().len() as u64;
    let bytes = document(vec![index(start), information_element(), tracks("A_TEST")]);
    let report = probe_bytes(&bytes).unwrap();
    assert!(report.completeness().is_complete(), "{report:?}");
    assert!(warns(&report, "matroska.damaged_structure"));
    // What the damage hides of the index can hold the entries that it lacks.
    assert!(!warns(&report, "matroska.seek_head_disagrees"));
    let wrong = document(vec![index(start + 1), information_element(), tracks("A_TEST")]);
    assert!(warns(&probe_bytes(&wrong).unwrap(), "matroska.seek_head_disagrees"));
    details(&report);
  }
}

#[test]
fn a_field_that_a_limit_refuses_is_no_damage() {
  let bytes = document(vec![information_element(), tracks("A_TEST")]);
  let whole = probe_bytes(&bytes).unwrap().usage().retained_data();
  let mut refused = false;
  for bound in 3_300..=whole {
    let limits = Limits::new().with_retained_data(bound);
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
    for part in [Part::Discovery, Part::Headers, Part::Timing] {
      assert!(
        !has(&report, &part, &ReasonKind::DamagedStructure),
        "{part:?} at {bound}"
      );
    }
    let record = report.completeness().record();
    let is_short = report.completeness().discovery() == &DiscoveryStatus::Incomplete;
    if is_short && report.streams().len() == 1 {
      let first = record.first_reason(&Part::Discovery).unwrap();
      assert_eq!(first.reason().limit(), Some(&Limit::RetainedData));
      refused |= details(&report).track(0).unwrap().track_unique_identifier().is_none();
    }
    details(&report);
  }
  assert!(refused);
  // A field that the entry lacks, or stores with a value that it cannot have, is damage under every limit.
  for field in [
    None,
    Some(Element::unsigned(0x73C5, 0)),
    Some(Element::new(0x73C5, [1; 9])),
  ] {
    let mut fields = vec![
      Element::unsigned(0xD7, 1),
      Element::unsigned(0x83, 2),
      Element::new(0x86, b"A_TEST"),
    ];
    fields.extend(field);
    let entries = Element::master(TRACKS, [Element::master(0xAE, fields)]);
    let report = probe_bytes(&document(vec![entries])).unwrap();
    assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
  }
}

#[test]
fn a_length_that_no_value_has_costs_no_working_memory() {
  let long = vec![1; 20_000];
  let limits = Limits::new().with_working_memory(10_000);
  for identifier in [0x002A_D7B1, 0x4489, 0x4461, 0x73A4, 0x4444, 0x003C_B923, 0x003E_B923] {
    for checked in [false, true] {
      let information = Element::master(
        INFORMATION,
        [
          Element::new(identifier, long.clone()),
          Element::new(0x4D80, b"Mux"),
          Element::new(0x5741, b"Write"),
        ],
      );
      let information = if checked {
        information.with_checksum()
      } else {
        information
      };
      let bytes = document(vec![information, tracks("A_TEST")]);
      let report = Prober::new().with_limits(limits.clone()).probe_bytes(&bytes).unwrap();
      assert_eq!(report.streams().len(), 1, "{identifier:x}");
      assert!(warns(&report, "matroska.invalid_value"));
      assert!(!warns(&report, "matroska.checksum_mismatch"));
      assert!(!report.completeness().record().exhausted(&Limit::WorkingMemory));
      assert_eq!(details(&report).muxing_application(), Some("Mux"));
      assert!(details(&report).stored_duration().is_none());
    }
  }
  for identifier in [0xD7, 0x73C5, 0x83] {
    let entry = Element::master(
      0xAE,
      [Element::new(identifier, long.clone()), Element::new(0x86, b"A_TEST")],
    );
    let bytes = document(vec![Element::master(TRACKS, [entry])]);
    let report = Prober::new().with_limits(limits.clone()).probe_bytes(&bytes).unwrap();
    assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_TEST"));
    assert!(!report.completeness().record().exhausted(&Limit::WorkingMemory));
  }
}

#[test]
fn a_checksum_covers_the_bytes_of_a_value_that_is_none() {
  let copy = |title: &[u8]| {
    Element::master(
      INFORMATION,
      [
        Element::new(0x7BA9, title),
        Element::new(0x002A_D7B1, vec![7; 20_000]),
        Element::new(0x4D80, b"Mux"),
        Element::new(0x5741, b"Write"),
      ],
    )
  };
  let sample = |second: Element| document(vec![tracks("A_TEST"), copy(b"First"), second]);
  let report = probe_bytes(&sample(copy(b"Second").with_checksum())).unwrap();
  assert_eq!(details(&report).title(), Some("Second"));
  let mut bytes = sample(copy(b"Second").with_checksum());
  let place = bytes.iter().rposition(|byte| *byte == 7).unwrap();
  bytes[place] = 8;
  let report = probe_bytes(&bytes).unwrap();
  assert_eq!(details(&report).title(), Some("First"));
  assert!(warns(&report, "matroska.checksum_mismatch"));
}

#[test]
fn every_working_memory_limit_holds_and_leaves_a_report_that_reads() {
  let fields = |byte: u8| {
    let mut fields = vec![
      Element::new(0x7BA9, vec![byte; 700]),
      Element::new(0x4D80, [byte, 0, byte]),
      Element::new(0x5741, [byte, 0xff]),
      Element::new(0x003C_B923, [byte; 16]),
      Element::new(0x003C_83AB, vec![byte; 300]),
    ];
    fields.extend((0..9).map(|_| Element::new(0x4444, [byte; 16])));
    Element::master(INFORMATION, fields)
  };
  let bytes = document(vec![
    tracks("A_TEST"),
    fields(b'1'),
    fields(b'2'),
    fields(b'3').with_checksum(),
    tracks(&"L".repeat(200)).with_checksum(),
    fields(b'4'),
  ]);
  let mut kept = [false; 2];
  for bound in (2_000..=14_000).step_by(50) {
    let prober = Prober::new().with_limits(Limits::new().with_working_memory(bound));
    for outcome in [prober.probe_bytes(&bytes), prober.probe_stream(bytes.as_slice())] {
      let Ok(report) = outcome else { continue };
      assert!(report.usage().peak_working_memory() <= bound);
      let is_whole = details(&report).title().is_some_and(|title| title.starts_with('3'));
      let is_short = report.completeness().record().exhausted(&Limit::WorkingMemory);
      assert_ne!(is_whole && report.completeness().is_complete(), is_short, "at {bound}");
      kept[usize::from(is_whole)] = true;
    }
  }
  assert_eq!(kept, [true; 2]);
}

#[test]
fn a_replacement_has_the_room_of_the_copy_that_it_replaces() {
  let information = |byte: u8| {
    Element::master(
      INFORMATION,
      [
        Element::new(0x7BA9, vec![byte; 100_000]),
        Element::new(0x4D80, b"Mux"),
        Element::new(0x5741, b"Write"),
      ],
    )
  };
  for checked in [false, true] {
    let second = information(b'2');
    let second = if checked { second.with_checksum() } else { second };
    let bytes = document(vec![tracks("A_TEST"), information(b'1'), second]);
    let limits = Limits::new().with_retained_data(150_000);
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
    let title = details(&report).title().unwrap();
    assert!(title.starts_with(if checked { "2" } else { "1" }));
    assert!(report.completeness().is_complete());
    assert!(report.usage().retained_data() < 110_000);
  }
}
