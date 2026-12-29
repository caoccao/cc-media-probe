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

//! What a checksum covers, whether the walk reads it or passes it over, and what a limit and a mismatch say of it (RFC
//! 8794 sections 11.1.17, 11.3.1 and 12).

use super::boundaries::{everywhere, warns};
use super::cases::{details, document, has, header, information_element, tracks};
use super::evidence::indexed;
use cc_media_probe::completeness::{Part, ReasonKind};
use cc_media_probe::{Limit, Limits, MediaReport, Prober, probe_bytes, probe_reader};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use std::io::Cursor;

const TRACKS: u32 = 0x1654_AE6B;
const INFORMATION: u32 = 0x1549_A966;

/// `bytes` with the first occurrence of `from` written over by `to`, which no checksum around knows of.
fn spoiled(mut bytes: Vec<u8>, from: &[u8], to: &[u8]) -> Vec<u8> {
  let place = bytes.windows(from.len()).position(|part| part == from).unwrap();
  bytes[place..][..to.len()].copy_from_slice(to);
  bytes
}

/// A copy of `Tracks` with `inside` in its entry and `behind` it, and a checksum over both.
fn padded_tracks(inside: Vec<Element>, behind: Vec<Element>) -> Element {
  let mut fields = vec![
    Element::unsigned(0xD7, 1),
    Element::unsigned(0x73C5, 23),
    Element::unsigned(0x83, 2),
  ];
  fields.extend(inside);
  fields.push(Element::new(0x86, b"A_TEST"));
  let mut children = vec![Element::master(0xAE, fields)];
  children.extend(behind);
  Element::master(TRACKS, children).with_checksum()
}

fn padded_information(padding: Vec<Element>) -> Element {
  let mut fields = vec![Element::new(0x7BA9, b"Title")];
  fields.extend(padding);
  fields.extend([Element::new(0x4D80, b"Mux"), Element::new(0x5741, b"Write")]);
  Element::master(INFORMATION, fields).with_checksum()
}

fn codec(report: &MediaReport) -> Option<&str> {
  details(report).track(0).unwrap().codec_identifier()
}

#[test]
fn a_checksum_covers_what_the_walk_passes_over() {
  let long = || vec![7; 70_000];
  for (inside, behind) in [
    (vec![], vec![Element::new(0xEC, [0])]),
    (vec![], vec![Element::new(0xEC, long())]),
    (vec![Element::new(0xEC, [0])], vec![]),
    // An element that the schema does not have, and one that stands in another parent.
    (vec![Element::new(0x4299, [1, 2, 3])], vec![]),
    (vec![], vec![Element::new(0x7BA9, b"misplaced")]),
    // Fields that this version leaves for later ones, a master element among them, and a second copy of one.
    (vec![Element::new(0x63A2, long())], vec![]),
    (vec![Element::master(0xE1, [Element::unsigned(0x9F, 2)])], vec![]),
    (vec![Element::unsigned(0xD7, 9)], vec![]),
    // A CRC-32 that is not the first element of its parent.
    (vec![Element::new(0xBF, [1, 2, 3, 4])], vec![]),
  ] {
    let copy = padded_tracks(inside, behind);
    let whole = document(vec![information_element(), copy.clone(), copy]);
    let bytes = spoiled(whole.clone(), b"A_TEST", b"B_TEST");
    for (report, spoiled) in everywhere(&whole)
      .into_iter()
      .map(|report| (report, false))
      .chain(everywhere(&bytes).into_iter().map(|report| (report, true)))
    {
      let report = report.unwrap();
      assert_eq!(codec(&report), Some("A_TEST"));
      assert_eq!(warns(&report, "matroska.checksum_mismatch"), spoiled);
    }
  }
}

#[test]
fn a_checksum_covers_what_the_walk_passes_over_in_segment_information() {
  for padding in [
    Element::new(0xEC, [0]),
    Element::new(0x4299, [1, 2, 3]),
    Element::new(0x7384, b"own name.mkv"),
    Element::master(
      0x6924,
      [
        Element::unsigned(0x69BF, 0),
        Element::new(0x69A5, [1; 4]),
        Element::unsigned(0x69FC, 1),
      ],
    ),
  ] {
    let copy = padded_information(vec![padding]);
    let bytes = document(vec![tracks("A_TEST"), copy.clone(), copy]);
    for report in everywhere(&spoiled(bytes, b"Title", b"Wrong")) {
      let report = report.unwrap();
      assert_eq!(details(&report).title(), Some("Title"));
      assert!(warns(&report, "matroska.checksum_mismatch"));
    }
  }
}

#[test]
fn a_copy_without_a_checksum_costs_no_read_of_what_the_walk_passes_over() {
  let entries = Element::master(
    TRACKS,
    [Element::master(
      0xAE,
      [
        Element::unsigned(0xD7, 1),
        Element::unsigned(0x73C5, 1),
        Element::unsigned(0x83, 2),
        Element::new(0x86, b"A_TEST"),
        Element::new(0x63A2, vec![0; 400_000]),
      ],
    )],
  );
  // The padding between the elements of the segment is passed over too, whatever stands around.
  let bytes = document(vec![
    information_element().with_checksum(),
    Element::new(0xEC, vec![0; 400_000]),
    entries,
  ]);
  assert!(probe_bytes(&bytes).unwrap().usage().bytes_read() < 1_000);
}

