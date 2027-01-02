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

//! The toy codec's grammar (`docs/design/toy-format.md` section 3), call by call.

use super::constants::CONTINUATION_SIZE;
use super::types::{Header, Outcome, ParseResult, Setup};
use super::{Continuation, Input, Representation, framing_of_code, parse};
use crate::codecs::{Consumption, Context, Framing, PACKET_FINISHED};

const PACKETS: Input = Input {
  framing: Framing::Packet,
  representation: Representation::OneByteLengths,
};
const STREAM: Input = Input {
  framing: Framing::Stream,
  representation: Representation::OneByteLengths,
};
const SETUP: [u8; 8] = [1, 6, 0x01, 0x40, 0x00, 0xf0, 1, 0];
const PARAMETERS: [u8; 4] = [2, 2, 0x00, 0x07];

fn setup(parameter_count: u8, flags: u8) -> Setup {
  Setup {
    width: 320,
    height: 240,
    parameter_count,
    flags,
  }
}

fn parsed(parameter_count: u8, parameter_sum: u32) -> Outcome {
  Outcome::Parsed(Header {
    setup: setup(parameter_count, 0),
    parameter_sum,
  })
}

fn known(bytes: &[u8]) -> Context {
  Context {
    packet_length: Some(bytes.len()),
    last: false,
  }
}

fn whole_packet(bytes: &[u8]) -> ParseResult {
  parse(PACKETS, known(bytes), bytes, Continuation::default(), true)
}

fn whole_stream(bytes: &[u8]) -> ParseResult {
  parse(STREAM, Context::default(), bytes, Continuation::default(), true)
}

#[test]
fn states_a_continuation_size_that_holds_the_continuation() {
  assert!(size_of::<Continuation>() <= CONTINUATION_SIZE);
}

#[test]
fn a_packet_of_a_setup_and_its_parameters_is_a_whole_header() {
  let packet = [&SETUP[..], &PARAMETERS].concat();
  let result = whole_packet(&packet);
  assert_eq!(result.outcome, parsed(1, 7));
  assert_eq!((result.consumption, result.examined), (PACKET_FINISHED, 12));
  assert_eq!(result.continuation.setup, Some(setup(1, 0)));
}

#[test]
fn a_setup_without_parameters_completes_the_header_and_the_flag_ends_it_by_design() {
  assert_eq!(
    whole_packet(&[1, 6, 0x01, 0x40, 0x00, 0xf0, 0, 0]).outcome,
    parsed(0, 0)
  );
  let result = whole_packet(&[1, 6, 0x01, 0x40, 0x00, 0xf0, 3, 1]);
  assert_eq!(result.outcome, Outcome::PartiallyParsedByDesign(setup(3, 1)));
  assert_eq!(result.examined, 8);
}

#[test]
fn a_packet_that_starts_with_payload_has_no_header_by_its_kind_byte_alone() {
  let result = parse(PACKETS, Context::default(), &[0], Continuation::default(), false);
  assert_eq!(result.outcome, Outcome::NoHeaderPresent);
  assert_eq!((result.consumption, result.examined), (PACKET_FINISHED, 1));
}

#[test]
fn a_payload_after_a_setup_finishes_the_packet_and_the_header_goes_on_in_a_later_one() {
  let first = whole_packet(&[&SETUP[..], &[0, 3, 9, 9, 9]].concat());
  assert_eq!(first.outcome, Outcome::NeedsMoreBytes { total: None });
  assert_eq!((first.consumption, first.examined), (PACKET_FINISHED, 9));
  let second = parse(PACKETS, known(&PARAMETERS), &PARAMETERS, first.continuation, true);
  assert_eq!(second.outcome, parsed(1, 7));
  let at_the_end = whole_packet(&SETUP);
  assert_eq!(at_the_end.outcome, Outcome::NeedsMoreBytes { total: None });
  assert_eq!(at_the_end.continuation, first.continuation);
}

#[test]
fn a_unit_that_contradicts_the_syntax_is_malformed_before_its_body_is_needed() {
  let cases: [(&str, Vec<u8>, usize); 5] = [
    ("an unknown kind", vec![9, 200], 1),
    ("parameters before any setup", vec![2, 200], 1),
    ("a setup of another length", vec![1, 200, 0, 0, 0, 0, 0, 0], 2),
    (
      "parameters that the count contradicts",
      [&SETUP[..], &[2, 200, 0, 0]].concat(),
      10,
    ),
    ("a unit beyond the packet's length", [&SETUP[..], &[2, 2]].concat(), 9),
  ];
  for (case, bytes, examined) in cases {
    let packet_length = Some(bytes.len());
    let result = parse(
      PACKETS,
      Context {
        packet_length,
        last: false,
      },
      &bytes,
      Continuation::default(),
      false,
    );
    assert_eq!(
      (result.outcome, result.examined),
      (Outcome::Malformed, examined),
      "{case}"
    );
    let streamed = parse(STREAM, Context::default(), &bytes, Continuation::default(), false);
    let beyond_the_packet_only = case == "a unit beyond the packet's length";
    assert_eq!(
      streamed.outcome == Outcome::Malformed,
      !beyond_the_packet_only,
      "{case} in a stream"
    );
  }
}

