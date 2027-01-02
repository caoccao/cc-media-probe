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

//! `Pending`, what decides a header parser's next call (plan section 7.4, "When the assembler calls again"): the total
//! that the parser stated, whether a byte arrived since, and, in packet mode, the packet's known length and whether the
//! parser finished the packet; and `Absence`, what the packets so far show of a header that was not found.

/// What decides the parser's next call.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pending {
  /// The smallest total that the parser stated it can make progress with.
  pub(super) stated_total: Option<usize>,
  /// Whether that total is the end of a structure, which the call waited for before it read on, so that the bytes held
  /// before it, which no call examined, can still show the structure malformed.
  pub(super) structure_end: bool,
  /// Whether a byte arrived since the last call.
  pub(super) new_bytes: bool,
  /// The packet's known length, in packet mode.
  pub(super) packet_length: Option<usize>,
  /// Whether the parser needs nothing more of the packet, in packet mode.
  pub(super) packet_finished: bool,
}

/// What the packets offered so far show of a header that was not found, which the end of a walk reads (plan section 7.4,
/// "A stream without a header").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Absence {
  /// No packet came.
  #[default]
  NoPacket,
  /// None of the packets holds a header, or a part of one, as where none brought a byte.
  NoHeader,
  /// A packet began a header that it did not complete, or said that one can still come, so that the stream has one
  /// that was cut short, whatever the packets after it hold (the review of plan revision 372).
  Open,
}

impl Absence {
  /// What the packets show with one more, or with the stream, at whose end the parser still `waits` or does not.
  pub(super) fn after(self, waits: bool) -> Absence {
    if waits { Absence::Open } else { self }
  }
}
