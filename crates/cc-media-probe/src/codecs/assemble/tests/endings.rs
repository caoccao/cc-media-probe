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

//! How a stream's search ends without a final outcome (plan section 7.4, "End of input, limits"; `api.md` section
//! 5.4): the end of the stream, which a stream-mode parser is told of once, a source that failed before the stream's
//! turn or after it, a walk that examined every place up to the input's end, and the header status of each ending.

use super::super::{Assembled, Framing, SearchEnd};
use super::support::{Ending, Toy, fields, offer_packet, offer_stream, parameters, parsed, payload, setup, toy};
use crate::completeness::{HeaderState, Identification, Reason, ReasonKind};
use crate::input::Budget;
use crate::{Limit, Limits};

/// The ending of a search that `reason` ended, after a field where `fields` says so, of a stream whose turn came.
fn ended(kind: ReasonKind, fields: bool) -> Ending {
  Ending::Ended {
    reason: Reason::of_kind(kind),
    fields,
    attempted: true,
  }
}

#[test]
fn ends_partially_parsed_where_the_stream_ends_after_its_setup_and_not_found_before() {
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  let mut budget = Budget::new(&Limits::new());
  let mut stream = toy(Framing::Stream);
  offer_stream(&mut stream, &mut budget, &[setup(1), payload(2)].concat(), &[]);
  stream.finish(&mut budget, &truncated);
  assert_eq!(stream.ending(), Some(&ended(ReasonKind::TruncatedInput, true)));
  assert_eq!(stream.status().state(), &HeaderState::PartiallyParsedForLackOfBytes);
  assert_eq!(stream.status().reason(), Some(&truncated));
  let mut payload_only = toy(Framing::Stream);
  offer_stream(&mut payload_only, &mut budget, &payload(2), &[]);
  payload_only.finish(&mut budget, &truncated);
  assert_eq!(payload_only.status().state(), &HeaderState::NotFoundWithinBudget);
  let mut packets = toy(Framing::Packet);
  offer_packet(&mut packets, &mut budget, &setup(2), &[]);
  packets.finish(&mut budget, &truncated);
  assert_eq!(packets.ending(), Some(&ended(ReasonKind::TruncatedInput, true)));
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn tells_the_parser_once_that_the_stream_ended_and_keeps_what_it_then_establishes() {
  // A stream-mode setup whose parameters the stream's end leaves out: the last call, told of the end, gives no
  // outcome of its own in the toy codec, whose stream mode never calls running out of bytes malformed, and the search
  // ends for lack of bytes with the setup kept.
  let mut budget = Budget::new(&Limits::new());
  let mut stream = toy(Framing::Stream);
  offer_stream(
    &mut stream,
    &mut budget,
    &[setup(2), parameters(&[1, 2])[..3].to_vec()].concat(),
    &[],
  );
  let before = budget.usage().work_units();
  stream.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  assert_eq!(budget.usage().work_units(), before + 3);
  assert_eq!(stream.established().setup, Some(fields(2)));
  stream.finish(&mut budget, &Reason::exhausted(Limit::WorkUnits));
  assert_eq!(stream.ending(), Some(&ended(ReasonKind::TruncatedInput, true)));
  let mut limited = toy(Framing::Stream);
  offer_stream(&mut limited, &mut budget, &setup(2), &[]);
  let before = budget.usage().work_units();
  limited.finish(&mut budget, &Reason::exhausted(Limit::BytesRead));
  assert_eq!(budget.usage().work_units(), before);
}

#[test]
fn ends_a_stream_that_a_source_failure_stops_by_how_far_its_turn_came() {
  let failed = Reason::of_kind(ReasonKind::SourceFailed);
  let mut budget = Budget::new(&Limits::new());
  let mut not_begun = toy(Framing::Packet);
  not_begun.finish(&mut budget, &failed);
  assert_eq!(not_begun.status().state(), &HeaderState::NotAttempted);
  assert_eq!(not_begun.status().reason(), Some(&failed));
  let mut payload_only = toy(Framing::Packet);
  offer_packet(&mut payload_only, &mut budget, &payload(3), &[]);
  payload_only.finish(&mut budget, &failed);
  assert_eq!(payload_only.status().state(), &HeaderState::NotFoundWithinBudget);
  let mut cut = toy(Framing::Packet);
  let packet = [setup(1), parameters(&[7])].concat();
  assert!(cut.start_packet(&mut budget, Some(packet.len())));
  assert!(cut.offer(&mut budget, &mut crate::input::NoOptionalMemory, &packet[..9], false));
  cut.finish(&mut budget, &failed);
  assert_eq!(cut.status().state(), &HeaderState::PartiallyParsedForLackOfBytes);
  // A limit that ended the walk before the stream's turn finds no header, which is no source failure's "not
  // attempted".
  let mut waiting = toy(Framing::Packet);
  waiting.finish(&mut budget, &Reason::exhausted(Limit::WorkUnits));
  assert_eq!(waiting.status().state(), &HeaderState::NotFoundWithinBudget);
  assert_eq!(toy(Framing::Packet).status().state(), &HeaderState::NotAttempted);
}

#[test]
fn a_header_whose_fields_the_report_cannot_keep_falls_short_unless_it_did_already() {
  // Each final state becomes one cut short by the limit that refused the fields, so that no report without them is
  // complete, and each other keeps its own reason (`api.md` section 5.4; the review of revision 243 of plan Phase 4,
  // task 8).
  let lost = Reason::exhausted(Limit::RetainedData);
  for read in [
    Assembled::Parsed('h'),
    Assembled::PartiallyParsedByDesign('p'),
    Assembled::UnsupportedVersion,
  ] {
    assert!(read.status().is_final());
    let status = read.not_kept(Limit::RetainedData).status();
    assert_eq!(status.state(), &HeaderState::PartiallyParsedForLackOfBytes);
    assert_eq!((status.reason(), status.is_final()), (Some(&lost), false));
  }
  let cut = |fields| Assembled::Ended {
    reason: Reason::exhausted(Limit::WorkUnits),
    fields,
    attempted: true,
  };
  // A stream without a header gave no field to refuse.
  let without = |packets| Assembled::Absent { packets };
  for short in [
    Assembled::<char, char>::Malformed,
    Assembled::Unreachable,
    without(true),
    without(false),
    cut(true),
    cut(false),
  ] {
    assert_eq!(short.clone().not_kept(Limit::RetainedData), short);
  }
}

#[test]
fn gives_a_malformed_header_its_reason_and_a_parsed_one_none() {
  let mut budget = Budget::new(&Limits::new());
  let mut malformed = toy(Framing::Packet);
  offer_packet(&mut malformed, &mut budget, &[2, 0], &[]);
  assert_eq!(malformed.status().state(), &HeaderState::Malformed);
  assert_eq!(
    malformed.status().reason(),
    Some(&Reason::of_kind(ReasonKind::DamagedStructure))
  );
  let mut by_design = toy(Framing::Packet);
  let flagged = cc_media_probe_testkit::builder::toy::toy_setup_body(320, 240, 3, 1);
  offer_packet(&mut by_design, &mut budget, &[&[1, 6][..], &flagged].concat(), &[]);
  assert_eq!(by_design.status().state(), &HeaderState::PartiallyParsedByDesign);
  assert_eq!(by_design.status().reason(), None);
  assert_eq!(budget.working_memory(), 0);
}

/// A stream of `framing` that was offered `bytes`, one packet of them in packet mode, or nothing where none are given.
fn offered(framing: Framing, budget: &mut Budget, bytes: Option<&[u8]>) -> Toy {
  let mut stream = toy(framing);
  match (framing, bytes) {
    (_, None) => false,
    (Framing::Packet, Some(bytes)) => offer_packet(&mut stream, budget, bytes, &[]),
    (Framing::Stream, Some(bytes)) => offer_stream(&mut stream, budget, bytes, &[]),
  };
  stream
}

#[test]
fn a_stream_without_a_header_ends_final_where_every_place_was_examined() {
  // The maintainer's choice at the gate review of plan revision 370: nothing was cut short.
  for (framing, bytes, packets) in [
    (Framing::Packet, None, false),
    (Framing::Packet, Some(payload(2)), true),
    (Framing::Packet, Some(Vec::new()), true),
    (Framing::Stream, None, false),
    (Framing::Stream, Some(payload(2)), true),
    // A packet without a byte is a packet in either framing (the review of plan revision 371).
    (Framing::Stream, Some(Vec::new()), true),
  ] {
    let mut budget = Budget::new(&Limits::new());
    let mut stream = offered(framing, &mut budget, bytes.as_deref());
    stream.finish_at(&mut budget, &SearchEnd::Examined);
    assert_eq!(stream.ending(), Some(&Assembled::Absent { packets }), "{framing:?}");
    let identification = if packets {
      Identification::NoHeader
    } else {
      Identification::NoPackets
    };
    assert_eq!(stream.status().identification(), Some(&identification));
    assert!(stream.status().is_final());
    assert_eq!(budget.working_memory(), 0);
  }
}

#[test]
fn a_header_that_began_and_breaks_off_was_cut_short_wherever_the_search_ends() {
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  for (framing, bytes, fields) in [
    (Framing::Packet, setup(1), true),
    (Framing::Stream, setup(1), true),
    (Framing::Stream, setup(1)[..5].to_vec(), false),
  ] {
    let mut budget = Budget::new(&Limits::new());
    let mut stream = offered(framing, &mut budget, Some(&bytes));
    stream.finish_at(&mut budget, &SearchEnd::Examined);
    assert_eq!(stream.ending(), Some(&ended(ReasonKind::TruncatedInput, fields)));
    assert_eq!(stream.status().reason(), Some(&truncated));
  }
}

#[test]
fn a_header_that_damage_kept_from_the_walk_is_malformed_unless_a_field_was_read() {
  let damaged = Reason::of_kind(ReasonKind::DamagedStructure);
  for (bytes, fields) in [
    (None, false),
    (Some(payload(2)), false),
    (Some(setup(1)[..5].to_vec()), false),
    (Some(setup(1)), true),
  ] {
    let mut budget = Budget::new(&Limits::new());
    let mut stream = offered(Framing::Stream, &mut budget, bytes.as_deref());
    stream.finish_at(&mut budget, &SearchEnd::Damaged);
    if fields {
      assert_eq!(stream.ending(), Some(&ended(ReasonKind::TruncatedInput, true)));
      continue;
    }
    assert_eq!(stream.ending(), Some(&Assembled::Unreachable));
    assert_eq!(stream.status().state(), &HeaderState::Malformed);
    assert_eq!(stream.status().reason(), Some(&damaged));
  }
}

#[test]
fn a_packet_lost_to_damage_is_the_damage_of_its_own_stream_alone() {
  // A header found stands beside the loss, and a stream that lost nothing ends as the walk's end says.
  for (bytes, lost, expected) in [
    (payload(2), true, Assembled::Unreachable),
    (payload(2), false, Assembled::Absent { packets: true }),
    (setup(0), true, parsed(0, 0)),
  ] {
    let mut budget = Budget::new(&Limits::new());
    let mut stream = offered(Framing::Packet, &mut budget, Some(&bytes));
    stream.finish_at(&mut budget, SearchEnd::Examined.for_stream(lost));
    assert_eq!(stream.ending(), Some(&expected));
  }
  // A place that could hold a packet of any stream, which a limit or a cut kept from the walk, counts before it.
  for end in [
    SearchEnd::Damaged,
    SearchEnd::Stopped(Reason::exhausted(Limit::NestingDepth)),
    SearchEnd::Stopped(Reason::of_kind(ReasonKind::TruncatedInput)),
  ] {
    assert_eq!(end.for_stream(true), &end);
  }
}

#[test]
fn a_limit_that_ended_the_search_stands_where_every_place_was_examined() {
  // The first packet holds no header, and the work units left none for the second, which could hold one.
  let mut budget = Budget::new(&Limits::new().with_work_units(1));
  let mut stream = offered(Framing::Packet, &mut budget, Some(&payload(2)));
  offer_packet(&mut stream, &mut budget, &setup(0), &[]);
  let limit = Reason::exhausted(Limit::WorkUnits);
  assert_eq!(stream.status().reason(), Some(&limit));
  stream.finish_at(&mut budget, &SearchEnd::Examined);
  assert_eq!(stream.status().state(), &HeaderState::NotFoundWithinBudget);
  assert_eq!(stream.status().reason(), Some(&limit));
  // What stopped the walk is the reason of a stream that still waits.
  let mut stopped = toy(Framing::Packet);
  let unavailable = Reason::of_kind(ReasonKind::RangeUnavailable);
  stopped.finish_at(&mut budget, &SearchEnd::Stopped(unavailable.clone()));
  assert_eq!(stopped.status().reason(), Some(&unavailable));
}