#[test]
fn a_packet_cut_inside_a_unit_is_malformed_and_one_still_arriving_asks_for_more() {
  assert_eq!(whole_packet(&SETUP[..5]).outcome, Outcome::Malformed);
  let arriving = parse(PACKETS, Context::default(), &SETUP[..5], Continuation::default(), false);
  assert_eq!(arriving.outcome, Outcome::NeedsMoreBytes { total: Some(8) });
  assert_eq!(arriving.consumption, Consumption::Packet { finished: false });
  let header_only = parse(PACKETS, Context::default(), &SETUP[..1], Continuation::default(), false);
  assert_eq!(header_only.outcome, Outcome::NeedsMoreBytes { total: Some(2) });
  let after_a_setup = parse(PACKETS, Context::default(), &SETUP, Continuation::default(), false);
  assert_eq!(after_a_setup.outcome, Outcome::NeedsMoreBytes { total: Some(9) });
}

#[test]
fn a_stream_skips_its_payload_and_finishes_what_it_read() {
  let stream = [&[0, 2, 5, 5][..], &SETUP, &PARAMETERS].concat();
  let result = whole_stream(&stream);
  assert_eq!(result.outcome, parsed(1, 7));
  assert_eq!(result.consumption, Consumption::Stream { finished_bytes: 16 });
  let waiting = whole_stream(&[&[0, 2, 5, 5][..], &SETUP].concat());
  assert_eq!(waiting.outcome, Outcome::NeedsMoreBytes { total: None });
  assert_eq!(waiting.consumption, Consumption::Stream { finished_bytes: 12 });
  assert_eq!(waiting.continuation.setup, Some(setup(1, 0)));
  let resumed = parse(STREAM, Context::default(), &PARAMETERS, waiting.continuation, false);
  assert_eq!(resumed.outcome, parsed(1, 7));
}

#[test]
fn the_end_of_a_stream_inside_a_unit_is_never_malformed() {
  let cut = whole_stream(&SETUP[..5]);
  assert_eq!(cut.outcome, Outcome::NeedsMoreBytes { total: Some(8) });
  assert_eq!(cut.consumption, Consumption::Stream { finished_bytes: 0 });
  let after_payload = whole_stream(&[0, 1, 5, 1]);
  assert_eq!(after_payload.outcome, Outcome::NeedsMoreBytes { total: Some(2) });
  assert_eq!(after_payload.consumption, Consumption::Stream { finished_bytes: 3 });
}

#[test]
fn a_packet_or_a_stream_that_ends_at_a_boundary_ahead_of_any_setup_has_no_header() {
  let empty = whole_packet(&[]);
  assert_eq!(
    (empty.outcome, empty.consumption),
    (Outcome::NoHeaderPresent, PACKET_FINISHED)
  );
  assert_eq!(whole_stream(&[]).outcome, Outcome::NoHeaderPresent);
  let payload = whole_stream(&[0, 2, 5, 5]);
  assert_eq!(payload.outcome, Outcome::NoHeaderPresent);
  assert_eq!(payload.consumption, Consumption::Stream { finished_bytes: 4 });
  // While more of the stream can come, the same bytes leave the parser waiting.
  let waiting = parse(
    STREAM,
    Context::default(),
    &[0, 2, 5, 5],
    Continuation::default(),
    false,
  );
  assert_eq!(waiting.outcome, Outcome::NeedsMoreBytes { total: None });
}

#[test]
fn two_byte_lengths_hold_a_parameters_unit_that_one_byte_lengths_cannot() {
  let input = Input {
    framing: Framing::Packet,
    representation: Representation::TwoByteLengths,
  };
  let mut packet = vec![1, 0, 6, 0x01, 0x40, 0x00, 0xf0, 200, 0, 2, 1, 144];
  packet.extend((0..200_u16).flat_map(u16::to_be_bytes));
  let result = parse(input, known(&packet), &packet, Continuation::default(), true);
  assert_eq!(result.outcome, parsed(200, 19_900));
  let cut = parse(input, Context::default(), &packet[..2], Continuation::default(), false);
  assert_eq!(cut.outcome, Outcome::NeedsMoreBytes { total: Some(3) });
  assert_eq!(whole_packet(&packet).outcome, Outcome::Malformed);
}

