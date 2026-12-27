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

//! `ReadError`, why a reader gave no value (plan section 7.4, "Outcome"): the read ran past the bytes, which is never
//! malformed and tells the bytes that it needed, or the bytes hold a code that no syntax allows.

/// Why a read gave no value. A reader is left where the failed read stopped, and a parser gives its outcome then
/// rather than read on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReadError {
  /// The read ran past the bytes. It needed `needed` bytes from their start, the fewest with which it could end, with
  /// a value or as invalid, which is the smallest total that a parser can make progress with ("Needs more bytes").
  /// Every bit of the read that it did not read counts, a bit counting its whole byte, unless fewer bytes could make
  /// the read invalid, and a skipped emulation prevention byte counts too, since the total counts the bytes that the
  /// parser was given.
  Short {
    /// The bytes that the read needed, from the start of the reader's bytes.
    needed: usize,
  },
  /// The bytes hold a code that no syntax allows: an Exp-Golomb code of 32 leading zero bits or more, a field wider
  /// than 64 bits, or a byte sequence that a NAL unit may not hold.
  Invalid,
}

impl ReadError {
  /// The failure of a read whose `missing` bits, at least one, start at the byte that this short read lacked: it
  /// needed that byte and as many more as the rest of the bits fill. An invalid read stays invalid.
  pub(super) fn widened(self, missing: u64) -> ReadError {
    match self {
      ReadError::Short { needed } => {
        let further = missing.div_ceil(u64::from(u8::BITS)).saturating_sub(1);
        let needed = needed.saturating_add(usize::try_from(further).unwrap_or(usize::MAX));
        ReadError::Short { needed }
      }
      ReadError::Invalid => ReadError::Invalid,
    }
  }
}
