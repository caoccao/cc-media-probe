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

//! Where recovery may go, what the index is held to, and what follows the first segment (RFC 8794 sections 6.2, 8.2
//! and 11.3.2, RFC 9559 sections 6.3 and 23.2).

use super::cases::{details, document, has, header, information_element, seek, tracks};
use super::evidence::indexed;
use cc_media_probe::completeness::{DiscoveryStatus, Part, ReasonKind};
use cc_media_probe::{Error, ErrorKind, Limits, MediaReport, Prober, probe_bytes, probe_reader, probe_stream};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;
use std::io::Cursor;

const CLUSTER: [u8; 4] = [0x1F, 0x43, 0xB6, 0x75];
const TRACKS: u32 = 0x1654_AE6B;
const INFORMATION: u32 = 0x1549_A966;

pub(super) fn warns(report: &MediaReport, code: &str) -> bool {
  report.diagnostics().iter().any(|entry| entry.code().as_str() == code)
}

fn head(entries: Vec<Element>) -> Element {
  Element::master(0x114D_9B74, entries)
}

#[test]
fn a_payload_without_a_safe_end_is_never_searched_for_tracks() {
  let stale = tracks("A_STALE").build().unwrap();
  let start = seek(1).build().unwrap().len();
  let cluster = [&CLUSTER[..], &[0xFF]].concat();
  for prefix in [
    // A block of unknown size, and one whose size is no size, in a cluster of unknown size.
    [&cluster[..], &[0xA3, 0xFF, 0x81, 0, 0, 0]].concat(),
    [&cluster[..], &[0xA3, 0x00, 0x81, 0, 0, 0]].concat(),
    // No Element ID in that cluster, whose rest nothing bounds.
    [&cluster[..], &[0x00, 0x81, 0, 0, 0]].concat(),
    // A cluster whose size is no size, and an element of unknown size that has to have one.
    [&CLUSTER[..], &[0x00, 0xA3, 0x40, 0x40, 0x81, 0, 0, 0]].concat(),
    vec![0x1C, 0x53, 0xBB, 0x6B, 0xFF],
    // An element that the schema does not have.
    vec![0x42, 0x99, 0xFF],
    vec![0x42, 0x99, 0x00],
  ] {
    let mut bytes = document(vec![seek((start + prefix.len()) as u64)]);
    bytes.extend(&prefix);
    bytes.extend(&stale);
    let outcome = probe_bytes(&bytes);
    assert_eq!(outcome.unwrap_err().kind(), &ErrorKind::NoStreamInventory, "{prefix:?}");
  }
}

#[test]
fn an_indexed_element_whose_size_is_damaged_ends_recovery() {
  let stale = tracks("A_STALE").build().unwrap();
  let index = |start: u64| {
    head(vec![
      indexed(0x1F43_B675, start),
      indexed(TRACKS, start + 5),
      indexed(TRACKS, start + 5 + stale.len() as u64),
    ])
  };
  let start = index(1).build().unwrap().len() as u64 + 1;
  let mut bytes = document(vec![index(start)]);
  bytes.push(0);
  bytes.extend(CLUSTER);
  bytes.push(0);
  bytes.extend(&stale);
  bytes.extend(&stale);
  assert_eq!(probe_bytes(&bytes).unwrap_err().kind(), &ErrorKind::NoStreamInventory);
}

#[test]
fn entries_at_one_malformed_header_share_one_work_unit() {
  // Damage ends the segment before the tracks that the entries lead to, behind a position without an Element ID.
  let recovered = |entries: &dyn Fn(u64) -> Vec<Element>| {
    let start = head(entries(1)).build().unwrap().len() as u64 + 1;
    let mut bytes = document(vec![head(entries(start))]);
    bytes.extend([0, 0]);
    bytes.extend(tracks("A_REAL").build().unwrap());
    bytes
  };
  let twice = recovered(&|start| {
    vec![
      indexed(TRACKS, start),
      indexed(INFORMATION, start),
      indexed(TRACKS, start + 1),
    ]
  });
  // The second entry of this one leads into the enumerated part, which costs nothing to pass over.
  let once = recovered(&|start| {
    vec![
      indexed(INFORMATION, 1),
      indexed(TRACKS, start),
      indexed(TRACKS, start + 1),
    ]
  });
  let units = probe_bytes(&once).unwrap().usage().work_units();
  let limits = Limits::new().with_work_units(units);
  for bytes in [&once, &twice] {
    let report = Prober::new().with_limits(limits.clone()).probe_bytes(bytes).unwrap();
    assert_eq!(report.usage().work_units(), units);
    assert!(!has(&report, &Part::Discovery, &ReasonKind::LimitExhausted));
    assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_REAL"));
  }
}

