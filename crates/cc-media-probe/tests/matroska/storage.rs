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

//! What a limit of the storage leaves of a copy: the field that it refused is missing, beside each limit that refused
//! one, and everything else is found (plan section 7.5; API section 5.3).

use super::boundaries::warns;
use super::cases::{details, document, information_element, tracks};
use super::copies::discovery;
use cc_media_probe::completeness::{Part, ReasonKind};
use cc_media_probe::{Limit, Limits, MediaReport, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const TRACKS: u32 = 0x1654_AE6B;
const INFORMATION: u32 = 0x1549_A966;

fn limited(bytes: &[u8], limits: &Limits) -> MediaReport {
  Prober::new().with_limits(limits.clone()).probe_bytes(bytes).unwrap()
}

/// The limits that discovery names, each with the stream that it names.
fn refusals(report: &MediaReport) -> Vec<(Limit, Option<usize>)> {
  let reasons = report.completeness().reasons().iter();
  reasons
    .filter(|reason| reason.part() == &Part::Discovery)
    .map(|reason| (reason.reason().limit().unwrap().clone(), reason.stream()))
    .collect()
}

/// An entry of `number` with `fields` behind its own.
fn entry(number: u64, fields: Vec<Element>) -> Element {
  let mut all = vec![
    Element::unsigned(0xD7, number),
    Element::unsigned(0x73C5, number),
    Element::unsigned(0x83, 2),
  ];
  all.extend(fields);
  Element::master(0xAE, all)
}

#[test]
fn a_text_that_does_not_fit_hides_nothing_behind_it() {
  let limits = Limits::new().with_working_memory(10_000);
  let long = || vec![b'x'; 20_000];
  for checked in [false, true] {
    for (identifier, omitted) in [
      (0x7BA9, 0),
      (0x4D80, 0),
      (0x5741, 0),
      (0x003C_83AB, 1),
      (0x003E_83BB, 1),
    ] {
      let mut fields = vec![Element::new(identifier, long())];
      for (other, text) in [(0x7BA9, b"Title"), (0x4D80, b"Muxer"), (0x5741, b"Write")] {
        if other != identifier {
          fields.push(Element::new(other, text));
        }
      }
      let mut information = Element::master(INFORMATION, fields);
      if checked {
        information = information.with_checksum();
      }
      let report = limited(&document(vec![information, tracks("A_TEST")]), &limits);
      assert_eq!(report.streams().len(), 1, "{identifier:x}");
      assert_eq!(refusals(&report), [(Limit::WorkingMemory, None)]);
      let record = report.completeness().record();
      assert!(record.exhausted(&Limit::WorkingMemory));
      assert_eq!(record.omitted_references(), omitted);
      let segment = details(&report);
      let kept = [
        segment.title(),
        segment.muxing_application(),
        segment.writing_application(),
      ];
      assert_eq!(kept.iter().flatten().count(), if omitted == 0 { 2 } else { 3 });
      assert!(!warns(&report, "matroska.checksum_mismatch"));
    }
  }
}

#[test]
fn a_text_of_a_track_that_does_not_fit_belongs_to_its_stream() {
  let limits = Limits::new().with_working_memory(30_000);
  let codec = || Element::new(0x86, b"A_TEST");
  let named = entry(1, vec![Element::new(0x25_8688, vec![b'x'; 40_000]), codec()]);
  let unknown = entry(
    2,
    vec![Element::new(0x86, vec![b'x'; 40_000]), Element::unsigned(0x88, 0)],
  );
  let last = entry(3, vec![codec()]);
  let entries = Element::master(TRACKS, [named, unknown, last]);
  let report = limited(&document(vec![information_element(), entries]), &limits);
  let expected = [(Limit::WorkingMemory, Some(0)), (Limit::WorkingMemory, Some(1))];
  assert_eq!(refusals(&report), expected);
  let segment = details(&report);
  let codecs: Vec<_> = segment.tracks().iter().map(|track| track.codec_identifier()).collect();
  assert_eq!(codecs, [Some("A_TEST"), None, Some("A_TEST")]);
  assert_eq!(segment.track(0).unwrap().codec_name(), None);
  assert_eq!(report.streams()[1].disposition().is_default(), Some(false));
  assert_eq!(report.streams()[1].disposition().is_enabled(), Some(true));
  assert_eq!(report.streams()[2].disposition().is_default(), Some(true));
  let status = report.streams()[1].header_status();
  assert_eq!(status.reason().unwrap().limit(), Some(&Limit::WorkingMemory));
}

#[test]
fn a_text_that_does_not_fit_in_a_copy_that_another_replaces_leaves_nothing() {
  let limits = Limits::new().with_working_memory(10_000);
  let first = Element::master(INFORMATION, [Element::new(0x7BA9, vec![b'x'; 20_000])]);
  let bytes = document(vec![tracks("A_TEST"), first, information_element().with_checksum()]);
  let report = limited(&bytes, &limits);
  assert_eq!(details(&report).title(), Some("One"));
  assert!(report.completeness().is_complete());
  assert!(!report.completeness().record().exhausted(&Limit::WorkingMemory));
}

#[test]
fn each_limit_that_refused_a_field_is_told() {
  // The retained data has no room for the title, and the working memory none for the rest of the padded text.
  let information = Element::master(
    INFORMATION,
    [
      Element::new(0x7BA9, vec![b'x'; 5_000]),
      Element::new(0x4D80, [&b"Mux"[..], &[0; 9_000]].concat()),
      Element::new(0x5741, b"Write"),
    ],
  );
  let limits = Limits::new().with_working_memory(8_000).with_retained_data(8_000);
  let report = limited(&document(vec![tracks("A_TEST"), information]), &limits);
  let both = [Limit::RetainedData, Limit::WorkingMemory];
  assert_eq!(refusals(&report), both.clone().map(|limit| (limit, None)));
  assert_eq!(details(&report).writing_application(), Some("Write"));
  for limit in &both {
    assert!(report.completeness().record().exhausted(limit));
  }
  let entries = Element::master(
    TRACKS,
    [entry(
      1,
      vec![
        Element::new(0x86, vec![b'x'; 3_000]),
        Element::new(0x25_8688, [&b"Name"[..], &[0; 13_000]].concat()),
      ],
    )],
  );
  let limits = limits.with_working_memory(12_000).with_retained_data(6_000);
  let report = limited(&document(vec![entries]), &limits);
  assert_eq!(refusals(&report), both.map(|limit| (limit, Some(0))));
  details(&report);
}

#[test]
fn an_extension_name_that_does_not_fit_stops_nothing() {
  let head = Element::master(
    0x1A45_DFA3,
    [
      Element::new(0x4282, b"matroska"),
      Element::master(
        0x4281,
        [Element::new(0x4283, vec![b'x'; 20_000]), Element::unsigned(0x4284, 1)],
      ),
    ],
  );
  let body = Element::master(0x1853_8067, [information_element(), tracks("A_TEST")]);
  let bytes = [head.build().unwrap(), body.build().unwrap()].concat();
  let report = limited(&bytes, &Limits::new().with_working_memory(10_000));
  assert_eq!(report.streams().len(), 1);
  assert_eq!(discovery(&report), Vec::<(ReasonKind, Option<usize>)>::new());
  assert!(!report.completeness().record().exhausted(&Limit::WorkingMemory));
  details(&report);
}

#[test]
fn a_family_that_does_not_fit_hides_nothing_behind_it() {
  let mut fields: Vec<Element> = (1..=100).map(|family| Element::new(0x4444, [family; 16])).collect();
  fields.extend([
    Element::new(0x7BA9, b"Title"),
    Element::new(0x4D80, b"Muxer"),
    Element::new(0x5741, b"Write"),
    Element::new(0x4489, 1250.5_f64.to_be_bytes()),
  ]);
  let bytes = document(vec![tracks("A_TEST"), Element::master(INFORMATION, fields)]);
  let all = limited(&bytes, &Limits::new());
  assert_eq!(details(&all).segment_families().len(), 100);
  // The list has room for a power of two, and none for twice as many.
  let report = limited(&bytes, &Limits::new().with_working_memory(5_000));
  let segment = details(&report);
  assert_eq!(segment.segment_families(), &details(&all).segment_families()[..32]);
  assert_eq!(
    (segment.title(), segment.writing_application()),
    (Some("Title"), Some("Write"))
  );
  assert_eq!(segment.track(0).unwrap().codec_identifier(), Some("A_TEST"));
  assert_eq!(report.duration(), all.duration());
  assert_eq!(refusals(&report), [(Limit::WorkingMemory, None)]);
}
