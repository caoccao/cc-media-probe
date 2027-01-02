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
//! The helpers with which the codecs' tests run a record through its parser and the assembler: a fixture checked
//! through its codec's fuzz target at every cut, one call's outcome with its mapping, deliveries in pieces, and every
//! split and cut of a fixture. The audio tests were their first users; the video tests share them (R36).

use std::cell::Cell;
use std::marker::PhantomData;

use cc_media_probe_testkit::fixture::Fixture;

use super::limits::alike_under_limits;
use crate::codecs::reading::{Fields, MapHeader, Mapped, Parser};
use crate::codecs::{Assembled, Assembler, Context, Framing, HeaderParser, Outcome, ParseResult};
use crate::completeness::{HeaderStatus, Reason, ReasonKind};
use crate::details::CodecDetails;
use crate::fuzzing_entry_points::{Target, encode, run};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limit, Limits};

thread_local! {
  /// The bytes that the calls of `Counted` examined since it was last reset: those of the calls that the allowance did
  /// not cut or that were the last, which are always charged, and those of all.
  static EXAMINED: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
}

/// The parser of `Header`, which counts the bytes that its calls examine.
struct Counted<Header>(PhantomData<Header>);

impl<Header: Fields> HeaderParser for Counted<Header> {
  type Input = (Framing, Header::Format);
  type Continuation = Header;
  type Header = Header;
  type Partial = ();
  const CONTINUATION_SIZE: usize = Header::CHARGE;

  fn framing(input: Self::Input) -> Framing {
    Parser::<Header>::framing(input)
  }

  fn initial(input: Self::Input) -> Header {
    Parser::<Header>::initial(input)
  }

  fn reserve(continuation: &mut Header, budget: &mut Budget) -> Result<(), Limit> {
    Parser::<Header>::reserve(continuation, budget)
  }

  fn release(continuation: &mut Header, budget: &mut Budget) {
    Parser::<Header>::release(continuation, budget);
  }

  fn hand_over(from: &mut Header, to: &mut Header) {
    Parser::<Header>::hand_over(from, to);
  }

  fn concludes(input: Self::Input) -> bool {
    Parser::<Header>::concludes(input)
  }

  fn packet_prefix(continuation: &Header) -> usize {
    Parser::<Header>::packet_prefix(continuation)
  }

  fn held_examined(continuation: &Header) -> usize {
    Parser::<Header>::held_examined(continuation)
  }

  fn next_packet(input: Self::Input, established: &Header) -> Header {
    Parser::<Header>::next_packet(input, established)
  }

  fn needs_only_length(continuation: &Header, available: usize) -> bool {
    Parser::<Header>::needs_only_length(continuation, available)
  }

  fn parse(
    input: Self::Input,
    context: Context,
    bytes: &[u8],
    continuation: Header,
    ended: bool,
  ) -> ParseResult<Header, (), Header> {
    Self::parse_buffered(input, context, bytes, bytes.len(), continuation, ended)
  }

  fn parse_buffered(
    input: Self::Input,
    context: Context,
    bytes: &[u8],
    buffered: usize,
    continuation: Header,
    ended: bool,
  ) -> ParseResult<Header, (), Header> {
    // The bytes that a call may examine: none where it needs only the length, and otherwise those after the bytes that
    // it passes over, since the assembler charges no others (`HeaderParser::packet_prefix` and the two after it).
    let passed = match input.0 {
      Framing::Packet => continuation.packet_offset().unwrap_or_default(),
      Framing::Stream => 0,
    };
    let most = if continuation.needs_only_length(buffered) {
      0
    } else {
      bytes
        .len()
        .saturating_sub(passed.saturating_add(continuation.held_examined()))
    };
    let result = Parser::<Header>::parse_buffered(input, context, bytes, buffered, continuation, ended);
    assert!(
      result.examined <= most,
      "{} {most} {buffered} {context:?}",
      result.examined
    );
    let examined = u64::try_from(result.examined).unwrap();
    let (charged, all) = EXAMINED.get();
    let due = if context.last || bytes.len() == buffered {
      examined
    } else {
      0
    };
    EXAMINED.set((charged.saturating_add(due), all.saturating_add(examined)));
    result
  }

  fn has_fields(established: &Header) -> bool {
    Parser::<Header>::has_fields(established)
  }
}