#[test]
fn recovery_reports_what_the_index_got_wrong() {
  let information = information_element().build().unwrap();
  let length = information.len() as u64;
  let sample = |entries: &dyn Fn(u64) -> Vec<Element>| {
    let start = head(entries(1)).build().unwrap().len() as u64 + 1;
    let mut bytes = document(vec![head(entries(start))]);
    bytes.push(0);
    bytes.extend(&information);
    bytes.extend(tracks("A_REAL").build().unwrap());
    probe_bytes(&bytes).unwrap()
  };
  for (wrong, report) in [
    (
      false,
      sample(&|start| vec![indexed(INFORMATION, start), indexed(TRACKS, start + length)]),
    ),
    (
      true,
      sample(&|start| vec![indexed(TRACKS, start), indexed(TRACKS, start + length)]),
    ),
    // One of two entries at a position is wrong, and one leads into an element that recovery bounded.
    (
      true,
      sample(&|start| {
        vec![
          indexed(INFORMATION, start),
          indexed(TRACKS, start),
          indexed(TRACKS, start + length),
        ]
      }),
    ),
    (
      true,
      sample(&|start| {
        vec![
          indexed(INFORMATION, start),
          indexed(TRACKS, start + 7),
          indexed(TRACKS, start + length),
        ]
      }),
    ),
  ] {
    assert_eq!(warns(&report, "matroska.seek_head_disagrees"), wrong);
    assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_REAL"));
  }
}

#[test]
fn recovery_reports_an_entry_that_leads_to_no_element() {
  let sample = |entries: &dyn Fn(u64) -> Vec<Element>, behind: &[u8]| {
    let start = head(entries(1)).build().unwrap().len() as u64 + 1;
    let mut elements = head(entries(start)).build().unwrap();
    elements.extend([0, 0]);
    elements.extend(tracks("A_REAL").build().unwrap());
    let known = Element::new(0x1853_8067, elements.clone()).build().unwrap();
    let open = Element::new(0x1853_8067, elements)
      .with_unknown_size(1)
      .build()
      .unwrap();
    [known, open].map(|segment| [&header("matroska")[..], &segment, behind].concat())
  };
  let to_nothing = sample(
    &|start| vec![indexed(INFORMATION, start), indexed(TRACKS, start + 1)],
    &[],
  );
  let right = sample(&|start| vec![indexed(TRACKS, start + 1)], &[]);
  // An entry past the declared end of the segment leads to nothing of it, whatever the input holds there, and neither
  // does one to its last byte.
  let length = tracks("A_REAL").build().unwrap().len() as u64;
  let [beyond, last] = [500, length].map(|offset| {
    let entries = move |start| vec![indexed(TRACKS, start + 1), indexed(INFORMATION, start + offset)];
    let [known, _] = sample(&entries, &[0; 1_000]);
    known
  });
  for (bytes, wrong) in to_nothing
    .iter()
    .map(|bytes| (bytes, true))
    .chain(right.iter().map(|bytes| (bytes, false)))
    .chain([(&beyond, true), (&last, true)])
  {
    for report in everywhere(bytes) {
      let report = report.unwrap();
      assert!(warns(&report, "matroska.seek_recovery"));
      assert_eq!(warns(&report, "matroska.seek_head_disagrees"), wrong);
      assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_REAL"));
    }
  }
}

#[test]
fn an_index_is_held_to_everything_that_the_walk_passed_before_it_stopped() {
  let first = tracks("A_TEST").build().unwrap();
  let sample = |offset: u64| {
    let index = |start: u64| head(vec![indexed(TRACKS, start), indexed(INFORMATION, start + offset)]);
    let start = index(1).build().unwrap().len() as u64;
    let mut bytes = document(vec![index(start)]);
    bytes.extend(&first);
    bytes.push(0);
    bytes.extend(information_element().build().unwrap());
    probe_bytes(&bytes).unwrap()
  };
  let end = first.len() as u64;
  assert!(warns(&sample(7), "matroska.seek_head_disagrees"));
  for beyond in [end + 1, end + 1000] {
    assert!(!warns(&sample(beyond), "matroska.seek_head_disagrees"));
  }
}

/// The probe of `bytes` through each kind of input whose length is known or not.
pub(super) fn everywhere(bytes: &[u8]) -> [Result<MediaReport, Error>; 4] {
  let source = super::sources::Unmeasured { bytes, fail: false };
  [
    probe_bytes(bytes),
    probe_reader(Cursor::new(bytes)),
    probe_stream(bytes),
    cc_media_probe::probe_source(source),
  ]
}

fn known(elements: Vec<Element>) -> Vec<u8> {
  let segment = Element::master(0x1853_8067, elements);
  [header("matroska"), segment.build().unwrap()].concat()
}

#[test]
fn trailing_data_counts_as_the_end_for_every_input() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  for trailing in [&[0x00][..], &[0x00; 40], b"trailing words", &[0xEC, 0x82, 1, 2, 0x00]] {
    for report in everywhere(&[&first[..], trailing].concat()) {
      let report = report.unwrap();
      assert!(report.completeness().is_complete(), "{trailing:?}: {report:?}");
      assert_eq!(report.completeness().reasons(), []);
      assert!(warns(&report, "matroska.trailing_data"));
      assert_eq!(report.media_type().unwrap().as_str(), "audio/matroska");
      details(&report);
    }
  }
  // Data behind a second document end the search in the same way.
  let two = [first.clone(), first, vec![0x00]].concat();
  for report in everywhere(&two) {
    let report = report.unwrap();
    assert_eq!(details(&report).further_segments().len(), 1);
    assert!(has(&report, &Part::Discovery, &ReasonKind::FurtherSegmentsNotExamined));
    assert!(!has(&report, &Part::Discovery, &ReasonKind::EndOfInputNotObserved));
  }
}

