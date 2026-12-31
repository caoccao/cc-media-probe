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

//! The measured peak of Matroska probes, and the memory that each report leaves alive, held to the usage that the
//! report states. The peak alone would hide a charge that is missing for each track behind a large input buffer, and
//! what is left alone would hide a copy that the walk gave up, as the review of plan revision 307 found of two titles.

use super::measured::{ALLOCATOR, Measured, OVERHEAD, usage};
use cc_media_probe::details::{FormatDetails, MatroskaDetails, MatroskaTrackDetails};
use cc_media_probe::{Limits, MediaReport, Prober};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const INFORMATION: u32 = 0x1549_A966;
const TRACKS: u32 = 0x1654_AE6B;
const LARGE: usize = 1_000_000;

fn tracks(count: u64, codec: &[u8]) -> Element {
  let entries = (1..=count)
    .map(|number| {
      Element::master(
        0xAE,
        [
          Element::unsigned(0xD7, number),
          Element::unsigned(0x73C5, number),
          Element::unsigned(0x83, 2),
          Element::new(0x86, codec),
        ],
      )
    })
    .collect::<Vec<_>>();
  Element::master(TRACKS, entries)
}

fn information(fields: Vec<Element>) -> Element {
  Element::master(INFORMATION, fields)
}

fn title(length: usize) -> Element {
  Element::new(0x7BA9, vec![b'x'; length])
}

fn families(count: usize) -> Vec<Element> {
  vec![Element::new(0x4444, [1; 16]); count]
}

fn details(report: &MediaReport) -> Option<&MatroskaDetails> {
  match report.format_details() {
    Some(FormatDetails::Matroska(segment)) => Some(segment),
    _ => None,
  }
}

/// The probe of a segment of `children` under `limits`, and the memory that its report leaves alive, which has to be
/// what `shows` says that its workload gives.
fn probe(
  name: &'static str,
  limits: &Limits,
  children: Vec<Element>,
  shows: impl Fn(&MediaReport) -> bool,
) -> (Measured, u64) {
  let header = Element::master(0x1A45_DFA3, [Element::new(0x4282, b"matroska")]);
  let segment = Element::master(0x1853_8067, children);
  let bytes = [header.build().unwrap_or_default(), segment.build().unwrap_or_default()].concat();
  let prober = Prober::new().with_limits(limits.clone());
  let before = ALLOCATOR.current_usage();
  ALLOCATOR.reset_peak_usage();
  let result = prober.probe_bytes(&bytes);
  let live = ALLOCATOR.current_usage().saturating_sub(before);
  let peak = ALLOCATOR.peak_usage().saturating_sub(before);
  let usage = usage(&result);
  assert!(result.as_ref().is_ok_and(shows), "{name}");
  let live = u64::try_from(live).unwrap_or(u64::MAX);
  assert!(live <= usage.retained_data().saturating_add(OVERHEAD), "{name}: {live}");
  let measured = Measured {
    name,
    peak: u64::try_from(peak).unwrap_or(u64::MAX),
    usage,
    limits: limits.clone(),
  };
  (measured, live)
}

/// Copies of which the report keeps one, in shapes whose peak lies in different places: equal ones, a small one after
/// a large one, whose memory nothing that stays pays for, and one whose neighbor was replaced before.
fn copies() -> Vec<Measured> {
  let limits = Limits::new();
  let large = || information(vec![title(LARGE)]);
  let many = || information(families(20_000));
  let one = || tracks(1, b"A_TEST");
  let titled = |length: usize| {
    move |report: &MediaReport| details(report).and_then(MatroskaDetails::title).map(str::len) == Some(length)
  };
  let mut measured = Vec::new();
  for (first, second, length) in [
    (large(), large(), LARGE),
    (large(), large().with_checksum(), LARGE),
    (large(), information(vec![title(3)]).with_checksum(), 3),
    (many(), large().with_checksum(), LARGE),
  ] {
    measured.push(
      probe(
        "two copies of Info",
        &limits,
        vec![one(), first, second],
        titled(length),
      )
      .0,
    );
  }
  let children = vec![
    tracks(4_000, b"A_TEST"),
    large(),
    information(vec![title(LARGE)]).with_checksum(),
    one().with_checksum(),
  ];
  measured.push(probe("copies of both", &limits, children, titled(LARGE)).0);
  // Each malformed name is a record of its own beside its bytes, which no report ever takes over. Diagnostics that the
  // report keeps would hide what is missing.
  let named =
    (1..=2_049).map(|number| Element::master(0xAE, [Element::unsigned(0xD7, number), Element::new(0x25_8688, [0xFF])]));
  let children = vec![
    Element::master(TRACKS, named.collect::<Vec<_>>()),
    one().with_checksum(),
  ];
  let limits = Limits::new().with_working_memory(4_000_000).with_diagnostics(0);
  let single = |report: &MediaReport| report.streams().len() == 1;
  measured.push(probe("malformed names", &limits, children, single).0);
  // A large discarded list contributes only to the peak. A selected one
  // also has to pay for its spare capacity after the report takes it over.
  let noted = || {
    let entry = Element::master(0xAE, vec![Element::new(0x6FAB, []); 10_000]);
    Element::master(TRACKS, [entry])
  };
  for (first, last, expected) in [(noted(), one(), 0), (one(), noted(), 10_000)] {
    let copies = vec![first, last.with_checksum()];
    let selected = |report: &MediaReport| {
      let track = details(report).and_then(|segment| segment.track(0));
      track.is_some_and(|track| track.version_notes().len() == expected)
    };
    measured.push(probe("track version notes", &limits, copies, selected).0);
  }
  measured
}