pub(crate) fn fixture(name: &str) -> Vec<u8> {
  let fixture = Fixture::load(name).unwrap();
  let seed = fixture.seeds().into_iter().next().unwrap();
  let target = Target::from_name(&seed.route.target).unwrap();
  let form = seed.route.representation.as_deref();
  for end in 0..=seed.bytes.len() {
    let mut context = seed.route.context.clone();
    let length = context.len();
    context[length.checked_sub(4).unwrap()..].copy_from_slice(&u32::try_from(end).unwrap().to_be_bytes());
    let input = encode(target, form, &context, seed.file_name, &seed.bytes[..end]).unwrap();
    let reached = run(target, &input);
    assert_eq!(reached.parser(), Some(target.parser()));
    assert_ne!(reached.outcome(), "mismatch", "{name} at {end}");
    if end == seed.bytes.len() {
      assert_eq!(reached.outcome(), seed.route.outcome);
    }
  }
  seed.bytes.to_vec()
}

pub(crate) fn read<Header: MapHeader>(format: Header::Format, bytes: &[u8]) -> (Assembled<Header, ()>, Mapped) {
  let input = (Framing::Packet, format);
  let context = Context {
    packet_length: Some(bytes.len()),
    last: false,
  };
  // The storage outside the fields that some keep, which an assembler reserves before the first byte.
  let mut start = Header::default();
  start.reserve(&mut Budget::new(&Limits::new())).unwrap();
  let result = Parser::<Header>::parse(input, context, bytes, start, true);
  assert!(result.examined <= bytes.len());
  let ending = match result.outcome {
    Outcome::Parsed(fields) => Assembled::Parsed(fields),
    Outcome::PartiallyParsedByDesign(()) => Assembled::PartiallyParsedByDesign(()),
    Outcome::NeedsMoreBytes { total } => {
      assert!(total.unwrap() > bytes.len());
      Assembled::Ended {
        reason: Reason::of_kind(ReasonKind::TruncatedInput),
        fields: result.established.has_fields(),
        attempted: !bytes.is_empty(),
      }
    }
    Outcome::Malformed => Assembled::Malformed,
    Outcome::UnsupportedVersion => Assembled::UnsupportedVersion,
    // A packet that holds no header, such as a VP8 interframe, establishes nothing.
    Outcome::NoHeaderPresent => Assembled::Ended {
      reason: Reason::of_kind(ReasonKind::TruncatedInput),
      fields: result.established.has_fields(),
      attempted: true,
    },
  };
  let mapped = result
    .established
    .mapped(&ending, bytes, &mut Budget::new(&Limits::new()), 3)
    .unwrap();
  #[cfg(feature = "serde")]
  {
    let serialized = serde_json::to_string(&mapped.details).unwrap();
    let decoded: CodecDetails =
      serde_json::from_str(&serialized).unwrap_or_else(|error| panic!("{serialized}: {error}"));
    assert_eq!(decoded, mapped.details);
    assert!(decoded.fits_status(&ending.status()), "{serialized}");
  }
  (ending, mapped)
}

/// Whether `details` may stand beside a header of `status`, as the rules of the details require; a build without
/// `serde` has no rules to check.
#[cfg(feature = "serde")]
pub(crate) fn fits_status(details: &CodecDetails, status: &HeaderStatus) -> bool {
  details.fits_status(status)
}

/// Whether `details` may stand beside a header of `status`, as the rules of the details require; a build without
/// `serde` has no rules to check.
#[cfg(not(feature = "serde"))]
pub(crate) fn fits_status(_: &CodecDetails, _: &HeaderStatus) -> bool {
  true
}

pub(crate) fn deliver<Header: Fields + std::fmt::Debug>(
  format: Header::Format,
  framing: Framing,
  bytes: &[u8],
  pieces: &[&[u8]],
  limits: &Limits,
) -> Assembled<Header, ()> {
  assemble::<Header>(format, framing, bytes, pieces, limits).0
}

pub(crate) fn assemble<Header: Fields>(
  format: Header::Format,
  framing: Framing,
  bytes: &[u8],
  pieces: &[&[u8]],
  limits: &Limits,
) -> (Assembled<Header, ()>, Header) {
  let length = (framing == Framing::Packet).then_some(bytes.len());
  let (ending, header, _) = offered::<Header>(format, framing, length, pieces, limits);
  (ending.unwrap(), header)
}

/// The ending and the fields of `pieces` of a packet of `format` whose length comes with its last piece, as a
/// compressed packet's does, under `limits`.
pub(crate) fn unstated<Header: Fields>(
  format: Header::Format,
  pieces: &[&[u8]],
  limits: &Limits,
) -> (Option<Assembled<Header, ()>>, Header) {
  let (ending, header, _) = offered::<Header>(format, Framing::Packet, None, pieces, limits);
  (ending, header)
}

