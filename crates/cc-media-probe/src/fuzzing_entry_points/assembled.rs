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

//! The route of a codec target through the header assembler of plan section 7.4 (`docs/design/test-kit.md` section
//! 6.3): the bytes that the parser read in one call, offered to an assembler one byte a delivery, as one packet of
//! their length in packet mode and as a stream that the input's end ends in stream mode, so that every unit is
//! continued across deliveries at each of its bytes; and the comparison of how the assembler ends with what the one
//! call implies, which the parser's contract requires, since the same bytes give the same result however a container
//! cuts them. The review of plan Phase 3, task 20, found that the toy codec's target never reached the assembler, and
//! the maintainer chose on 2026-12-08 to keep the one call, whose outcome the seeds record, beside this route.
//!
//! The assembler runs under limits that no input reaches, the header bytes per stream, the work units and the working
//! memory each at its largest, so that it ends as the one call does or disagrees: a limit ending is a mismatch. Its
//! second review found that a limit ending was accepted whatever the input, so that an assembler that named the header
//! limit before its first byte passed every seed, and the maintainer chose on 2026-12-08 to keep every limit out of
//! reach rather than accept one that the input and the limits can account for. The assembler's own tests hold its
//! limits.

use super::constants::DELIVERY_LENGTH;
use crate::Limits;
use crate::codecs::{Assembled, Assembler, Context, HeaderParser, Outcome, ParseResult};
use crate::completeness::{Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory};

/// Whether an assembler of `Parser`, offered `bytes` of `input` and `context` one byte a delivery under limits that no
/// input reaches, ends as the one call that gave `whole` implies: with the same header, the same fields of a header
/// partially parsed by design, or malformed; and for an outcome that waits, at the input's end, having established
/// the same.
pub(super) fn assembled_agrees<Parser>(
  input: Parser::Input,
  context: Context,
  bytes: &[u8],
  whole: &ParseResult<Parser::Header, Parser::Partial, Parser::Continuation>,
) -> bool
where
  Parser: HeaderParser,
  Parser::Header: PartialEq,
  Parser::Partial: PartialEq,
  Parser::Continuation: PartialEq,
{
  agrees_under::<Parser>(&out_of_reach(), input, context, bytes, whole)
}

/// The limits of the comparison, which no input reaches: those that the assembler counts, each at its largest.
pub(super) fn out_of_reach() -> Limits {
  Limits::new()
    .with_header_bytes_per_stream(u64::MAX)
    .with_work_units(u64::MAX)
    .with_working_memory(u64::MAX)
}

/// Whether an assembler of `Parser` under `limits` ends as the one call that gave `whole` implies, as
/// `assembled_agrees` asks; an assembler that a limit ended never does.
fn agrees_under<Parser>(
  limits: &Limits,
  input: Parser::Input,
  context: Context,
  bytes: &[u8],
  whole: &ParseResult<Parser::Header, Parser::Partial, Parser::Continuation>,
) -> bool
where
  Parser: HeaderParser,
  Parser::Header: PartialEq,
  Parser::Partial: PartialEq,
  Parser::Continuation: PartialEq,
{
  let assembler = assembled::<Parser>(limits, input, context, bytes);
  match (&whole.outcome, assembler.ending()) {
    (Outcome::Parsed(header), Some(Assembled::Parsed(delivered))) => header == delivered,
    (Outcome::PartiallyParsedByDesign(fields), Some(Assembled::PartiallyParsedByDesign(delivered))) => {
      fields == delivered
    }
    (Outcome::Malformed, Some(Assembled::Malformed)) => true,
    (Outcome::UnsupportedVersion, Some(Assembled::UnsupportedVersion)) => *assembler.established() == whole.established,
    (Outcome::NeedsMoreBytes { .. } | Outcome::NoHeaderPresent, Some(Assembled::Ended { reason, .. }))
      if *reason.kind() == ReasonKind::TruncatedInput =>
    {
      *assembler.established() == whole.established
    }
    _ => false,
  }
}

