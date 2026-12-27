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

//! A toy walk's streams offered to their header assemblers (plan section 7.4; `docs/design/toy-format.md` section 3):
//! the I/O spike's cases that `docs/design/deferred-cases.md` kept until this task and that a toy walk over bytes in memory shows, a stream that
//! waits through a thousand packets holding one piece, a parser's call within the work units left, and the working
//! memory that a stream's assembler needs; the warning of a malformed header; and, on a forward-only input, a stream
//! whose only header left the window before the walk's end. The cases of a failing source and of the read limit are
//! the prober's (`prober/tests/headers.rs`).

use std::io::Cursor;

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming, ToyRepresentation};

use super::super::{Walk, probe};
use crate::completeness::{HeaderState, Part, Reason, ReasonKind};
use crate::input::tests::run;
use crate::input::{Forward, InternalSource, Memory, Window, WindowSizes};
use crate::model::{Provenance, Size};
use crate::{Error, Limit, Limits, MediaReport, Prober};

/// A setup unit of 320 by 240 with `count` parameters (`docs/design/toy-format.md` section 3.1).
pub(super) fn setup(count: u8) -> Vec<u8> {
  vec![1, 6, 1, 64, 0, 240, count, 0]
}

/// The parameters unit of the one parameter 7.
pub(super) const PARAMETER: [u8; 4] = [2, 2, 0, 7];

/// The bytes of the file of `elements`.
pub(super) fn file(elements: Vec<ToyElement>) -> Vec<u8> {
  elements
    .into_iter()
    .fold(ToyFile::new(), ToyFile::element)
    .build()
    .unwrap()
}

/// The probe of `source` under `limits`, and the walk after it, whose budget holds every charge that it did not
/// return.
pub(super) fn probed_walk<Source: InternalSource>(
  source: &mut Source,
  limits: &Limits,
) -> (Result<MediaReport, Error>, Walk) {
  let prober = Prober::new().with_limits(limits.clone());
  let mut walk = Walk::new(&prober);
  let (outcome, _) = run(probe(source, &prober, None, &mut walk));
  (outcome, walk)
}

/// The report of the file of `elements` in memory under `limits`, whose walk returned every charge.
pub(super) fn reported(elements: Vec<ToyElement>, limits: &Limits) -> MediaReport {
  let (outcome, walk) = probed_walk(&mut Memory::new(&file(elements)), limits);
  assert_eq!(walk.budget.working_memory(), 0);
  outcome.unwrap()
}

/// The state and the reason of each stream's header.
pub(super) fn headers(report: &MediaReport) -> Vec<(HeaderState, Option<Reason>)> {
  report
    .streams()
    .iter()
    .map(|stream| {
      (
        stream.header_status().state().clone(),
        stream.header_status().reason().cloned(),
      )
    })
    .collect()
}

/// The code, the offset and the stream of each diagnostic.
pub(super) fn diagnostics(report: &MediaReport) -> Vec<(String, Option<u64>, Option<usize>)> {
  report
    .diagnostics()
    .iter()
    .map(|diagnostic| {
      (
        diagnostic.code().as_str().to_owned(),
        diagnostic.offset(),
        diagnostic.stream(),
      )
    })
    .collect()
}

#[test]
fn holds_one_piece_for_a_stream_that_waits_through_a_thousand_packets() {
  // Each packet is a payload unit of 30 bytes, which the parser decides by its kind byte: the stream holds one piece
  // however many packets it waits through, so a thousand packets peak where one does (deferred case "A stream that
  // waits holds one piece").
  let payload: Vec<u8> = [&[0, 30][..], &[9; 30]].concat();
  let peak = |packets: usize| {
    let mut elements = vec![ToyElement::toy_stream(1, ToyFraming::Packet)];
    elements.extend((0..packets).map(|_| ToyElement::packet(1, &payload)));
    let report = reported(elements, &Limits::new());
    assert_eq!(
      headers(&report),
      [(
        HeaderState::NotFoundWithinBudget,
        Some(Reason::of_kind(ReasonKind::TruncatedInput))
      )]
    );
    // each element, and the kind byte of each packet, which the parser examined
    let packets = u64::try_from(packets).unwrap();
    assert_eq!(report.usage().work_units(), 1 + 2 * packets);
    report.usage().peak_working_memory()
  };
  assert_eq!(peak(1_000), peak(1));
}