/// The ending of `pieces` of a packet of `format` whose length comes with its last piece, as `unstated` gives it, under
/// `work` units where stated, and the work units that it charged.
pub(crate) fn unstated_work<Header: Fields>(
  format: Header::Format,
  pieces: &[&[u8]],
  work: Option<u64>,
) -> (Option<Assembled<Header, ()>>, u64) {
  let limits = work.map_or_else(Limits::new, |work| Limits::new().with_work_units(work));
  let (ending, _, charged) = offered::<Header>(format, Framing::Packet, None, pieces, &limits);
  (ending, charged)
}

/// The ending, the fields and the work units charged of `pieces` offered to an assembler of `framing` and `format`, a
/// packet of `length` where the container states it, the last piece ending the packet, and then the input's end. The
/// work units are those of the bytes that the calls examined, but for one that the allowance cut, which may count as
/// not made (plan section 7.4, "Bound on repeated work"; the review of revision 254 of plan Phase 4, task 9).
pub(crate) fn offered<Header: Fields>(
  format: Header::Format,
  framing: Framing,
  length: Option<usize>,
  pieces: &[&[u8]],
  limits: &Limits,
) -> (Option<Assembled<Header, ()>>, Header, u64) {
  let mut budget = Budget::new(limits);
  let mut assembler = Assembler::<Counted<Header>>::new((framing, format));
  EXAMINED.set((0, 0));
  if assembler.start_packet(&mut budget, length) {
    for (index, piece) in pieces.iter().enumerate() {
      let last = index.saturating_add(1) == pieces.len();
      if !assembler.offer(&mut budget, &mut NoOptionalMemory, piece, last) {
        break;
      }
    }
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  let work = budget.usage().work_units();
  let (least, most) = EXAMINED.get();
  assert!(least <= work && work <= most, "{least} {work} {most}");
  (assembler.ending().cloned(), assembler.into_established(), work)
}

/// Every two- and three-piece split, all one-byte deliveries, every cut and every header allowance, with both enclosing
/// boundaries.
pub(crate) fn verify<Header: MapHeader + std::fmt::Debug>(format: Header::Format, name: &str) -> Mapped {
  let bytes = fixture(name);
  assert!(std::mem::size_of::<Header>() <= Header::CHARGE, "{name}");
  let (whole, mapped) = read::<Header>(format, &bytes);
  let parsed = matches!(whole, Assembled::Parsed(_));
  let partial = whole == Assembled::PartiallyParsedByDesign(());
  assert!(parsed || partial, "{name}");
  assert!(mapped.findings.is_empty(), "{name} {:?}", mapped.findings);
  let limits = Limits::new();
  for held in 1..=bytes.len() {
    // No limit makes a header that is well formed malformed.
    for [(ending, _), _] in alike_under_limits::<Header>(format, &bytes, held) {
      assert_ne!(ending, Assembled::Malformed, "{name} {held}");
    }
  }
  for framing in [Framing::Packet, Framing::Stream] {
    let assembled = |pieces: &[&[u8]]| deliver::<Header>(format, framing, &bytes, pieces, &limits);
    let single_bytes = bytes.chunks(1).collect::<Vec<_>>();
    assert_eq!(assembled(&single_bytes), whole);
    let exact = limits
      .clone()
      .with_header_bytes_per_stream(u64::try_from(Header::CHARGE.checked_add(bytes.len()).unwrap()).unwrap());
    for deliveries in [&[bytes.as_slice()][..], single_bytes.as_slice()] {
      assert_eq!(
        deliver::<Header>(format, framing, &bytes, deliveries, &exact),
        whole,
        "{name}"
      );
    }
    for first in 0..=bytes.len() {
      assert_eq!(assembled(&[&bytes[..first], &bytes[first..]]), whole, "{name} {first}");
      for second in first..=bytes.len() {
        assert_eq!(
          assembled(&[&bytes[..first], &bytes[first..second], &bytes[second..]]),
          whole
        );
      }
      let cut = &bytes[..first];
      let (expected, _) = read::<Header>(format, cut);
      let pieces = cut.chunks(1).collect::<Vec<_>>();
      assert_eq!(
        deliver::<Header>(format, framing, cut, &pieces, &limits),
        expected,
        "{name} {first}"
      );
    }
    let small = limits
      .clone()
      .with_header_bytes_per_stream(u64::try_from(Header::CHARGE.saturating_add(1)).unwrap());
    assert!(matches!(
      deliver::<Header>(format, framing, &bytes, &[&bytes], &small),
      Assembled::Ended { .. }
    ));
    let refused = limits.clone().with_work_units(0);
    assert!(matches!(
      deliver::<Header>(format, framing, &bytes, &[&bytes], &refused),
      Assembled::Ended { .. }
    ));
  }
  mapped
}
