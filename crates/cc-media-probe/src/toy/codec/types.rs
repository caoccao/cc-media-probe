/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The types of the parsing contract (plan section 7.4) for the toy codec: the parser's input of framing mode and
//! representation, the context of one call, the fields, the continuation value, the outcome and the consumption.

use super::constants::{
  FRAMINGS, LENGTH_SIZES, MALFORMED_NAME, MAXIMUM_LENGTHS, NEEDS_MORE_BYTES_NAME, NO_HEADER_PRESENT_NAME, PARSED_NAME,
  PARTIALLY_PARSED_BY_DESIGN_NAME, REPRESENTATIONS,
};

/// The value that `key` stands for in `table`, a list of pairs of a value and its key.
fn looked_up<Value: Copy, Key: PartialEq + Copy>(table: &[(Value, Key)], key: Key) -> Option<Value> {
  table.iter().find_map(|&(value, known)| (known == key).then_some(value))
}

/// How the container delivers a stream's bytes (plan section 7.4, "Framing mode").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Framing {
  /// The container delivers packets, never concatenated, each in bounded pieces.
  Packet,
  /// The container delivers a byte stream cut at arbitrary points, concatenated in order.
  Stream,
}

impl Framing {
  /// The framing of a stream declaration's framing byte, or of a codec input's context, or `None` for another
  /// byte (`docs/design/toy-format.md` section 2.3).
  pub(crate) fn from_code(code: u8) -> Option<Framing> {
    looked_up(&FRAMINGS, code)
  }
}

/// The representation of the toy codec's bytes, which the stream declaration states: how long a unit's length field
/// is (plan section 7.4, "Input": length-prefixed units with a stated length size).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Representation {
  /// A length field of one byte, so a body of at most 255 bytes.
  OneByteLengths,
  /// A length field of two bytes, big-endian, which holds a parameters unit of more than 127 parameters.
  TwoByteLengths,
}

impl Representation {
  /// The representation of a stream declaration's representation byte, or of a codec input's first byte, or
  /// `None` for another byte (section 2.3).
  pub(crate) fn from_code(code: u8) -> Option<Representation> {
    looked_up(&REPRESENTATIONS, code)
  }

  /// The length of a unit's length field in the representation.
  pub(crate) fn length_size(self) -> usize {
    looked_up(&LENGTH_SIZES, self).unwrap_or_default()
  }

  /// The longest body that a unit's length field states in the representation.
  pub(crate) fn maximum_length(self) -> usize {
    looked_up(&MAXIMUM_LENGTHS, self).unwrap_or_default()
  }
}

/// What the container states about a stream for all of its calls (plan section 7.4, "Input" and "Framing mode").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Input {
  /// How the container delivers the stream's bytes.
  pub(crate) framing: Framing,
  /// The form of those bytes.
  pub(crate) representation: Representation,
}

/// What the container knows of the bytes of one call (plan section 7.4, "Input": the context the container already
/// knows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Context {
  /// In packet mode, the total length of the packet whose bytes are parsed, where the container knows it. A parser
  /// can then call a unit that runs past the packet malformed on its first piece.
  pub(crate) packet_length: Option<usize>,
}

/// The fields of the setup unit (section 3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Setup {
  /// The width.
  pub(crate) width: u16,
  /// The height.
  pub(crate) height: u16,
  /// The number of parameters that the parameters unit holds.
  pub(crate) parameter_count: u8,
  /// The flags.
  pub(crate) flags: u8,
}

/// A whole header: the setup and the sum of its parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Header {
  /// The setup unit's fields.
  pub(crate) setup: Setup,
  /// The sum of the parameters.
  pub(crate) parameter_sum: u32,
}

/// What the parser established so far, in a fixed-size form: the assembler keeps it between calls, after it has
/// dropped the bytes that gave it (plan section 7.4, "Continuation").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Continuation {
  /// The setup, once read.
  pub(crate) setup: Option<Setup>,
}

/// The outcome of one call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
  /// Every field was read.
  Parsed(Header),
  /// The setup was read, and the parameters cannot be reached without decoding: a final state.
  PartiallyParsedByDesign(Setup),
  /// More of the same packet or stream is needed, at least `total` bytes where the parser knows it. In packet mode
  /// with the packet finished, a later packet is needed.
  NeedsMoreBytes {
    /// The smallest total that the parser can make progress with, of the packet or of the bytes kept.
    total: Option<usize>,
  },
  /// Well-formed data without a header; a later packet may carry it.
  NoHeaderPresent,
  /// The bytes contradict the syntax. Running out of bytes never gives this.
  Malformed,
}

impl Outcome {
  /// The outcome's name, as fixtures record it (section 3.1).
  pub(crate) fn name(self) -> &'static str {
    match self {
      Outcome::Parsed(_) => PARSED_NAME,
      Outcome::PartiallyParsedByDesign(_) => PARTIALLY_PARSED_BY_DESIGN_NAME,
      Outcome::NeedsMoreBytes { .. } => NEEDS_MORE_BYTES_NAME,
      Outcome::NoHeaderPresent => NO_HEADER_PRESENT_NAME,
      Outcome::Malformed => MALFORMED_NAME,
    }
  }
}

/// How much of its input the parser finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Consumption {
  /// In packet mode: whether the packet is finished, so the container skips its rest.
  Packet {
    /// The parser needs nothing more of this packet.
    finished: bool,
  },
  /// In stream mode: the leading bytes that never need to be offered again.
  Stream {
    /// The count of those bytes.
    finished_bytes: usize,
  },
}

/// What one call gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ParseResult {
  /// The outcome.
  pub(crate) outcome: Outcome,
  /// How much of the input is finished.
  pub(crate) consumption: Consumption,
  /// What the next call is given: what was established, or, for a packet left unfinished, which is offered again
  /// from its start, the continuation that the call was given (`docs/design/toy-format.md` section 3.2).
  pub(crate) continuation: Continuation,
  /// What the bytes established so far, this call's among them, the fields read too: the assembler reports a header
  /// partially parsed for lack of bytes from it when no later call comes (plan section 7.4, "End of input, limits").
  pub(crate) established: Continuation,
  /// The bytes that the call examined, which the work counter is charged with.
  pub(crate) examined: usize,
}