#[test]
fn examines_no_more_bytes_in_a_call_than_the_work_units_left() {
  // Two elements and the twelve bytes of a header: under 5 work units the parser is given the 3 bytes that remain,
  // which decide nothing, and the stream ends with the work units named, all 5 charged; under 14, the header is parsed
  // and nothing is exhausted (deferred case "A parser call within the work units left").
  let elements = || {
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, &[setup(1), PARAMETER.to_vec()].concat()),
    ]
  };
  let short = reported(elements(), &Limits::new().with_work_units(5));
  assert_eq!(
    headers(&short),
    [(
      HeaderState::NotFoundWithinBudget,
      Some(Reason::exhausted(Limit::WorkUnits))
    )]
  );
  assert_eq!(short.usage().work_units(), 5);
  let record = short.completeness().record();
  assert_eq!(record.first_stopped(&Limit::WorkUnits), Some(&Part::Headers));
  let enough = reported(elements(), &Limits::new().with_work_units(14));
  assert_eq!(headers(&enough), [(HeaderState::Parsed, None)]);
  assert!(!enough.completeness().record().exhausted(&Limit::WorkUnits));
  assert!(enough.completeness().is_complete());
}

#[test]
fn ends_a_stream_whose_assembler_the_working_memory_cannot_hold_and_returns_every_charge() {
  // The working memory that the walk peaks at holds the stream's assembler and its bytes, and one byte less ends the
  // stream with the working memory named (deferred case "The continuation within the working memory": the
  // continuation lives in the assembler, which the walk charges once).
  let elements = || {
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, &setup(0)),
    ]
  };
  let whole = reported(elements(), &Limits::new());
  assert_eq!(headers(&whole), [(HeaderState::Parsed, None)]);
  let peak = whole.usage().peak_working_memory();
  let exact = reported(elements(), &Limits::new().with_working_memory(peak));
  assert_eq!(headers(&exact), [(HeaderState::Parsed, None)]);
  let short = reported(elements(), &Limits::new().with_working_memory(peak - 1));
  assert_eq!(
    headers(&short),
    [(
      HeaderState::NotFoundWithinBudget,
      Some(Reason::exhausted(Limit::WorkingMemory))
    )]
  );
  assert!(short.completeness().record().exhausted(&Limit::WorkingMemory));
}

#[test]
fn ends_the_walk_where_its_storage_cannot_hold_the_assembler_that_a_first_packet_brings() {
  // The stream's first packet brings its assembler into the walk's segments, which the walk requires: a working memory
  // that cannot hold the segment ends the walk there with the working memory named, and the stream with it.
  let elements = || {
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, &setup(0)),
    ]
  };
  let peak = reported(elements(), &Limits::new()).usage().peak_working_memory();
  // the segment's 64 assemblers and the 8 bytes that the stream holds
  let segment = 64 * u64::try_from(size_of::<crate::toy::walker::ToyAssembler>()).unwrap();
  let short = reported(elements(), &Limits::new().with_working_memory(peak - 8 - 1));
  assert_eq!(
    headers(&short),
    [(
      HeaderState::NotFoundWithinBudget,
      Some(Reason::exhausted(Limit::WorkingMemory))
    )]
  );
  let record = short.completeness().record();
  assert_eq!(record.first_stopped(&Limit::WorkingMemory), Some(&Part::Discovery));
  assert!(short.usage().peak_working_memory() < peak - segment + 1);
}

#[test]
fn reserves_no_assembler_for_a_stream_whose_limit_holds_no_byte_beside_its_continuation() {
  // A per-stream header limit of 0 ends the stream at its first packet before the walk reserves the segment of 64
  // assemblers, so a working memory of 10,000 bytes, which cannot hold that segment, still walks on to the next
  // declaration (the first finding of the review of plan revision 118).
  let elements = vec![
    ToyElement::toy_stream(1, ToyFraming::Packet),
    ToyElement::packet(1, &setup(0)),
    ToyElement::toy_stream(2, ToyFraming::Packet),
  ];
  assert!(64 * size_of::<crate::toy::walker::ToyAssembler>() > 10_000);
  let limits = Limits::new()
    .with_header_bytes_per_stream(0)
    .with_working_memory(10_000);
  let report = reported(elements, &limits);
  assert_eq!(report.streams().len(), 2);
  assert_eq!(
    headers(&report)[0],
    (
      HeaderState::NotFoundWithinBudget,
      Some(Reason::exhausted(Limit::HeaderBytesPerStream))
    )
  );
  assert!(!report.completeness().record().exhausted(&Limit::WorkingMemory));
}