#[test]
fn a_byte_that_starts_no_document_is_trailing_data_wherever_the_input_ends() {
  let first = known(vec![information_element(), tracks("A_TEST")]);
  for trailing in [
    &[0x81][..],
    &[0x42],
    &[0x42, 0x86],
    &[0x1B],
    &[0x1A, 0x46],
    &[0x1A, 0x45, 0xDF, 0xA4],
    &[0x18, 0x53, 0x81],
    &[0xBF, 0x84],
  ] {
    for report in everywhere(&[&first[..], trailing].concat()) {
      let report = report.unwrap();
      assert!(report.completeness().is_complete(), "{trailing:?}: {report:?}");
      assert!(warns(&report, "matroska.trailing_data"));
      assert_eq!(report.media_type().unwrap().as_str(), "audio/matroska");
      details(&report);
    }
    // The bytes that show it are all that it takes, so no limit on the bytes read hides it.
    let bytes = [&first[..], trailing].concat();
    let limits = Limits::new().with_bytes_read(probe_bytes(&bytes).unwrap().usage().bytes_read());
    let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
    assert!(report.completeness().is_complete());
  }
  // What can still be the ID of a header, a Segment or padding is a document that the end cut.
  for cut in [
    &[0x1A][..],
    &[0x1A, 0x45, 0xDF],
    &[0x1A, 0x45, 0xDF, 0xA3],
    &[0x18, 0x53, 0x80, 0x67],
    &[0xEC],
  ] {
    for report in everywhere(&[&first[..], cut].concat()) {
      let report = report.unwrap();
      assert!(has(&report, &Part::Discovery, &ReasonKind::TruncatedInput), "{cut:?}");
      assert_eq!(report.media_type(), None);
      details(&report);
    }
  }
  // Ahead of the segment such a byte is damage, whether or not the input goes on.
  for behind in [&[0x81][..], &[0x81, 0x80], &[0x81, 0x80, 0, 0]] {
    let error = probe_bytes(&[&header("matroska")[..], behind].concat()).unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::NoStreamInventory);
    assert_eq!(error.reason().unwrap().kind(), &ReasonKind::DamagedStructure);
  }
}

/// What a randomized comparison of the inputs found after the review of plan revision 307.
#[test]
fn an_input_that_tells_no_length_ends_a_probe_as_one_that_does() {
  // An entry past the input's end leads to nothing, and leaves the damage as the reason.
  let mut entry = document(vec![seek(5_000), tracks("A_TEST")]);
  entry.extend([0, 1, 2]);
  for report in everywhere(&entry) {
    let report = report.unwrap();
    assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
    assert!(!has(&report, &Part::Discovery, &ReasonKind::TruncatedInput));
  }
  // An element that ends past the input's end stops the probe where the input ends, which a skip observes.
  let mut cut = document(vec![information_element()]);
  cut.extend(
    Element::new(0x1254_C367, vec![0; 50])
      .with_size(90_000)
      .build()
      .unwrap(),
  );
  let [bytes, reader, stream, _] = everywhere(&cut);
  for error in [bytes, reader, stream] {
    let error = error.unwrap_err();
    assert_eq!(error.kind(), &ErrorKind::NoStreamInventory);
    assert_eq!(error.offset(), Some(cut.len() as u64));
  }
}

#[test]
fn a_damaged_header_of_what_follows_is_no_trailing_data() {
  let elements = || vec![information_element(), tracks("A_TEST")];
  let second = [
    header("webm"),
    Element::master(0x1853_8067, elements()).build().unwrap(),
  ]
  .concat();
  for first in [known(elements()), document(elements())] {
    for boundary in [
      // An EBML header and a `Segment` whose size is no size, and an EBML header and a `Void` of unknown size.
      &[0x1A, 0x45, 0xDF, 0xA3, 0x00][..],
      &[0x18, 0x53, 0x80, 0x67, 0x00],
      &[0x1A, 0x45, 0xDF, 0xA3, 0xFF],
    ] {
      for report in everywhere(&[&first[..], boundary, &second].concat()) {
        let report = report.unwrap();
        assert_eq!(report.completeness().discovery(), &DiscoveryStatus::Incomplete);
        assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
        assert_eq!(report.media_type(), None);
        assert!(warns(&report, "matroska.damaged_structure"));
        assert!(!warns(&report, "matroska.trailing_data"));
        assert_eq!(details(&report).further_segments(), []);
      }
    }
  }
  for damaged in [&[0xEC, 0x00][..], &[0xEC, 0xFF]] {
    let bytes = [&known(elements())[..], damaged, &second].concat();
    let report = probe_bytes(&bytes).unwrap();
    assert!(has(&report, &Part::Discovery, &ReasonKind::DamagedStructure));
    assert_eq!(report.media_type(), None);
    details(&report);
  }
}