#[test]
fn names_each_outcome_and_reads_each_code() {
  let names = [
    (parsed(0, 0), "parsed"),
    (
      Outcome::PartiallyParsedByDesign(setup(1, 1)),
      "partially_parsed_by_design",
    ),
    (Outcome::NeedsMoreBytes { total: None }, "needs_more_bytes"),
    (Outcome::NoHeaderPresent, "no_header_present"),
    (Outcome::Malformed, "malformed"),
  ];
  for (outcome, name) in names {
    assert_eq!(outcome.name(), name);
  }
  assert_eq!(framing_of_code(0), Some(Framing::Packet));
  assert_eq!(framing_of_code(1), Some(Framing::Stream));
  assert_eq!(framing_of_code(2), None);
  assert_eq!(Representation::from_code(0), Some(Representation::OneByteLengths));
  assert_eq!(Representation::from_code(1), Some(Representation::TwoByteLengths));
  assert_eq!(Representation::from_code(2), None);
}

#[test]
fn a_second_setup_while_parameters_are_pending_is_malformed_unlike_a_packet_offered_again() {
  let two_setups = [&SETUP[..], &[1, 6, 0x00, 0x10, 0x00, 0x10, 0, 0]].concat();
  let result = whole_packet(&two_setups);
  assert_eq!((result.outcome, result.examined), (Outcome::Malformed, 9));
  let whole = [&SETUP[..], &PARAMETERS].concat();
  let first_piece = parse(PACKETS, known(&whole), &SETUP, Continuation::default(), false);
  assert_eq!(first_piece.outcome, Outcome::NeedsMoreBytes { total: Some(9) });
  assert_eq!(first_piece.continuation, Continuation::default());
  assert_eq!(first_piece.established.setup, Some(setup(1, 0)));
  let offered_again = parse(PACKETS, known(&whole), &whole, first_piece.continuation, true);
  assert_eq!(offered_again.outcome, parsed(1, 7));
  let after_a_packet = whole_packet(&SETUP);
  let second_packet = parse(PACKETS, known(&SETUP), &SETUP, after_a_packet.continuation, true);
  assert_eq!(second_packet.outcome, Outcome::Malformed);
  assert_eq!(whole_stream(&[&SETUP[..], &SETUP].concat()).outcome, Outcome::Malformed);
}

#[test]
fn a_count_whose_parameters_its_length_field_cannot_state_is_malformed_at_the_setup() {
  let unit = |parameter_count| [1, 6, 0x01, 0x40, 0x00, 0xf0, parameter_count, 0];
  let refused = parse(PACKETS, Context::default(), &unit(128), Continuation::default(), false);
  assert_eq!((refused.outcome, refused.examined), (Outcome::Malformed, 8));
  let held = parse(PACKETS, Context::default(), &unit(127), Continuation::default(), false);
  assert_eq!(held.outcome, Outcome::NeedsMoreBytes { total: Some(9) });
  let two_bytes = Input {
    framing: Framing::Packet,
    representation: Representation::TwoByteLengths,
  };
  let widest = [1, 0, 6, 0x01, 0x40, 0x00, 0xf0, 255, 0];
  let wide = parse(two_bytes, Context::default(), &widest, Continuation::default(), false);
  assert_eq!(wide.outcome, Outcome::NeedsMoreBytes { total: Some(10) });
  let by_design = whole_packet(&[1, 6, 0x01, 0x40, 0x00, 0xf0, 200, 1]);
  assert_eq!(by_design.outcome, Outcome::PartiallyParsedByDesign(setup(200, 1)));
}

#[test]
fn a_known_packet_length_decides_before_more_bytes_are_asked_for() {
  let two_bytes = Input {
    framing: Framing::Packet,
    representation: Representation::TwoByteLengths,
  };
  let two_long = Context {
    packet_length: Some(2),
    last: false,
  };
  let short = parse(two_bytes, two_long, &[1, 0], Continuation::default(), false);
  assert_eq!(
    (short.outcome, short.examined, short.consumption),
    (Outcome::Malformed, 1, PACKET_FINISHED)
  );
  let nine_long = Context {
    packet_length: Some(9),
    last: false,
  };
  let arriving = parse(two_bytes, nine_long, &[1, 0], Continuation::default(), false);
  assert_eq!(arriving.outcome, Outcome::NeedsMoreBytes { total: Some(3) });
  let at_its_end = parse(PACKETS, known(&SETUP), &SETUP, Continuation::default(), false);
  assert_eq!(
    (at_its_end.outcome, at_its_end.consumption),
    (Outcome::NeedsMoreBytes { total: None }, PACKET_FINISHED)
  );
  assert_eq!(at_its_end.continuation.setup, Some(setup(1, 0)));
}