#[test]
fn reads_a_stream_mode_packet_longer_than_a_piece_a_piece_at_a_time() {
  // A payload unit of 6,000 bytes, with two-byte lengths, and then a setup, in one stream-mode packet: the parser asks
  // for the unit whole, which takes the walk two pieces, and finds the setup after it.
  let unit = [&[0, 0x17, 0x70][..], &[9; 6_000]].concat();
  let report = reported(
    vec![
      ToyElement::stream(1, ToyFraming::Stream, ToyRepresentation::TwoByteLengths, *b"TCOD"),
      ToyElement::packet(1, &[unit, vec![1, 0, 6, 1, 64, 0, 240, 0, 0]].concat()),
    ],
    &Limits::new(),
  );
  assert_eq!(headers(&report), [(HeaderState::Parsed, None)]);
  assert_eq!(report.streams()[0].video().unwrap().coded_size(), Size::new(320, 240));
}

#[test]
fn states_the_coded_size_of_a_header_partially_parsed_by_design() {
  let report = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, &[1, 6, 1, 64, 0, 240, 3, 1]),
    ],
    &Limits::new(),
  );
  assert_eq!(headers(&report), [(HeaderState::PartiallyParsedByDesign, None)]);
  assert_eq!(report.streams()[0].video().unwrap().coded_size(), Size::new(320, 240));
  assert!(report.completeness().is_complete());
}

#[test]
fn warns_of_a_malformed_header_at_the_packet_that_decided_it_with_its_stream() {
  // Parameters before any setup contradict the codec's syntax at their kind byte; the stream's later packet is not
  // offered, and the warning follows the reason (plan Phase 3, task 16).
  let report = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, &PARAMETER),
      ToyElement::packet(1, &setup(0)),
    ],
    &Limits::new(),
  );
  assert_eq!(
    headers(&report),
    [(
      HeaderState::Malformed,
      Some(Reason::of_kind(ReasonKind::DamagedStructure))
    )]
  );
  assert_eq!(
    diagnostics(&report),
    [("toy.malformed_header".to_owned(), Some(27), Some(0))]
  );
  let reasons = report.completeness().reasons();
  assert_eq!(reasons.len(), 1);
  assert_eq!((reasons[0].part(), reasons[0].stream()), (&Part::Headers, Some(0)));
  assert!(report.streams()[0].video().unwrap().coded_size().is_none());
}

#[test]
fn assembles_a_header_that_leaves_a_forward_only_window_before_the_walk_ends() {
  // Streams A, B, A: stream B's only header passes while stream A waits for its parameters, and leaves the window
  // before A's last packet; B's assembler took it as it passed (plan section 7.4, "One traversal feeds every stream").
  let bytes = file(vec![
    ToyElement::toy_stream(1, ToyFraming::Packet),
    ToyElement::toy_stream(2, ToyFraming::Packet),
    ToyElement::packet(1, &setup(1)),
    ToyElement::packet(2, &setup(0)),
    ToyElement::new(*b"JUNK", &[0; 100]),
    ToyElement::packet(1, &PARAMETER),
  ]);
  let sizes = WindowSizes {
    prefix: 16,
    window: 64,
    chunk: 8,
  };
  let mut forward = Window::sized(Forward(Cursor::new(&bytes)), sizes);
  let (outcome, walk) = probed_walk(&mut forward, &Limits::new());
  let report = outcome.unwrap();
  assert_eq!(
    headers(&report),
    [(HeaderState::Parsed, None), (HeaderState::Parsed, None)]
  );
  for stream in report.streams() {
    let video = stream.video().unwrap();
    assert_eq!(
      (video.coded_size(), video.coded_size_provenance()),
      (Size::new(320, 240), Some(&Provenance::Bitstream))
    );
  }
  assert_eq!(walk.budget.working_memory(), 0);
}
