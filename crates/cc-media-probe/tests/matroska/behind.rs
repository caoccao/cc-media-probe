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

//! What follows a first segment of a known size that damage kept the walk from reading whole (RFC 8794 sections 6.2,
//! 8.2 and 11.1, RFC 9559 sections 6.3 and 23.2): the walk goes on at the segment's declared end, whatever the index
//! found ahead of it, and says so where the input does not reach that far.

use super::boundaries::{everywhere, warns};
use super::cases::{details, has, header, information_element, tracks};
use super::evidence::indexed;
use cc_media_probe::completeness::{Part, PartReason, Reason, ReasonKind};
use cc_media_probe::{Limit, Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const SEGMENT: u32 = 0x1853_8067;
const TRACKS: u32 = 0x1654_AE6B;
const PARTS: [Part; 3] = [Part::Tags, Part::Chapters, Part::Attachments];

/// A document whose segment holds `elements` and declares `more` bytes behind them.
fn segment(elements: Vec<u8>, more: u64) -> Vec<u8> {
  let size = (elements.len() as u64).saturating_add(more);
  let segment = Element::new(SEGMENT, elements).with_size(size);
  [header("matroska"), segment.build().unwrap()].concat()
}

/// The elements of segments that damage ended: ahead of a `Tracks` that the index leads to, which ends with the
/// segment or ahead of its end, and behind a `Tracks`, by an ID, a size and an extent that are none.
fn damaged() -> Vec<Vec<u8>> {
  let index = |start: u64| Element::master(0x114D_9B74, [indexed(TRACKS, start)]).build().unwrap();
  let start = (index(1).len() as u64).saturating_add(1);
  let own = tracks("A_TEST").build().unwrap();
  let information = information_element().build().unwrap();
  let recovered = [index(start), vec![0], own.clone()].concat();
  let open = Element::new(0x1F43_B675, [0xE7, 0x81, 0, 0x00, 1, 2]).with_unknown_size(1);
  let behind = |damage: &[u8]| [&information[..], &own, damage].concat();
  vec![
    recovered.clone(),
    [&recovered[..], &[0; 9]].concat(),
    behind(&[0; 9]),
    behind(&[0x1F, 0x43, 0xB6, 0x75, 0, 1, 2]),
    behind(&[0x1F, 0x43, 0xB6, 0x75, 0x1F, 0xFF, 0xFF, 0xFE, 1, 2]),
    behind(&open.build().unwrap()),
  ]
}

fn causes(report: &MediaReport, part: &Part) -> Vec<ReasonKind> {
  let reasons = report.completeness().reasons().iter();
  let own = reasons.filter(|reason| reason.part() == part && reason.stream().is_none());
  own.map(|reason| reason.reason().kind().clone()).collect()
}

#[test]
fn the_documents_behind_a_damaged_segment_are_found() {
  let next = segment(tracks("A_NEXT").build().unwrap(), 0);
  for elements in damaged() {
    let first = segment(elements, 0);
    for report in everywhere(&first) {
      let report = report.unwrap();
      details(&report);
      assert_eq!(report.size(), Some(first.len() as u64));
      assert_eq!(causes(&report, &Part::Discovery), [ReasonKind::DamagedStructure]);
    }
    for (behind, later) in [
      (next.clone(), 1),
      (next.repeat(2), 2),
      ([vec![0xEC, 0x81, 0], next.clone()].concat(), 1),
    ] {
      for report in everywhere(&[&first[..], &behind].concat()) {
        let report = report.unwrap();
        let further = details(&report).further_segments();
        assert_eq!(further.len(), later);
        let place = first.len() + if behind[0] == 0xEC { 3 } else { 0 };
        assert_eq!(further[0].position().offset(), place as u64);
        assert_eq!(
          causes(&report, &Part::Discovery),
          [ReasonKind::DamagedStructure, ReasonKind::FurtherSegmentsNotExamined]
        );
        assert_eq!(details(&report).track(0).unwrap().codec_identifier(), Some("A_TEST"));
      }
    }
  }
}

#[test]
fn a_repeat_and_other_data_behind_a_damaged_segment_are_told() {
  let repeat = &segment(tracks("A_NEXT").build().unwrap(), 0)[header("matroska").len()..];
  for elements in damaged() {
    let first = segment(elements, 0);
    for report in everywhere(&[&first[..], repeat].concat()) {
      let report = report.unwrap();
      assert!(warns(&report, "matroska.repeated_segment"));
      assert_eq!(details(&report).further_segments(), []);
      assert!(has(&report, &Part::Discovery, &ReasonKind::FurtherSegmentsNotExamined));
    }
    for report in everywhere(&[&first[..], b"trailing words"].concat()) {
      let report = report.unwrap();
      assert!(warns(&report, "matroska.trailing_data"));
      assert_eq!(causes(&report, &Part::Discovery), [ReasonKind::DamagedStructure]);
      details(&report);
    }
  }
}

#[test]
fn a_cut_behind_the_damage_is_told_beside_it() {
  for elements in damaged() {
    for more in [1, 1_000] {
      for report in everywhere(&segment(elements.clone(), more)) {
        let report = report.unwrap();
        for part in PARTS.iter().chain([&Part::Discovery]) {
          let both = [ReasonKind::DamagedStructure, ReasonKind::TruncatedInput];
          assert_eq!(causes(&report, part)[..2], both, "{part:?}");
        }
        assert_eq!(report.media_type(), None);
        details(&report);
      }
    }
  }
}

/// The length of the input says that the segment was cut, whatever stopped the probe ahead of that.
#[test]
fn a_known_length_tells_of_a_cut_beside_every_limit() {
  let elements = [
    information_element().build().unwrap(),
    tracks("A_TEST").build().unwrap(),
    Element::new(0x1254_C367, [0; 20]).build().unwrap(),
  ];
  let (cut, whole) = (segment(elements.concat(), 1_000), segment(elements.concat(), 0));
  let used = probe_bytes(&whole).unwrap().usage().work_units();
  let mut told = 0;
  for units in 1..used {
    let prober = Prober::new().with_limits(Limits::new().with_work_units(units));
    for (bytes, is_cut) in [(&cut, true), (&whole, false)] {
      let Ok(report) = prober.probe_bytes(bytes) else {
        continue;
      };
      details(&report);
      for part in [Part::Discovery, Part::Attachments] {
        let own = causes(&report, &part);
        assert_eq!(own[0], ReasonKind::LimitExhausted);
        assert_eq!(own.contains(&ReasonKind::TruncatedInput), is_cut, "{part:?} at {units}");
      }
      told += 1;
    }
  }
  assert_eq!(told, 12);
}

/// What ends the walk behind the segment took nothing of the segment, whose own parts lack what the damage hid alone.
#[test]
fn what_ends_the_walk_behind_a_damaged_segment_is_of_discovery_alone() {
  let next = segment(tracks("A_NEXT").build().unwrap(), 50);
  for elements in damaged() {
    let first = segment(elements, 0);
    for report in everywhere(&[&first[..], &next].concat()) {
      let report = report.unwrap();
      assert_eq!(details(&report).further_segments().len(), 1);
      assert!(has(&report, &Part::Discovery, &ReasonKind::TruncatedInput));
      for part in &PARTS {
        assert_eq!(causes(&report, part), [ReasonKind::DamagedStructure]);
      }
    }
  }
}

#[test]
fn a_limit_on_the_way_to_the_end_of_a_damaged_segment_is_told() {
  let own = [tracks("A_TEST").build().unwrap(), vec![0; 100_000]].concat();
  let bytes = segment(own, 0);
  let limits = Limits::new().with_bytes_read(70_000);
  let report = Prober::new()
    .with_limits(limits)
    .probe_stream(bytes.as_slice())
    .unwrap();
  let reasons = report.completeness().reasons().iter();
  let read: Vec<&Reason> = reasons
    .filter(|reason| reason.part() == &Part::Discovery)
    .map(PartReason::reason)
    .collect();
  assert_eq!(read[0].kind(), &ReasonKind::DamagedStructure);
  assert_eq!(read[1].limit(), Some(&Limit::BytesRead));
  assert_eq!(read[2].kind(), &ReasonKind::EndOfInputNotObserved);
  details(&report);
}

/// No other document has the tracks of the first one.
#[test]
fn a_damaged_segment_without_tracks_ends_the_probe() {
  let next = segment(tracks("A_NEXT").build().unwrap(), 0);
  let elements = [information_element().build().unwrap(), vec![0; 9]].concat();
  let place = segment(elements.clone(), 0).len() - 9;
  for outcome in everywhere(&[segment(elements, 0), next].concat()) {
    let error = outcome.unwrap_err();
    assert_eq!(error.kind(), &cc_media_probe::ErrorKind::NoStreamInventory);
    assert_eq!(error.reason().unwrap().kind(), &ReasonKind::DamagedStructure);
    assert_eq!(error.offset(), Some(place as u64));
  }
}