#[test]
fn what_an_unfinished_packet_established_is_kept_beside_the_continuation_that_it_hands_back() {
  let whole = [&SETUP[..], &PARAMETERS].concat();
  let first_piece = parse(PACKETS, known(&whole), &SETUP, Continuation::default(), false);
  assert_eq!(first_piece.consumption, Consumption::Packet { finished: false });
  assert_eq!(first_piece.continuation, Continuation::default());
  assert_eq!(first_piece.established.setup, Some(setup(1, 0)));
  let unknown_length = parse(PACKETS, Context::default(), &SETUP[..5], Continuation::default(), false);
  assert_eq!(unknown_length.established, Continuation::default());
  let finished = [
    whole_packet(&SETUP),
    whole_stream(&SETUP),
    whole_packet(&whole),
    whole_packet(&[9]),
  ];
  for result in finished {
    assert_eq!(result.established, result.continuation, "{result:?}");
  }
}

#[test]
fn a_unit_of_a_fixed_length_is_malformed_as_soon_as_its_kind_or_a_length_byte_rules_it_out() {
  let four_long = Context {
    packet_length: Some(4),
    last: false,
  };
  let in_four_bytes = parse(PACKETS, four_long, &[1], Continuation::default(), false);
  assert_eq!(
    (in_four_bytes.outcome, in_four_bytes.examined, in_four_bytes.consumption),
    (Outcome::Malformed, 1, PACKET_FINISHED)
  );
  let eleven_long = Context {
    packet_length: Some(11),
    last: false,
  };
  let parameters_beyond = parse(
    PACKETS,
    eleven_long,
    &[&SETUP[..], &[2]].concat(),
    Continuation::default(),
    false,
  );
  assert_eq!(
    (parameters_beyond.outcome, parameters_beyond.examined),
    (Outcome::Malformed, 9)
  );
  let two_bytes = Input {
    framing: Framing::Stream,
    representation: Representation::TwoByteLengths,
  };
  let high_byte = parse(two_bytes, Context::default(), &[1, 1], Continuation::default(), false);
  assert_eq!(
    (high_byte.outcome, high_byte.examined, high_byte.consumption),
    (Outcome::Malformed, 2, Consumption::Stream { finished_bytes: 2 })
  );
  let low_byte_to_come = parse(two_bytes, Context::default(), &[1, 0], Continuation::default(), false);
  assert_eq!(low_byte_to_come.outcome, Outcome::NeedsMoreBytes { total: Some(3) });
  let low_byte = parse(
    two_bytes,
    Context::default(),
    &[1, 0, 7],
    Continuation::default(),
    false,
  );
  assert_eq!((low_byte.outcome, low_byte.examined), (Outcome::Malformed, 3));
  // 200 parameters are 400 bytes, 0x0190, which a parameters unit whose length starts with 0 cannot state
  let wide_setup = [1, 0, 6, 0x01, 0x40, 0x00, 0xf0, 200, 0];
  let parameters = |high_byte: u8| [&wide_setup[..], &[2, high_byte]].concat();
  let refused = parse(
    two_bytes,
    Context::default(),
    &parameters(0),
    Continuation::default(),
    false,
  );
  assert_eq!((refused.outcome, refused.examined), (Outcome::Malformed, 11));
  let held = parse(
    two_bytes,
    Context::default(),
    &parameters(1),
    Continuation::default(),
    false,
  );
  assert_eq!(
    (held.outcome, held.consumption),
    (
      Outcome::NeedsMoreBytes { total: Some(3) },
      Consumption::Stream { finished_bytes: 9 }
    )
  );
}

#[test]
fn a_fixed_length_is_asked_for_one_byte_at_a_time_and_a_free_one_whole() {
  let two_bytes = Input {
    framing: Framing::Packet,
    representation: Representation::TwoByteLengths,
  };
  let kind_alone = parse(two_bytes, Context::default(), &[1], Continuation::default(), false);
  assert_eq!(kind_alone.outcome, Outcome::NeedsMoreBytes { total: Some(2) });
  let high_byte = parse(two_bytes, Context::default(), &[1, 0], Continuation::default(), false);
  assert_eq!(high_byte.outcome, Outcome::NeedsMoreBytes { total: Some(3) });
  let wide_setup = [1, 0, 6, 0x01, 0x40, 0x00, 0xf0, 200, 0];
  let parameters_kind = parse(
    two_bytes,
    Context::default(),
    &[&wide_setup[..], &[2]].concat(),
    Continuation::default(),
    false,
  );
  assert_eq!(parameters_kind.outcome, Outcome::NeedsMoreBytes { total: Some(11) });
  let stream = Input {
    framing: Framing::Stream,
    representation: Representation::TwoByteLengths,
  };
  let payload = parse(stream, Context::default(), &[0], Continuation::default(), false);
  assert_eq!(payload.outcome, Outcome::NeedsMoreBytes { total: Some(3) });
  let one_byte = parse(STREAM, Context::default(), &[1], Continuation::default(), false);
  assert_eq!(one_byte.outcome, Outcome::NeedsMoreBytes { total: Some(2) });
}
