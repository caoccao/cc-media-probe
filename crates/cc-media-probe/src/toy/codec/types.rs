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

//! The toy codec's types of the parsing contract (plan section 7.4), whose shared types are the header assembler's
//! (`codecs::assemble`): the parser's input of framing mode and representation, the fields and the continuation
//! value.

use super::constants::{FRAMINGS, LENGTH_SIZES, MAXIMUM_LENGTHS, REPRESENTATIONS};
use crate::codecs::Framing;

/// The value that `key` stands for in `table`, a list of pairs of a value and its key.
fn looked_up<Value: Copy, Key: PartialEq + Copy>(table: &[(Value, Key)], key: Key) -> Option<Value> {
  table.iter().find_map(|&(value, known)| (known == key).then_some(value))
}

/// The framing of a stream declaration's framing byte, or of a codec input's context, or `None` for another byte
/// (`docs/design/toy-format.md` section 2.3).
pub(crate) fn framing_of_code(code: u8) -> Option<Framing> {
  looked_up(&FRAMINGS, code)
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

/// The outcome of one call of the toy codec's parser, with its fields.
pub(crate) type Outcome = crate::codecs::Outcome<Header, Setup>;
/// What one call of the toy codec's parser gives.
pub(crate) type ParseResult = crate::codecs::ParseResult<Header, Setup, Continuation>;