#[test]
fn a_limit_of_the_bytes_that_a_probe_needs_changes_nothing() {
  let information = padded_information(vec![Element::new(0x4461, [9; 9])]);
  let copy = padded_tracks(
    vec![Element::new(0x63A2, vec![3; 3_000])],
    vec![Element::new(0xEC, vec![4; 600])],
  );
  let dates = document(vec![tracks("A_TEST"), information.clone(), information]);
  let entries = document(vec![information_element(), copy.clone(), copy]);
  for (bytes, title) in [
    (spoiled(dates, b"Title", b"Wrong"), "Title"),
    (spoiled(entries, b"A_TEST", b"B_TEST"), "One"),
  ] {
    let probes: [&dyn Fn(Limits) -> MediaReport; 2] = [
      &|limits| Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap(),
      &|limits| {
        Prober::new()
          .with_limits(limits)
          .probe_reader(Cursor::new(&bytes))
          .unwrap()
      },
    ];
    for probe in probes {
      let free = probe(Limits::new());
      assert_eq!((details(&free).title(), codec(&free)), (Some(title), Some("A_TEST")));
      let needed = free.usage().bytes_read();
      assert_eq!(probe(Limits::new().with_bytes_read(needed)), free);
      let short = probe(Limits::new().with_bytes_read(needed - 1));
      assert!(short.completeness().record().exhausted(&Limit::BytesRead));
    }
    let free = probe_reader(Cursor::new(&bytes)).unwrap();
    assert_eq!(free.usage().bytes_read(), bytes.len() as u64);
  }
}

#[test]
fn no_read_limit_takes_a_copy_whose_checksum_it_kept_from_being_checked_in_silence() {
  let copy = padded_tracks(vec![Element::new(0x63A2, vec![3; 300])], vec![]);
  let bytes = spoiled(
    document(vec![information_element(), copy.clone(), copy]),
    b"A_TEST",
    b"B_TEST",
  );
  let needed = probe_bytes(&bytes).unwrap().usage().bytes_read();
  let mut taken = [false; 2];
  for bound in (100..=needed).step_by(7).chain([needed]) {
    let limits = Limits::new().with_bytes_read(bound);
    let Ok(report) = Prober::new().with_limits(limits).probe_bytes(&bytes) else {
      continue;
    };
    let is_short = has(&report, &Part::Discovery, &ReasonKind::LimitExhausted);
    let found = details(&report).track(0).and_then(|track| track.codec_identifier());
    let is_intact = found == Some("A_TEST");
    assert!(is_intact || is_short, "at {bound}");
    taken[usize::from(is_intact)] = true;
  }
  assert_eq!(taken, [true; 2]);
}

#[test]
fn a_mismatch_names_its_element() {
  let entry = Element::master(0xAE, [Element::unsigned(0xD7, 5), Element::new(0x86, b"A_TEST")]);
  let index = |start: u64| Element::master(0x114D_9B74, [indexed(INFORMATION, start)]).with_checksum();
  let start = index(1).build().unwrap().len() as u64;
  for (name, elements, from, to) in [
    (
      "Info",
      vec![information_element().with_checksum(), tracks("A_TEST")],
      &b"One"[..],
      &b"Two"[..],
    ),
    ("Tracks", vec![tracks("A_TEST").with_checksum()], b"A_TEST", b"B_TEST"),
    (
      "TrackEntry",
      vec![Element::master(TRACKS, [entry.with_checksum()])],
      b"A_TEST",
      b"B_TEST",
    ),
    (
      "SeekHead",
      vec![index(start), information_element(), tracks("A_TEST")],
      &[0x53, 0xAC, 0x81],
      &[0x53, 0xAC, 0x81, 1],
    ),
  ] {
    let report = probe_bytes(&spoiled(document(elements), from, to)).unwrap();
    let messages: Vec<&str> = report
      .diagnostics()
      .iter()
      .filter(|entry| entry.code().as_str() == "matroska.checksum_mismatch")
      .map(cc_media_probe::diagnostics::Diagnostic::message)
      .collect();
    let expected = format!("{name}: the stored CRC-32 differs from the computed checksum");
    assert_eq!(messages, [expected.as_str()]);
    details(&report);
  }
  let head = Element::master(
    0x1A45_DFA3,
    [Element::new(0x4282, b"matroska"), Element::unsigned(0x4287, 4)],
  )
  .with_checksum();
  let whole = document(vec![information_element(), tracks("A_TEST")]);
  let segment = &whole[header("matroska").len()..];
  let bytes = [head.build().unwrap(), segment.to_vec()].concat();
  let report = probe_bytes(&spoiled(bytes, &[0x42, 0x87, 0x81, 4], &[0x42, 0x87, 0x81, 3])).unwrap();
  assert!(report.diagnostics()[0].message().starts_with("EBML: "));
}

