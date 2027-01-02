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

//! `parse`, the toy codec's parser (`docs/design/toy-format.md` section 3): a pure function of the stream's input,
//! the context of the call, the bytes, the continuation value and whether the packet or stream has ended. The same
//! arguments always give the same result. It is the I/O spike's parser, which G3.1 accepted, ported whole.
//!
//! Each unit is decided as soon as its bytes allow: at a unit boundary in packet mode the parser asks for the kind
//! byte alone, since a payload kind ends the packet's part of the header, and a unit whose kind, length or place
//! contradicts the syntax is malformed once those bytes are there, before its body is needed. The syntax fixes the
//! length of a setup and of a parameters unit, so their kind byte with a packet's known length, and each byte of
//! their length field, can already rule them out: a unit that cannot fit is malformed at its kind byte, and one
//! whose length field states another length at the first byte of the field that differs. So the parser asks for
//! such a field one byte at a time, the smallest total that it can make progress with (plan section 7.4), and for a
//! payload's free length the whole field.
//!
//! In packet mode the assembler offers an unfinished packet again from its start, so a result that leaves the
//! packet unfinished hands back the continuation that the call was given: what the packet's own units establish is
//! read again from its bytes, and a setup met while parameters are pending is always a second setup. What the call
//! established, a setup read among it, is given beside it, for the assembler to report if no later call comes.

use super::constants::{
  CONTINUATION_SIZE, KIND_LENGTH, NEEDS_DECODING_FLAG, PARAMETER_LENGTH, PARAMETERS_KIND, PAYLOAD_KIND, SETUP_KIND,
  SETUP_LENGTH,
};
use super::types::{Continuation, Header, Input, Outcome, ParseResult, Representation, Setup};
use crate::codecs::{Consumption, Context, Framing, HeaderParser, PACKET_FINISHED, PACKET_UNFINISHED};
use crate::utilities::ByteReader;

/// The toy codec's parser, which the header assembler drives (`codecs::HeaderParser`): a header is a setup and,
/// unless its count is 0 or its flag is set, its parameters; a header is partially parsed by design with its setup
/// alone, and a setup read is a field read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ToyCodec;

impl HeaderParser for ToyCodec {
  type Input = Input;
  type Continuation = Continuation;
  type Header = Header;
  type Partial = Setup;

  const CONTINUATION_SIZE: usize = CONTINUATION_SIZE;

  fn framing(input: Input) -> Framing {
    input.framing
  }

  fn parse(input: Input, context: Context, bytes: &[u8], continuation: Continuation, ended: bool) -> ParseResult {
    parse(input, context, bytes, continuation, ended)
  }

  /// A setup read whole stands for the packets after it, which can bring its parameters.
  fn next_packet(_input: Input, established: &Continuation) -> Continuation {
    *established
  }

  fn has_fields(established: &Continuation) -> bool {
    established.setup.is_some()
  }
}

