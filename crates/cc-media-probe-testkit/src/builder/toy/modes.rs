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

//! The framing modes and the representations that a toy stream declaration states (`docs/design/toy-format.md`
//! section 2.3).

use super::constants::{ONE_BYTE_LENGTHS, PACKET_FRAMING, STREAM_FRAMING, TWO_BYTE_LENGTHS};

/// How a toy stream's bytes are delivered.
///
/// ```
/// use cc_media_probe_testkit::builder::toy::ToyFraming;
///
/// assert_eq!(ToyFraming::Packet.code(), 0);
/// assert_eq!(ToyFraming::Stream.code(), 1);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ToyFraming {
  /// Packet mode: each packet one unit of the codec's bytes.
  Packet = PACKET_FRAMING,
  /// Stream mode: the packets one byte stream.
  Stream = STREAM_FRAMING,
}

impl ToyFraming {
  /// The framing byte that a declaration writes.
  #[must_use]
  pub fn code(self) -> u8 {
    self as u8
  }
}

/// How long a toy codec unit's length field is.
///
/// ```
/// use cc_media_probe_testkit::builder::toy::ToyRepresentation;
///
/// assert_eq!(ToyRepresentation::OneByteLengths.code(), 0);
/// assert_eq!(ToyRepresentation::TwoByteLengths.code(), 1);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ToyRepresentation {
  /// One byte.
  OneByteLengths = ONE_BYTE_LENGTHS,
  /// Two bytes, big-endian.
  TwoByteLengths = TWO_BYTE_LENGTHS,
}

impl ToyRepresentation {
  /// The representation byte that a declaration writes.
  #[must_use]
  pub fn code(self) -> u8 {
    self as u8
  }
}