/// The element of `identifier` with `fields`, behind the one at `place` a byte that starts no element, and a checksum
/// over it all where `checked`.
fn malformed(identifier: u32, fields: &[Element], place: usize, checked: bool) -> Element {
  let built: Vec<Vec<u8>> = fields.iter().map(|field| field.build().unwrap()).collect();
  let body = [built[..place].concat(), vec![0], built[place..].concat()].concat();
  let element = Element::new(identifier, body);
  if checked { element.with_checksum() } else { element }
}

fn fields(codec: &[u8]) -> Vec<Element> {
  vec![
    Element::unsigned(0xD7, 1),
    Element::unsigned(0x73C5, 23),
    Element::unsigned(0x83, 2),
    Element::new(0x86, codec),
    Element::new(0xEC, [0; 3]),
  ]
}

#[test]
fn damage_hides_no_byte_from_the_checksums_around_it() {
  let padding = || Element::new(0xEC, [5; 9]);
  let index = |start: u64| Element::master(0x114D_9B74, [indexed(INFORMATION, start), padding()]).with_checksum();
  let start = index(1).build().unwrap().len() as u64;
  for (name, elements) in [
    (
      "Tracks",
      vec![information_element(), padded_tracks(vec![padding()], vec![])],
    ),
    (
      "Tracks",
      vec![information_element(), padded_tracks(vec![], vec![padding()])],
    ),
    ("Info", vec![padded_information(vec![padding()]), tracks("A_TEST")]),
    ("SeekHead", vec![index(start), information_element(), tracks("A_TEST")]),
  ] {
    let bytes = document(elements);
    // The ID of the padding is none, its size is none, it has no end, and it ends past the element around it.
    for (from, to) in [
      ([0xEC, 0x89], [0x00, 0x89]),
      ([0xEC, 0x89], [0xEC, 0x00]),
      ([0xEC, 0x89], [0xEC, 0xFF]),
      ([0xEC, 0x89], [0xEC, 0xFE]),
    ] {
      for report in everywhere(&spoiled(bytes.clone(), &from, &to)) {
        let report = report.unwrap();
        details(&report);
        assert!(warns(&report, "matroska.damaged_structure"));
        let messages: Vec<&str> = report
          .diagnostics()
          .iter()
          .filter(|entry| entry.code().as_str() == "matroska.checksum_mismatch")
          .map(cc_media_probe::diagnostics::Diagnostic::message)
          .collect();
        assert_eq!(messages.len(), 1, "{name} {to:x?}");
        assert!(messages[0].starts_with(name), "{messages:?}");
      }
    }
  }
}

#[test]
fn damage_that_a_writer_stored_leaves_a_checksum_as_it_is() {
  let entry = |codec: &[u8], place| malformed(0xAE, &fields(codec), place, false);
  for place in [0, 2, 5] {
    // Damage in the entry, and behind it in the `Tracks` itself.
    let inside = Element::master(TRACKS, [entry(b"A_TEST", place)]).with_checksum();
    let behind = malformed(TRACKS, &[Element::master(0xAE, fields(b"A_TEST"))], 1, true);
    for (copy, stream) in [(inside, Some(0)), (behind, None)] {
      let whole = document(vec![information_element(), copy.clone(), copy.clone()]);
      let first = spoiled(whole.clone(), b"A_TEST", b"B_TEST");
      for (bytes, is_spoiled) in [(&whole, false), (&first, true)] {
        for report in everywhere(bytes) {
          let report = report.unwrap();
          assert_eq!(warns(&report, "matroska.checksum_mismatch"), is_spoiled);
          let reasons = report.completeness().reasons().iter();
          let of_discovery: Vec<_> = reasons
            .filter(|reason| reason.part() == &Part::Discovery)
            .map(|reason| (reason.reason().kind().clone(), reason.stream()))
            .collect();
          assert_eq!(of_discovery, [(ReasonKind::DamagedStructure, stream)]);
          let own = details(&report).track(0).unwrap();
          assert_eq!(
            own.codec_identifier(),
            (place == 5 || stream.is_none()).then_some("A_TEST")
          );
        }
      }
    }
  }
}

#[test]
fn a_limit_that_ends_inside_a_damaged_rest_is_told() {
  let long = vec![Element::unsigned(0xD7, 1), Element::new(0xEC, vec![3; 2_000])];
  let copy = Element::master(TRACKS, [malformed(0xAE, &long, 1, false)]).with_checksum();
  let bytes = document(vec![information_element(), copy.clone(), copy]);
  let whole = probe_bytes(&bytes).unwrap();
  assert!(!warns(&whole, "matroska.checksum_mismatch"));
  let needed = whole.usage().bytes_read();
  let limits = |bound| Prober::new().with_limits(Limits::new().with_bytes_read(bound));
  assert_eq!(limits(needed).probe_bytes(&bytes).unwrap(), whole);
  let short = limits(needed - 1_000).probe_bytes(&bytes).unwrap();
  assert!(has(&short, &Part::Discovery, &ReasonKind::LimitExhausted));
  assert!(short.completeness().record().exhausted(&Limit::BytesRead));
  details(&short);
}
