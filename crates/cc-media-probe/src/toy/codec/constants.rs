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

//! The constants of the toy codec, which `docs/design/toy-format.md` section 3 defines.

use super::types::Representation;
use crate::codecs::Framing;
use crate::toy::constants::{ONE_BYTE_LENGTHS, PACKET_FRAMING, STREAM_FRAMING, TWO_BYTE_LENGTHS};

/// The length of a unit's kind byte, which comes first: a payload unit is known by it alone (section 3.1).
pub const KIND_LENGTH: usize = 1;
/// The length field of a unit in the representation with one-byte lengths (section 3.1).
pub const ONE_BYTE_LENGTH_SIZE: usize = 1;
/// The length field of a unit in the representation with two-byte lengths (section 3.1).
pub const TWO_BYTE_LENGTH_SIZE: usize = 2;
/// The longest body that a one-byte length field states (section 3.1).
pub const ONE_BYTE_MAXIMUM_LENGTH: usize = 255;
/// The longest body that a two-byte length field states (section 3.1).
pub const TWO_BYTE_MAXIMUM_LENGTH: usize = 65_535;
/// A unit of payload, which carries no header (section 3.1).
pub const PAYLOAD_KIND: u8 = 0;
/// The setup unit: width, height, parameter count and flags (section 3.1).
pub const SETUP_KIND: u8 = 1;
/// The parameters unit, whose length only the setup's parameter count tells (section 3.1).
pub const PARAMETERS_KIND: u8 = 2;
/// The length of the setup unit's body (section 3.1).
pub const SETUP_LENGTH: usize = 6;
/// The length of one parameter (section 3.1).
pub const PARAMETER_LENGTH: usize = 2;
/// The flag of the setup unit that says the parameters cannot be read without decoding, bit 0 (section 3.1).
pub const NEEDS_DECODING_FLAG: u8 = 0b0000_0001;
/// The stated size of the continuation value, which counts toward a stream's header limit (plan section 7.4): the
/// setup's six bytes and whether it was read, at the setup's alignment of two bytes, at least the size of
/// `Continuation`, as a test checks.
pub const CONTINUATION_SIZE: usize = 8;

/// Each framing mode with the byte that states it (`docs/design/toy-format.md` section 2.3).
pub const FRAMINGS: [(Framing, u8); 2] = [(Framing::Packet, PACKET_FRAMING), (Framing::Stream, STREAM_FRAMING)];
/// Each representation with the byte that states it (section 2.3).
pub const REPRESENTATIONS: [(Representation, u8); 2] = [
  (Representation::OneByteLengths, ONE_BYTE_LENGTHS),
  (Representation::TwoByteLengths, TWO_BYTE_LENGTHS),
];
/// The length of the units' length field in each representation (section 3.1).
pub const LENGTH_SIZES: [(usize, Representation); 2] = [
  (ONE_BYTE_LENGTH_SIZE, Representation::OneByteLengths),
  (TWO_BYTE_LENGTH_SIZE, Representation::TwoByteLengths),
];
/// The longest body that a unit's length field states in each representation (section 3.1).
pub const MAXIMUM_LENGTHS: [(usize, Representation); 2] = [
  (ONE_BYTE_MAXIMUM_LENGTH, Representation::OneByteLengths),
  (TWO_BYTE_MAXIMUM_LENGTH, Representation::TwoByteLengths),
];