/// The assembler of `Parser` after it was offered `bytes` of `input` and `context` one byte a delivery under `limits`,
/// and then the input's end.
pub(super) fn assembled<Parser: HeaderParser>(
  limits: &Limits,
  input: Parser::Input,
  context: Context,
  bytes: &[u8],
) -> Assembler<Parser> {
  let mut budget = Budget::new(limits);
  let mut assembler = Assembler::<Parser>::new(input);
  if assembler.start_packet(&mut budget, context.packet_length) {
    deliver(&mut assembler, &mut budget, bytes);
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  assembler
}

/// Offers `bytes` to `assembler` one byte a delivery, the last of which ends the packet, and an empty packet's end as
/// a delivery of no bytes, until the assembler wants no more.
fn deliver<Parser: HeaderParser>(assembler: &mut Assembler<Parser>, budget: &mut Budget, bytes: &[u8]) {
  let mut rest = bytes;
  loop {
    let (delivery, after) = rest.split_at_checked(DELIVERY_LENGTH).unwrap_or((rest, &[]));
    let ends = after.is_empty();
    let Some(piece) = assembler.piece(budget, &mut NoOptionalMemory, delivery.len()) else {
      return;
    };
    for (slot, byte) in piece.iter_mut().zip(delivery) {
      *slot = *byte;
    }
    let count = piece.len();
    if !assembler.take(budget, count, ends) || ends {
      return;
    }
    rest = after;
  }
}

#[cfg(test)]
mod tests {
  use std::collections::BTreeSet;

  use cc_media_probe_testkit::builder::toy::{ToyRepresentation, toy_parameters_body, toy_setup_body, toy_unit};

  use super::{agrees_under, assembled, assembled_agrees, out_of_reach};
  use crate::codecs::{Assembled, Context, Framing, Outcome, ParseResult};
  use crate::completeness::ReasonKind;
  use crate::fuzzing_entry_points::toy_codec;
  use crate::toy::{Continuation, Header, Input, Representation, Setup, ToyCodec, parse};
  use crate::{Limit, Limits};

  /// A unit of `kind` with `body`, with one-byte lengths.
  fn unit(kind: u8, body: &[u8]) -> Vec<u8> {
    toy_unit(ToyRepresentation::OneByteLengths, kind, body).unwrap()
  }

  /// A setup unit of 320 by 240 with `count` parameters and `flags`.
  fn setup(count: u8, flags: u8) -> Vec<u8> {
    unit(1, &toy_setup_body(320, 240, count, flags))
  }

  /// A setup of one parameter, and its parameters unit.
  fn header() -> Vec<u8> {
    [setup(1, 0), unit(2, &toy_parameters_body(&[7]))].concat()
  }

  /// The input and context of `bytes` in `framing`, with one-byte lengths: a whole packet, or a stream.
  fn route(framing: Framing, bytes: &[u8]) -> (Input, Context) {
    let input = Input {
      framing,
      representation: Representation::OneByteLengths,
    };
    let packet_length = (framing == Framing::Packet).then_some(bytes.len());
    (
      input,
      Context {
        packet_length,
        last: false,
      },
    )
  }

  /// The one call over `bytes` in `framing`.
  fn one_call(framing: Framing, bytes: &[u8]) -> ParseResult<Header, Setup, Continuation> {
    let (input, context) = route(framing, bytes);
    parse(input, context, bytes, Continuation::default(), true)
  }

  /// Whether the assembler agrees with the one call over `bytes` in `framing`, and the one call's outcome by name.
  fn agrees(framing: Framing, bytes: &[u8]) -> (bool, &'static str) {
    let (input, context) = route(framing, bytes);
    let whole = one_call(framing, bytes);
    let agreed = assembled_agrees::<ToyCodec>(input, context, bytes, &whole);
    (agreed, whole.outcome.name())
  }

  /// How the assembler under `limits` ends over `bytes` in `framing`: the reason's kind and limit, and whether it
  /// established a setup, where a reason ended it; and whether it agrees with the one call under those limits.
  fn ended_under(limits: &Limits, framing: Framing, bytes: &[u8]) -> (Option<(ReasonKind, Option<Limit>, bool)>, bool) {
    let (input, context) = route(framing, bytes);
    let assembler = assembled::<ToyCodec>(limits, input, context, bytes);
    let ending = match assembler.ending() {
      Some(Assembled::Ended { reason, .. }) => Some((
        reason.kind().clone(),
        reason.limit().cloned(),
        assembler.established().setup.is_some(),
      )),
      _ => None,
    };
    let whole = one_call(framing, bytes);
    (ending, agrees_under::<ToyCodec>(limits, input, context, bytes, &whole))
  }

  #[test]
  fn the_assembler_ends_as_the_one_call_does_for_every_outcome_in_both_framings() {
    let header = header();
    let cases: [(&[u8], Framing, &str); 10] = [
      (&header, Framing::Packet, "parsed"),
      (&header, Framing::Stream, "parsed"),
      (&setup(1, 1), Framing::Packet, "partially_parsed_by_design"),
      (&[unit(0, b"ab"), setup(0, 0)].concat(), Framing::Stream, "parsed"),
      (&[7, 0], Framing::Packet, "malformed"),
      (&[1, 7], Framing::Stream, "malformed"),
      (&setup(1, 0), Framing::Packet, "needs_more_bytes"),
      (&header[..5], Framing::Stream, "needs_more_bytes"),
      (&unit(0, b"ab"), Framing::Packet, "no_header_present"),
      (&[], Framing::Stream, "no_header_present"),
    ];
    for (bytes, framing, outcome) in cases {
      assert_eq!(agrees(framing, bytes), (true, outcome), "{framing:?} {bytes:02x?}");
    }
    assert_eq!(agrees(Framing::Packet, &[]), (true, "no_header_present"));
    let codec = [&[0, 0, 0, 0, 0, 2][..], &[0, 0]].concat();
    assert_eq!(toy_codec(&codec).outcome(), "no_header_present");
  }

  #[test]
  fn an_assembler_that_ends_otherwise_than_the_one_call_is_a_mismatch() {
    let header = header();
    let (input, context) = route(Framing::Stream, &header);
    let whole = one_call(Framing::Stream, &header);
    let disagreeing = |change: &dyn Fn(&mut ParseResult<Header, Setup, Continuation>)| {
      let mut changed = whole;
      change(&mut changed);
      !assembled_agrees::<ToyCodec>(input, context, &header, &changed)
    };
    assert!(assembled_agrees::<ToyCodec>(input, context, &header, &whole));
    assert!(disagreeing(&|result| result.outcome = Outcome::Malformed));
    assert!(disagreeing(
      &|result| result.outcome = Outcome::NeedsMoreBytes { total: None }
    ));
    assert!(disagreeing(&|result| {
      if let Outcome::Parsed(header) = &mut result.outcome {
        header.parameter_sum = 8;
      }
    }));
    // A stream that waits after its setup establishes that setup, which the one call must have established too.
    let cut = &header[..9];
    let (input, context) = route(Framing::Stream, cut);
    let mut waiting = one_call(Framing::Stream, cut);
    assert!(assembled_agrees::<ToyCodec>(input, context, cut, &waiting));
    waiting.established = Continuation::default();
    assert!(!assembled_agrees::<ToyCodec>(input, context, cut, &waiting));
  }

  #[test]
  fn a_limit_ending_is_a_mismatch_even_where_it_established_what_the_one_call_did() {
    let header = header();
    // Two work units end the search before the setup is read, and twelve after it, before the parameters, where the
    // assembler established the setup that the one call established too.
    for (work, read) in [(2, false), (12, true)] {
      let limits = Limits::new().with_work_units(work);
      assert_eq!(
        ended_under(&limits, Framing::Stream, &header),
        (Some((ReasonKind::LimitExhausted, Some(Limit::WorkUnits), read)), false),
        "{work}"
      );
    }
    // The one call established the same setup, which a limit ending was accepted with before the second review.
    assert!(one_call(Framing::Stream, &header).established.setup.is_some());
    // A header limit of 8 bytes holds the continuation alone, so the stream ends before its first delivery; a working
    // memory of 0 refuses the first piece's buffer.
    for (limits, limit) in [
      (
        Limits::new().with_header_bytes_per_stream(8),
        Limit::HeaderBytesPerStream,
      ),
      (Limits::new().with_working_memory(0), Limit::WorkingMemory),
    ] {
      for framing in [Framing::Packet, Framing::Stream] {
        assert_eq!(
          ended_under(&limits, framing, &header),
          (Some((ReasonKind::LimitExhausted, Some(limit.clone()), false)), false),
          "{limit:?} {framing:?}"
        );
        assert_eq!(agrees(framing, &header), (true, "parsed"), "{limit:?} {framing:?}");
      }
    }
  }

  #[test]
  fn no_input_reaches_the_comparisons_limits_which_hold_a_stream_beyond_the_default_work() {
    let limits = out_of_reach();
    assert_eq!(
      [
        limits.header_bytes_per_stream(),
        limits.work_units(),
        limits.working_memory()
      ],
      [u64::MAX; 3]
    );
    // Three hundred payload units of one byte before the header cost the stream about two work units a byte, which
    // 1,000 work units cannot hold, while the comparison's limits hold any input.
    let units: Vec<u8> = std::iter::repeat_n(unit(0, b"x"), 300).flatten().collect();
    let stream = [units, header()].concat();
    let small = Limits::new().with_work_units(1_000);
    assert_eq!(
      ended_under(&small, Framing::Stream, &stream),
      (Some((ReasonKind::LimitExhausted, Some(Limit::WorkUnits), false)), false)
    );
    assert_eq!(ended_under(&limits, Framing::Stream, &stream), (None, true));
    assert_eq!(agrees(Framing::Stream, &stream), (true, "parsed"));
  }

  #[test]
  fn no_input_of_many_makes_the_assembler_disagree() {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = move || {
      state ^= state << 13;
      state ^= state >> 7;
      state ^= state << 17;
      state
    };
    let mut seen = BTreeSet::new();
    for _ in 0..3_000 {
      let mut bytes = Vec::new();
      for _ in 0..next() % 4 {
        let random = next().to_le_bytes();
        let count = random[1] % 3;
        bytes.extend(match random[0] % 6 {
          0 => setup(count, random[2] % 3),
          1 => unit(2, &toy_parameters_body(&vec![7; usize::from(count)])),
          2 => unit(0, &vec![9; usize::from(random[2] % 5)]),
          3 => vec![random[2] % 4, random[3] % 9],
          4 => setup(count, 0)[..usize::from(random[2] % 8)].to_vec(),
          _ => [setup(count, 0), unit(2, &toy_parameters_body(&[7, 8]))].concat(),
        });
      }
      let framing = if next() % 2 == 0 {
        Framing::Packet
      } else {
        Framing::Stream
      };
      let (agreed, outcome) = agrees(framing, &bytes);
      assert!(agreed, "{framing:?} {bytes:02x?}");
      seen.insert(outcome);
    }
    assert_eq!(
      seen,
      BTreeSet::from([
        "malformed",
        "needs_more_bytes",
        "no_header_present",
        "parsed",
        "partially_parsed_by_design"
      ])
    );
  }
}
