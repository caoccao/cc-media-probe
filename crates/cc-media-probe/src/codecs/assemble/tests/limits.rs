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

//! The limits of plan sections 7.4 and 7.5 on the assembler: the per-stream header limit with the continuation value
//! counted toward it, the cap on bytes examined, the work units that a call may examine, and the working memory that
//! two streams compete for, which the I/O spike's cases asked (plan Phase 3, task 16); and the bytes that a stream in
//! stream mode holds and is charged for at most (`docs/design/limits.md` section 8).

use cc_media_probe_testkit::builder::toy::{ToyRepresentation, toy_unit};

use super::super::Framing;
use super::support::{
  CONTINUATION, Ending, Toy, fields, offer_packet, offer_stream, parameters, parsed, payload, setup, toy,
};
use crate::completeness::{HeaderState, Reason};
use crate::input::{Budget, NoOptionalMemory};
use crate::toy::{Input, Representation};
use crate::{Limit, Limits};

/// The ending of a search that the limit `limit` ended, after a field where `fields` says so.
fn limited(limit: Limit, fields: bool) -> Ending {
  Ending::Ended {
    reason: Reason::exhausted(limit),
    fields,
    attempted: true,
  }
}

/// The stream-mode assembler of the setup of 320 by 240 with 5 parameters and its parameters 1 to 5, in one delivery,
/// under a per-stream header limit of `limit` bytes.
fn five_parameters(limit: u64) -> (Toy, Budget) {
  let mut budget = Budget::new(&Limits::new().with_header_bytes_per_stream(limit));
  let mut assembler = toy(Framing::Stream);
  offer_stream(
    &mut assembler,
    &mut budget,
    &[setup(5), parameters(&[1, 2, 3, 4, 5])].concat(),
    &[],
  );
  (assembler, budget)
}

#[cfg(target_pointer_width = "64")]
#[test]
fn keeps_a_toy_stream_s_assembler_in_216_bytes_on_a_64_bit_target() {
  // `docs/design/limits.md` section 4: the walk keeps the assemblers of the streams that a packet reached in segments
  // of 64, the continuation value inside each.
  assert_eq!(size_of::<Toy>(), 216);
}

