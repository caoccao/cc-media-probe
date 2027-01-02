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

//! Streams of a toy file without a header (plan section 7.4, "A stream without a header"; the maintainer's choices at
//! the gate review of revision 370 of the plan): final where the walk examined every place that could hold a packet up
//! to the input's end, and otherwise with what kept such a place from it, a limit, the input's cut or damage, that of
//! one stream's own packets among it (the review of revision 371).

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFraming};

#[cfg(all(feature = "zlib", not(fuzzing)))]
use super::compressed_headers::wrong_checksum;
use super::headers::{PARAMETER, diagnostics, file, headers, probed_walk, reported, setup};
use crate::completeness::{HeaderState, Identification, Part, Reason, ReasonKind};
use crate::input::Memory;
use crate::{Limit, Limits, MediaReport};

/// A payload unit of two bytes.
const PAYLOAD: [u8; 4] = [0, 2, 9, 9];

/// A stream that no packet reaches, one whose packets hold payload alone and one with a header.
fn elements() -> Vec<ToyElement> {
  vec![
    ToyElement::toy_stream(1, ToyFraming::Packet),
    ToyElement::toy_stream(2, ToyFraming::Packet),
    ToyElement::toy_stream(3, ToyFraming::Stream),
    ToyElement::packet(2, &PAYLOAD),
    ToyElement::packet(3, &[setup(1), PARAMETER.to_vec()].concat()),
    ToyElement::packet(2, &PAYLOAD),
  ]
}

/// The state of each stream's header, with its identification.
fn identifications(report: &MediaReport) -> Vec<(HeaderState, Option<Identification>)> {
  let statuses = report.streams().iter().map(crate::Stream::header_status);
  statuses
    .map(|status| (status.state().clone(), status.identification().cloned()))
    .collect()
}

/// The stream and the reason of each shortfall of the headers.
fn shortfalls(report: &MediaReport) -> Vec<(Option<usize>, Reason)> {
  let reasons = report.completeness().reasons().iter();
  reasons
    .filter(|reason| reason.part() == &Part::Headers)
    .map(|reason| (reason.stream(), reason.reason().clone()))
    .collect()
}

/// The code of each diagnostic.
fn codes(report: &MediaReport) -> Vec<String> {
  diagnostics(report).into_iter().map(|(code, ..)| code).collect()
}

/// The declaration of a stream of `framing` whose packets are compressed.
#[cfg(feature = "zlib")]
fn compressed(number: u8, framing: ToyFraming) -> ToyElement {
  let representation = cc_media_probe_testkit::builder::toy::ToyRepresentation::OneByteLengths;
  ToyElement::compressed_stream(number, framing, representation, *b"TCOD")
}

#[test]
fn streams_without_a_header_leave_a_whole_file_complete() {
  let report = reported(elements(), &Limits::new());
  assert_eq!(
    identifications(&report),
    [
      (HeaderState::Identified, Some(Identification::NoPackets)),
      (HeaderState::Identified, Some(Identification::NoHeader)),
      (HeaderState::Parsed, None),
    ]
  );
  assert!(report.completeness().is_complete());
  assert_eq!(report.completeness().reasons(), []);
  assert_eq!(diagnostics(&report), []);
}

#[test]
fn what_kept_the_walk_from_a_packet_names_the_header_that_it_did_not_find() {
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  let bytes = file(elements());
  let (cut, _) = probed_walk(&mut Memory::new(&bytes[..bytes.len() - 1]), &Limits::new());
  // one work unit for each element but the last, and for each byte that the parsers examined
  let whole = reported(elements(), &Limits::new()).usage().work_units();
  let limited = reported(elements(), &Limits::new().with_work_units(whole - 2));
  for (report, reason) in [
    (cut.unwrap(), truncated),
    (limited, Reason::exhausted(Limit::WorkUnits)),
  ] {
    assert_eq!(
      headers(&report),
      [
        (HeaderState::NotFoundWithinBudget, Some(reason.clone())),
        (HeaderState::NotFoundWithinBudget, Some(reason.clone())),
        (HeaderState::Parsed, None),
      ]
    );
    assert_eq!(
      shortfalls(&report),
      [(Some(0), reason.clone()), (Some(1), reason.clone())]
    );
    assert!(!report.completeness().is_complete());
  }
}