/// Parses the units of `bytes`: a packet's bytes so far in packet mode, or the bytes kept of the stream in stream
/// mode. `ended` says that the packet's last piece, or the stream's last byte, is among them.
pub(crate) fn parse(
  input: Input,
  context: Context,
  bytes: &[u8],
  continuation: Continuation,
  ended: bool,
) -> ParseResult {
  let header_length = KIND_LENGTH.saturating_add(input.representation.length_size());
  let packet_end = context.packet_length.filter(|_| input.framing == Framing::Packet);
  let mut scan = Scan {
    framing: input.framing,
    received: continuation,
    continuation,
    offset: 0,
    length: bytes.len(),
  };
  loop {
    let rest = bytes.get(scan.offset..).unwrap_or_default();
    // kind (section 3.1)
    let Some(&kind) = rest.first() else {
      let packet_over = packet_end.is_some_and(|end| scan.offset >= end);
      return scan.incomplete(true, KIND_LENGTH, ended || packet_over);
    };
    match kind {
      PAYLOAD_KIND if input.framing == Framing::Packet => return scan.payload(),
      PAYLOAD_KIND => {}
      SETUP_KIND if scan.continuation.setup.is_none() => {}
      PARAMETERS_KIND if scan.continuation.setup.is_some() => {}
      _ => return scan.malformed(KIND_LENGTH),
    }
    let fixed_length = fixed_length(kind, scan.continuation);
    let smallest_unit = header_length.saturating_add(fixed_length.unwrap_or_default());
    if packet_end.is_some_and(|end| scan.offset.saturating_add(smallest_unit) > end) {
      return scan.malformed(KIND_LENGTH);
    }
    // length (section 3.1)
    let field = rest.get(KIND_LENGTH..).unwrap_or_default();
    let contradiction = fixed_length.and_then(|length| first_contradiction(input.representation, field, length));
    if let Some(index) = contradiction {
      return scan.malformed(KIND_LENGTH.saturating_add(index).saturating_add(1));
    }
    let Some(length) = read_length(input.representation, rest.get(KIND_LENGTH..header_length)) else {
      let next_byte = KIND_LENGTH.saturating_add(field.len()).saturating_add(1);
      return scan.incomplete(false, fixed_length.map_or(header_length, |_| next_byte), ended);
    };
    let unit_length = header_length.saturating_add(length);
    let unit_end = scan.offset.saturating_add(unit_length);
    // body (section 3.1)
    let Some(body) = rest.get(header_length..unit_length) else {
      return scan.incomplete(false, unit_length, ended);
    };
    match kind {
      PAYLOAD_KIND => scan.offset = unit_end,
      SETUP_KIND => {
        let Some(setup) = read_setup(body) else {
          return scan.done(Outcome::Malformed, unit_end);
        };
        if setup.parameter_count == 0 {
          let header = Header {
            setup,
            parameter_sum: 0,
          };
          return scan.done(Outcome::Parsed(header), unit_end);
        }
        if setup.flags & NEEDS_DECODING_FLAG != 0 {
          return scan.done(Outcome::PartiallyParsedByDesign(setup), unit_end);
        }
        if parameters_length(setup) > input.representation.maximum_length() {
          return scan.done(Outcome::Malformed, unit_end);
        }
        scan.continuation.setup = Some(setup);
        scan.offset = unit_end;
      }
      PARAMETERS_KIND => {
        let header = scan.continuation.setup.and_then(|setup| read_parameters(setup, body));
        return scan.done(header.map_or(Outcome::Malformed, Outcome::Parsed), unit_end);
      }
      _ => return scan.done(Outcome::Malformed, unit_end),
    }
  }
}

/// The body length that a unit of `kind` must state, where the syntax fixes it: a setup holds exactly its fields,
/// and a parameters unit exactly the setup's count of parameters. A payload's length is free.
fn fixed_length(kind: u8, continuation: Continuation) -> Option<usize> {
  match kind {
    SETUP_KIND => Some(SETUP_LENGTH),
    PARAMETERS_KIND => continuation.setup.map(parameters_length),
    _ => None,
  }
}

/// The length of the parameters that `setup` counts.
fn parameters_length(setup: Setup) -> usize {
  usize::from(setup.parameter_count).saturating_mul(PARAMETER_LENGTH)
}

/// The index of the first byte of a length field, of which `field` holds the bytes that are there, that differs
/// from the field that states `length` in the representation, big-endian. A fixed length always fits the field,
/// since a setup whose parameters the field cannot state is malformed before them.
fn first_contradiction(representation: Representation, field: &[u8], length: usize) -> Option<usize> {
  let encoded = length.to_be_bytes();
  let stated = encoded
    .get(encoded.len().saturating_sub(representation.length_size())..)
    .unwrap_or_default();
  field.iter().zip(stated).position(|(byte, expected)| byte != expected)
}

/// The body length that a unit's length field states, from the field's bytes once they are all there.
fn read_length(representation: Representation, field: Option<&[u8]>) -> Option<usize> {
  match (representation, field?) {
    (Representation::OneByteLengths, &[length]) => Some(usize::from(length)),
    (Representation::TwoByteLengths, &[high, low]) => Some(usize::from(u16::from_be_bytes([high, low]))),
    _ => None,
  }
}

/// The state of one call: how far it has scanned, what it has established, and the continuation that it was given.
struct Scan {
  framing: Framing,
  received: Continuation,
  continuation: Continuation,
  offset: usize,
  length: usize,
}