#[test]
fn counts_the_continuation_toward_the_per_stream_header_limit() {
  // The parameters unit, the largest that the stream holds at once, is 12 bytes.
  let (assembler, budget) = five_parameters(12 + CONTINUATION);
  assert_eq!(assembler.ending(), Some(&parsed(5, 15)));
  assert!(!budget.exhausted().contains(&Limit::HeaderBytesPerStream));
  let (assembler, budget) = five_parameters(11 + CONTINUATION);
  assert_eq!(assembler.ending(), Some(&limited(Limit::HeaderBytesPerStream, true)));
  assert_eq!(assembler.established().setup, Some(fields(5)));
  assert!(budget.exhausted().contains(&Limit::HeaderBytesPerStream));
  let (assembler, budget) = five_parameters(CONTINUATION - 1);
  assert_eq!(
    assembler.ending(),
    Some(&Ending::Ended {
      reason: Reason::exhausted(Limit::HeaderBytesPerStream),
      fields: false,
      attempted: false,
    })
  );
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn takes_a_packet_larger_than_the_limit_as_far_as_it_fits_and_ends_only_a_header_that_needs_more() {
  // A packet whose header fits in its first bytes is parsed under a limit far below its length; a payload unit that
  // states 200 bytes in packet mode is no header, decided by its kind byte, whatever the limit.
  let mut budget = Budget::new(&Limits::new().with_header_bytes_per_stream(8 + CONTINUATION));
  let mut assembler = toy(Framing::Packet);
  let large = [setup(0), payload(200)].concat();
  assert!(!offer_packet(&mut assembler, &mut budget, &large, &[]));
  assert_eq!(assembler.ending(), Some(&parsed(0, 0)));
  let mut needs_more = toy(Framing::Packet);
  let header = [setup(1), parameters(&[7])].concat();
  assert!(!offer_packet(&mut needs_more, &mut budget, &header, &[]));
  assert_eq!(needs_more.ending(), Some(&limited(Limit::HeaderBytesPerStream, true)));
}

#[test]
fn caps_the_bytes_examined_through_a_long_run_of_headerless_payload() {
  // Each payload packet costs the parser its kind byte, so a stream examines one byte a packet until the cap of 16
  // times its per-stream header limit ends it with that limit named.
  let limit = 4 + CONTINUATION;
  let cap = 16 * limit;
  let mut budget = Budget::new(&Limits::new().with_header_bytes_per_stream(limit));
  let mut assembler = toy(Framing::Packet);
  let mut packets = 0_u64;
  while assembler.ending().is_none() {
    offer_packet(&mut assembler, &mut budget, &payload(30), &[]);
    packets += 1;
  }
  assert_eq!((packets, budget.usage().work_units()), (cap, cap));
  assert_eq!(assembler.ending(), Some(&limited(Limit::HeaderBytesPerStream, false)));
  // Where the work units run out at the same time as the cap, they are named.
  let mut budget = Budget::new(&Limits::new().with_header_bytes_per_stream(limit).with_work_units(cap));
  let mut tied = toy(Framing::Packet);
  while tied.ending().is_none() {
    offer_packet(&mut tied, &mut budget, &payload(30), &[]);
  }
  assert_eq!(tied.ending(), Some(&limited(Limit::WorkUnits, false)));
  assert!(budget.exhausted().contains(&Limit::WorkUnits));
}

#[test]
fn examines_no_more_bytes_than_the_work_units_leave() {
  // A packet of a setup with one parameter and its parameter needs 12 bytes examined: 3 work units leave the parser
  // 3 bytes, which do not decide it, so the stream ends with the work units named, all 3 charged.
  let header = [setup(1), parameters(&[5])].concat();
  let mut budget = Budget::new(&Limits::new().with_work_units(3));
  let mut assembler = toy(Framing::Packet);
  assert!(!offer_packet(&mut assembler, &mut budget, &header, &[]));
  assert_eq!(assembler.ending(), Some(&limited(Limit::WorkUnits, false)));
  assert_eq!(budget.usage().work_units(), 3);
  assert!(budget.exhausted().contains(&Limit::WorkUnits));
  let mut budget = Budget::new(&Limits::new().with_work_units(12));
  let mut enough = toy(Framing::Packet);
  assert!(!offer_packet(&mut enough, &mut budget, &header, &[]));
  assert_eq!(enough.ending(), Some(&parsed(1, 5)));
  assert_eq!(budget.exhausted(), []);
}

#[test]
fn ends_only_the_stream_whose_bytes_the_last_working_memory_cannot_hold() {
  // Two streams hold the first 8 bytes of a packet each, a setup, and compete for the last working memory: the first
  // to grow its bytes does not fit and ends with the working memory named, partially parsed, since its parser read
  // the setup, as the maintainer's approval of plan revision 116 asked; the other keeps its bytes, which no stream
  // takes back, and grows once the first gave back its own (plan section 7.4, "Contention").
  let packet = [setup(1), parameters(&[7])].concat();
  let (head, tail) = packet.split_at(8);
  // Each holds 8 bytes, and the first to grow asks for 16 more while its 8 are still charged.
  let mut budget = Budget::new(&Limits::new().with_working_memory(31));
  let (mut first, mut second) = (toy(Framing::Packet), toy(Framing::Packet));
  for assembler in [&mut first, &mut second] {
    assert!(assembler.start_packet(&mut budget, Some(packet.len())));
    assert!(assembler.offer(&mut budget, &mut NoOptionalMemory, head, false));
  }
  assert!(!first.offer(&mut budget, &mut NoOptionalMemory, tail, true));
  assert_eq!(first.ending(), Some(&limited(Limit::WorkingMemory, true)));
  assert_eq!(first.status().state(), &HeaderState::PartiallyParsedForLackOfBytes);
  assert!(!second.offer(&mut budget, &mut NoOptionalMemory, tail, true));
  assert_eq!(second.ending(), Some(&parsed(1, 7)));
  assert!(budget.exhausted().contains(&Limit::WorkingMemory));
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn lets_a_packet_of_unknown_length_end_before_a_total_beyond_the_limit_ends_the_stream() {
  // A compressed packet's length is unknown until its inflate ends: after a setup that fills the limit exactly, the
  // parser asks for the kind byte of a next unit, which the packet's end answers instead (the first finding of the
  // review of plan revision 117).
  let mut budget = Budget::new(&Limits::new().with_header_bytes_per_stream(8 + CONTINUATION));
  let mut assembler = toy(Framing::Packet);
  assert!(assembler.start_packet(&mut budget, None));
  assert!(assembler.offer(&mut budget, &mut NoOptionalMemory, &setup(1), false));
  assert!(!assembler.offer(&mut budget, &mut NoOptionalMemory, &[], true));
  assert_eq!(assembler.ending(), None);
  assert!(assembler.start_packet(&mut budget, None));
  assert!(!assembler.offer(&mut budget, &mut NoOptionalMemory, &parameters(&[7]), true));
  assert_eq!(assembler.ending(), Some(&parsed(1, 7)));
  assert_eq!(budget.exhausted(), []);
  // A byte beyond the limit, where the packet goes on, still ends the stream with the limit named.
  let mut beyond = toy(Framing::Packet);
  assert!(beyond.start_packet(&mut budget, None));
  assert!(beyond.offer(&mut budget, &mut NoOptionalMemory, &setup(1), false));
  assert!(!beyond.offer(&mut budget, &mut NoOptionalMemory, &parameters(&[7]), true));
  assert_eq!(beyond.ending(), Some(&limited(Limit::HeaderBytesPerStream, true)));
}

#[test]
fn keeps_the_fields_read_where_the_work_units_cut_a_call_that_would_examine_them_again() {
  // The setup's call examines its 8 bytes of the 12 work units; the call at the packet's end would examine them again
  // with 4 left, which tell nothing new, so it is not made, and the stream keeps its setup, partially parsed with the
  // work units named (the second finding of the review of plan revision 117).
  let mut budget = Budget::new(&Limits::new().with_work_units(12));
  let mut assembler = toy(Framing::Packet);
  assert!(assembler.start_packet(&mut budget, None));
  assert!(assembler.offer(&mut budget, &mut NoOptionalMemory, &setup(1), false));
  assert!(!assembler.offer(&mut budget, &mut NoOptionalMemory, &[], true));
  assert_eq!(assembler.ending(), Some(&limited(Limit::WorkUnits, true)));
  assert_eq!(assembler.established().setup, Some(fields(1)));
  assert_eq!(assembler.status().state(), &HeaderState::PartiallyParsedForLackOfBytes);
  assert_eq!(budget.usage().work_units(), 8);
}

#[test]
fn holds_a_unit_less_its_last_byte_and_a_piece_in_stream_mode_charged_at_twice_that_at_most() {
  // `docs/design/limits.md` section 8: a payload unit of 65,538 bytes, the largest with two-byte lengths, which the
  // parser skips only once it holds it whole. Its first 65,537 bytes and then a piece of 4 KiB make 69,633 bytes held,
  // in a buffer whose capacity doubled from 65,536 bytes to 131,072, the old buffer charged beside the new one while
  // the bytes moved.
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = Toy::new(Input {
    framing: Framing::Stream,
    representation: Representation::TwoByteLengths,
  });
  let unit = toy_unit(ToyRepresentation::TwoByteLengths, 0, &vec![9; 65_535]).unwrap();
  assert_eq!(unit.len(), 65_538);
  assert!(assembler.start_packet(&mut budget, None));
  let mut held = 0_usize;
  for length in [4_096; 16].into_iter().chain([1]) {
    let piece = assembler.piece(&mut budget, &mut NoOptionalMemory, length).unwrap();
    piece.copy_from_slice(&unit[held..held + length]);
    held += length;
    assert!(assembler.take(&mut budget, length, false));
    assert_eq!(budget.working_memory(), held.next_power_of_two() as u64);
  }
  assert_eq!(budget.working_memory(), 131_072);
  assert_eq!(budget.usage().peak_working_memory(), 65_536 + 131_072);
  let piece = assembler.piece(&mut budget, &mut NoOptionalMemory, 4_096).unwrap();
  assert_eq!(piece.len(), 4_096);
  assert_eq!(budget.working_memory(), 131_072);
  piece[..1].copy_from_slice(&unit[held..]);
  assert!(assembler.take(&mut budget, 4_096, false));
  assert_eq!(assembler.ending(), None);
  assert_eq!(budget.usage().peak_working_memory(), 65_536 + 131_072);
}

#[test]
fn keeps_the_capacity_below_twice_the_most_bytes_held_in_stream_mode_whatever_the_deliveries() {
  // `docs/design/limits.md` section 8: a buffer grows only where the bytes wanted pass its capacity, to twice that or
  // to the bytes wanted, so its capacity stays below twice the 69,633 bytes held at most, at 139,264, and the move that
  // grows it, the old buffer charged beside the new one, below three times the old capacity, at 208,896. Two first
  // deliveries of 2,100 bytes reach 134,400 and 201,600 (the fourth finding of the review of plan revision 118), and two
  // of 2,176 reach the bounds.
  let unit = toy_unit(ToyRepresentation::TwoByteLengths, 0, &vec![9; 65_535]).unwrap();
  let charged = |first: usize| {
    let mut budget = Budget::new(&Limits::new());
    let mut assembler = Toy::new(Input {
      framing: Framing::Stream,
      representation: Representation::TwoByteLengths,
    });
    assert!(assembler.start_packet(&mut budget, None));
    let mut held = 0_usize;
    while held < unit.len() {
      let length = if held < 2 * first { first } else { 4_096 };
      // the unit less its last byte, and then a piece of 4 KiB that the last byte starts
      let length = if held < unit.len() - 1 {
        length.min(unit.len() - 1 - held)
      } else {
        4_096
      };
      let piece = assembler.piece(&mut budget, &mut NoOptionalMemory, length).unwrap();
      let given = length.min(unit.len() - held);
      piece[..given].copy_from_slice(&unit[held..held + given]);
      held += given;
      assert!(assembler.take(&mut budget, length, false));
    }
    assert_eq!(assembler.ending(), None);
    (budget.working_memory(), budget.usage().peak_working_memory())
  };
  assert_eq!(charged(2_100), (134_400, 201_600));
  assert_eq!(charged(2_176), (139_264, 208_896));
  assert_eq!(charged(4_096), (131_072, 196_608));
  for first in (1..=4_096).step_by(45) {
    let (capacity, peak) = charged(first);
    assert!(capacity <= 139_264 && peak <= 208_896, "{first}: {capacity}, {peak}");
  }
}

#[test]
fn tells_the_parser_the_length_of_a_packet_of_unknown_length_that_an_offer_ends() {
  // 7 bytes of a setup, offered with the end of their packet, whose length the container did not state: the first
  // piece, the 1 byte that the limit holds beside the continuation, reaches the parser with the packet's length, which
  // cannot hold a setup, so it is malformed at its kind byte; offered without the end, the same bytes end the stream
  // with the limit named (the second finding of the review of plan revision 118).
  let ending = |ends| {
    let mut budget = Budget::new(&Limits::new().with_header_bytes_per_stream(CONTINUATION + 1));
    let mut assembler = toy(Framing::Packet);
    assert!(assembler.start_packet(&mut budget, None));
    assert!(!assembler.offer(&mut budget, &mut NoOptionalMemory, &setup(0)[..7], ends));
    assembler.ending().cloned()
  };
  assert_eq!(ending(true), Some(Ending::Malformed));
  assert_eq!(ending(false), Some(limited(Limit::HeaderBytesPerStream, false)));
}

#[test]
fn makes_a_call_that_the_work_units_cut_where_it_reaches_past_the_bytes_that_the_last_call_was_given() {
  // In packet mode a packet's bytes start afresh: the 8 bytes of the setup's packet, examined at 8 of the 12 work
  // units, do not hold back the call on the next packet, which reads its parameters in the 4 bytes left.
  let mut budget = Budget::new(&Limits::new().with_work_units(12));
  let mut packets = toy(Framing::Packet);
  assert!(!offer_packet(&mut packets, &mut budget, &setup(1), &[]));
  let next = [parameters(&[7]), payload(10)].concat();
  assert!(!offer_packet(&mut packets, &mut budget, &next, &[]));
  assert_eq!(packets.ending(), Some(&parsed(1, 7)));
  // In stream mode the bytes that a call finished are dropped from those that it was given: the setup and 2 bytes of
  // the parameters, 10 bytes examined of 14 work units, leave 2 bytes held, and a call that the 4 units left cut to 4
  // of the 7 bytes held then reads the parameters.
  let mut budget = Budget::new(&Limits::new().with_work_units(14));
  let mut stream = toy(Framing::Stream);
  let header = [setup(1), parameters(&[7]), payload(1)].concat();
  assert!(!offer_stream(&mut stream, &mut budget, &header, &[10]));
  assert_eq!(stream.ending(), Some(&parsed(1, 7)));
}