#[test]
fn a_list_beyond_the_nesting_limit_could_hold_the_packet_and_names_the_limit() {
  // The walk goes on behind the list to the input's clean end, and the packet in it is the stream's only one.
  let nested = || {
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::list(vec![ToyElement::packet(1, &setup(0))]),
      ToyElement::title("After"),
    ]
  };
  assert_eq!(
    headers(&reported(nested(), &Limits::new())),
    [(HeaderState::Parsed, None)]
  );
  let limit = Reason::exhausted(Limit::NestingDepth);
  let report = reported(nested(), &Limits::new().with_nesting_depth(0));
  assert_eq!(
    headers(&report),
    [(HeaderState::NotFoundWithinBudget, Some(limit.clone()))]
  );
  assert_eq!(shortfalls(&report), [(Some(0), limit)]);
  let record = report.completeness().record();
  assert_eq!(record.first_stopped(&Limit::NestingDepth), Some(&Part::Discovery));
}

#[test]
fn a_damaged_place_could_hold_the_packet_and_leaves_the_header_malformed() {
  // An element of the list states more bytes than the list has, so the walk leaves the list and goes on behind it. The
  // warning is that of the damage, and none is of a header that no byte showed malformed.
  let damaged = Reason::of_kind(ReasonKind::DamagedStructure);
  let overrun = ToyElement::packet(1, &setup(0)).with_length(200);
  let report = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::toy_stream(2, ToyFraming::Packet),
      ToyElement::packet(2, &setup(0)),
      ToyElement::list(vec![overrun]),
      ToyElement::title("After"),
    ],
    &Limits::new(),
  );
  assert_eq!(
    headers(&report),
    [
      (HeaderState::Malformed, Some(damaged.clone())),
      (HeaderState::Parsed, None)
    ]
  );
  assert_eq!(shortfalls(&report), [(Some(0), damaged)]);
  assert_eq!(codes(&report), ["toy.element_overruns_parent"]);
}

#[test]
fn a_packet_ahead_of_its_declaration_could_hold_the_header_and_leaves_it_malformed() {
  // The format declares a stream ahead of its packets, so the walk passes over the packet with a warning. The stream
  // declared behind it has that packet, so it is no stream without one, whether or not a later packet comes (the review
  // of plan revision 371).
  let damaged = Reason::of_kind(ReasonKind::DamagedStructure);
  let ahead = |framing, later: Vec<ToyElement>| {
    let mut elements = vec![
      ToyElement::title("Before"),
      ToyElement::packet(1, &setup(0)),
      ToyElement::toy_stream(1, framing),
      ToyElement::toy_stream(2, framing),
    ];
    elements.extend(later);
    elements
  };
  for framing in [ToyFraming::Packet, ToyFraming::Stream] {
    for later in [vec![], vec![ToyElement::packet(1, &PAYLOAD)]] {
      let report = reported(ahead(framing, later), &Limits::new());
      assert_eq!(
        headers(&report),
        [
          (HeaderState::Malformed, Some(damaged.clone())),
          (HeaderState::Identified, None),
        ]
      );
      assert_eq!(shortfalls(&report), [(Some(0), damaged.clone())]);
      assert!(!report.completeness().is_complete());
      assert_eq!(codes(&report), ["toy.undeclared_stream"]);
    }
    // A header that a later packet gives stands, and nothing of the stream is missing then.
    let found = reported(ahead(framing, vec![ToyElement::packet(1, &setup(0))]), &Limits::new());
    assert_eq!(headers(&found)[0], (HeaderState::Parsed, None));
    assert!(found.completeness().is_complete());
  }
  // A list beyond the nesting limit could hold a packet of any stream, and the limit counts before the lost packet,
  // whichever the walk met first.
  let limit = Reason::exhausted(Limit::NestingDepth);
  let nested = ahead(
    ToyFraming::Packet,
    vec![ToyElement::list(vec![ToyElement::title("Within")])],
  );
  let report = reported(nested, &Limits::new().with_nesting_depth(0));
  assert_eq!(
    headers(&report),
    [
      (HeaderState::NotFoundWithinBudget, Some(limit.clone())),
      (HeaderState::NotFoundWithinBudget, Some(limit)),
    ]
  );
}