impl Scan {
  /// The bytes end before a whole unit, `needed` bytes long from the scan's offset. In packet mode a packet that
  /// has ended at a unit's boundary is finished and the header continues in a later packet, while a unit cut by
  /// its packet's end is malformed. In stream mode the bytes before the offset are finished, and running out of bytes
  /// at the stream's end is never malformed. A packet or a stream that ends at a boundary ahead of any setup holds no
  /// header, since none began. A packet left unfinished is offered again
  /// from its start, with the continuation that the call was given, while what its units established is kept
  /// beside it.
  fn incomplete(self, at_boundary: bool, needed: usize, ended: bool) -> ParseResult {
    let none_began = ended && at_boundary && self.continuation.setup.is_none();
    let (outcome, consumption) = match self.framing {
      Framing::Packet if none_began => (Outcome::NoHeaderPresent, PACKET_FINISHED),
      Framing::Stream if none_began => {
        let finished_bytes = self.offset;
        (Outcome::NoHeaderPresent, Consumption::Stream { finished_bytes })
      }
      Framing::Packet if ended && at_boundary => (Outcome::NeedsMoreBytes { total: None }, PACKET_FINISHED),
      Framing::Packet if ended => (Outcome::Malformed, PACKET_FINISHED),
      Framing::Packet => {
        let total = Some(self.offset.saturating_add(needed));
        (Outcome::NeedsMoreBytes { total }, PACKET_UNFINISHED)
      }
      Framing::Stream => {
        let total = (!at_boundary).then_some(needed);
        let finished_bytes = self.offset;
        (
          Outcome::NeedsMoreBytes { total },
          Consumption::Stream { finished_bytes },
        )
      }
    };
    let given_back = if consumption == PACKET_UNFINISHED {
      self.received
    } else {
      self.continuation
    };
    let examined = self.length;
    ParseResult {
      continuation: given_back,
      ..self.result(outcome, consumption, examined)
    }
  }

  /// A payload unit in packet mode, known by its kind byte alone: the packet carries nothing more of the header.
  /// A packet that starts with one, before any setup, has no header at all.
  fn payload(self) -> ParseResult {
    let outcome = if self.continuation.setup.is_none() && self.offset == 0 {
      Outcome::NoHeaderPresent
    } else {
      Outcome::NeedsMoreBytes { total: None }
    };
    let examined = self.offset.saturating_add(KIND_LENGTH);
    self.result(outcome, PACKET_FINISHED, examined)
  }

  /// A unit that its first `examined` bytes already contradict: an unknown kind, parameters before any setup, a
  /// second setup while parameters are pending, a unit that cannot fit in the packet's known length, or a byte of a
  /// length field that its kind or the setup rules out. The rest of the unit is never needed.
  fn malformed(self, examined: usize) -> ParseResult {
    let end = self.offset.saturating_add(examined);
    self.done(Outcome::Malformed, end)
  }

  /// A final outcome after the unit that ends at `unit_end`.
  fn done(self, outcome: Outcome, unit_end: usize) -> ParseResult {
    let consumption = match self.framing {
      Framing::Packet => PACKET_FINISHED,
      Framing::Stream => Consumption::Stream {
        finished_bytes: unit_end,
      },
    };
    self.result(outcome, consumption, unit_end)
  }

  /// The result of the call: `outcome` and `consumption` after `examined` bytes, with what the call established as
  /// both its continuation and what it established.
  fn result(self, outcome: Outcome, consumption: Consumption, examined: usize) -> ParseResult {
    ParseResult {
      outcome,
      consumption,
      continuation: self.continuation,
      established: self.continuation,
      examined,
      waited_at: None,
    }
  }
}

/// The setup unit's fields, from a body of exactly its length (section 3.1).
fn read_setup(body: &[u8]) -> Option<Setup> {
  let body: &[u8; SETUP_LENGTH] = body.try_into().ok()?;
  let mut reader = ByteReader::new(body);
  // width (section 3.1)
  let width = reader.big_endian::<u16>().ok()?;
  // height (section 3.1)
  let height = reader.big_endian::<u16>().ok()?;
  // parameter count and flags (section 3.1)
  let [parameter_count, flags] = reader.array().ok()?;
  Some(Setup {
    width,
    height,
    parameter_count,
    flags,
  })
}

/// The header, from the parameters unit, which holds exactly the setup's count of parameters (section 3.1).
fn read_parameters(setup: Setup, body: &[u8]) -> Option<Header> {
  if body.len() != parameters_length(setup) {
    return None;
  }
  let parameter_sum = body
    .as_chunks::<PARAMETER_LENGTH>()
    .0
    .iter()
    .map(|parameter| u32::from(u16::from_be_bytes(*parameter)))
    .fold(0_u32, u32::saturating_add);
  Some(Header { setup, parameter_sum })
}