/// What one more field leaves alive is at most what it costs: the reference of a linked segment, whose list once had
/// room for four, and the exact values of a duration beyond every exact range, with their inputs.
fn added_fields() {
  let limits = Limits::new();
  let named = || {
    vec![
      Element::new(0x4D80, b"Mux"),
      Element::new(0x5741, b"Write"),
      Element::new(0x7BA9, b"Title"),
    ]
  };
  let sample = |extra: Vec<Element>| {
    let fields = named().into_iter().chain(extra).collect();
    probe(
      "one more field",
      &limits,
      vec![tracks(1, b"A_TEST"), information(fields)],
      |report| report.streams().len() == 1,
    )
  };
  let (plain, alive) = sample(Vec::new());
  for extra in [
    vec![Element::new(0x003C_83AB, b"a.b")],
    vec![Element::new(0x003C_83AB, b"a.b"), Element::new(0x003E_B923, [1; 16])],
    vec![Element::new(0x4489, f64::MAX.to_be_bytes())],
    families(1),
    families(5),
  ] {
    let (more, more_alive) = sample(extra);
    let charged = more.usage.retained_data().saturating_sub(plain.usage.retained_data());
    assert!(
      more_alive.saturating_sub(alive) <= charged,
      "{} bytes alive for {charged}",
      more_alive.saturating_sub(alive)
    );
  }
}

/// Every Matroska probe under measure.
pub(super) fn measured() -> Vec<Measured> {
  let defaults = Limits::new();
  added_fields();
  let counts = |streams: usize, families: usize| {
    move |report: &MediaReport| {
      report.streams().len() == streams
        && details(report).is_some_and(|segment| segment.segment_families().len() == families)
    }
  };
  let few = Limits::new().with_working_memory(1_100_000);
  let children = vec![tracks(1, b"A_TEST"), information(families(10_000))];
  let room = Limits::new().with_working_memory(2_100_000);
  let mut measured = vec![
    probe("10,000 families", &room, children, counts(1, 10_000)).0,
    probe(
      "4,000 tracks",
      &Limits::new().with_working_memory(8_000_000),
      vec![tracks(4_000, b"A_TEST")],
      counts(4_000, 0),
    )
    .0,
    // A long text is read into the buffer that the report keeps.
    probe(
      "a long title",
      &few,
      vec![tracks(1, b"A_TEST"), information(vec![title(LARGE)])],
      |report| details(report).is_some_and(|segment| segment.title().is_some_and(|title| title.len() == LARGE)),
    )
    .0,
  ];
  // A damaged byte of a CodecID is three of its text, which the stream and the track's details hold each, and the
  // details keep the byte itself, beside the buffer that all of them were read into.
  let damaged = vec![0xff; LARGE];
  for (retained, length) in [(20_000, None), (defaults.retained_data(), Some(3 * LARGE))] {
    let limits = Limits::new()
      .with_retained_data(retained)
      .with_working_memory(8_100_000);
    measured.push(
      probe("a damaged codec", &limits, vec![tracks(1, &damaged)], |report| {
        let raw = report
          .stream(0)
          .and_then(|stream| stream.codec().raw_identifiers().first());
        let track = details(report).and_then(|segment| segment.track(0));
        let data = track.and_then(MatroskaTrackDetails::codec_identifier_data);
        raw.map(|raw| raw.value().len()) == length && data.map(|data| data.len().saturating_mul(3)) == length
      })
      .0,
    );
  }
  measured.extend(copies());
  measured
}