#[test]
fn an_empty_packet_is_a_packet_without_a_header_in_either_framing() {
  for framing in [ToyFraming::Packet, ToyFraming::Stream] {
    let elements = vec![ToyElement::toy_stream(1, framing), ToyElement::packet(1, &[])];
    assert_eq!(
      identifications(&reported(elements, &Limits::new())),
      [(HeaderState::Identified, Some(Identification::NoHeader))],
      "{framing:?}"
    );
  }
}

#[test]
fn a_header_that_the_packets_begin_and_break_off_is_cut_short_in_a_whole_file() {
  let report = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, &setup(1)),
      ToyElement::packet(1, &PAYLOAD),
    ],
    &Limits::new(),
  );
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  assert_eq!(
    headers(&report),
    [(HeaderState::PartiallyParsedForLackOfBytes, Some(truncated))]
  );
}

#[cfg(feature = "zlib")]
#[test]
fn a_damaged_packet_is_the_damage_of_its_own_stream_alone() {
  // Two bytes that no zlib stream starts with: nothing of the packet inflates, so it could hold the header, while the
  // other stream has no packet at all.
  let compressed = |number| compressed(number, ToyFraming::Packet);
  let report = reported(
    vec![compressed(1), compressed(2), ToyElement::packet(1, &[0xff, 0xff])],
    &Limits::new(),
  );
  assert_eq!(
    identifications(&report),
    [
      (HeaderState::Malformed, None),
      (HeaderState::Identified, Some(Identification::NoPackets)),
    ]
  );
  assert_eq!(codes(&report), ["toy.bad_body"]);
}

#[cfg(all(feature = "zlib", not(fuzzing)))]
#[test]
fn damage_behind_what_the_parser_needed_of_a_packet_hides_nothing_from_its_stream() {
  // A packet of one payload unit, whose kind byte alone says in packet mode that it holds no header, and whose checksum
  // is wrong. The inflate gives a short one whole in the step that finds the damage and a long one in several, of which
  // the first ends the packet: neither hides a byte that the parser wanted (the review of plan revision 371). In stream
  // mode the bytes behind the damage are the stream's next, so the same packets leave the header malformed.
  let report = |framing, length: u8| {
    let unit = [&[0, length][..], &vec![9; usize::from(length)]].concat();
    let units = unit.repeat(2);
    reported(
      vec![compressed(1, framing), ToyElement::packet(1, &wrong_checksum(&units))],
      &Limits::new(),
    )
  };
  for length in [0, 1, 100, 200, 250] {
    let packets = report(ToyFraming::Packet, length);
    assert_eq!(
      identifications(&packets),
      [(HeaderState::Identified, Some(Identification::NoHeader))],
      "{length}"
    );
    assert!(packets.completeness().is_complete());
    let stream = report(ToyFraming::Stream, length);
    assert_eq!(identifications(&stream), [(HeaderState::Malformed, None)], "{length}");
    assert_eq!(codes(&stream), ["toy.bad_body"]);
  }
  // A packet whose bytes end at a unit's boundary, or within a unit, before its damage could go on with a header.
  for (bytes, state) in [
    (vec![], HeaderState::Malformed),
    (setup(1), HeaderState::PartiallyParsedForLackOfBytes),
    (setup(1)[..3].to_vec(), HeaderState::Malformed),
  ] {
    let packet = ToyElement::packet(1, &wrong_checksum(&bytes));
    let report = reported(vec![compressed(1, ToyFraming::Packet), packet], &Limits::new());
    assert_eq!(identifications(&report), [(state, None)], "{bytes:02x?}");
  }
}
