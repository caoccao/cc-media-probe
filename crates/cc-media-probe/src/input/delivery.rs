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

//! `Delivery`, what one read of the internal source gave, with `Refused`, the read that a limit kept from being
//! issued, and `Failure`, the read of its input or the query of its length that failed instead.

use std::io;

use crate::Limit;

/// What one read of the internal source gave, short of a failure of its input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Delivery {
  /// This many bytes from the requested position on. 0 answers a nonempty request only at or past the end.
  Bytes(usize),
  /// The range lies behind the forward-only window, or beyond the pinned prefix while detection reads, so it can no
  /// longer be read (D9). The walker treats it as unreadable, records the reason, and goes on.
  Unavailable,
  /// A limit kept the read from being issued: the read allowance was used up before the source's end was known, or
  /// the working memory could not hold a buffer that the read requires (plan section 7.5). Nothing was read.
  Limited(Refused),
}

/// The limit that kept a read from being issued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
  /// The read allowance was used up.
  BytesRead,
  /// The working memory could not hold a buffer that the read requires.
  WorkingMemory,
}

impl Refusal {
  /// The limit that the refusal names.
  pub(crate) fn limit(self) -> Limit {
    match self {
      Refusal::BytesRead => Limit::BytesRead,
      Refusal::WorkingMemory => Limit::WorkingMemory,
    }
  }
}

/// A read of the input that a limit kept from being issued: the limit, and the position that the input's read would
/// have asked for, which the block cache aligns and the window makes at its next byte. An error gives it as where
/// reading stopped, rather than the byte beyond it that the walker wanted, as the review of plan Phase 3, task 7,
/// asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Refused {
  /// The limit that refused the read.
  pub(crate) refusal: Refusal,
  /// The position of the read that it refused.
  pub(crate) position: u64,
}

impl Refused {
  /// The read at `position` that `refusal` kept from being issued.
  pub(crate) fn at(refusal: Refusal, position: u64) -> Refused {
    Refused { refusal, position }
  }
}

/// A read of the input that failed: the position that the read asked the input for, and the input's error, which
/// ends the probe with the error of kind `SourceFailed` (R19). The position is the input's own read, which the block
/// cache aligns and the window makes at its next byte, so it is a byte that the input was asked for, never one that
/// only the walker wanted (`api.md` section 10.1, "A failed range read gives the position it asked for"). A query of
/// the input's length that fails, which the block cache asks once the read allowance is used up, has no position
/// (`api.md` section 4.4).
///
/// A fill that a read failed inside says how many bytes of its range it filled before, which a caller can still act
/// on, as the review of plan Phase 3, task 14, asked of compressed declarations whose piece a failure cut, and as the
/// maintainer chose then: the failure itself stays the one that the input gave. The header assembler of task 16 reads
/// it in every build, since the bytes of a packet that a read delivered before it failed reach their stream, which
/// keeps what they establish, as the I/O spike's case "The bytes before a failure" asked (`src/prober/tests/headers.rs`).
#[derive(Debug)]
pub(crate) struct Failure {
  /// The position of the read that failed, or none for the query of the input's length.
  pub(crate) position: Option<u64>,
  /// The input's error.
  pub(crate) cause: io::Error,
  /// The bytes of the range of a fill that it filled before the read failed, from the range's start: 0 for a
  /// failure outside a fill and for one at its first byte (`fill!`).
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) filled: usize,
}

impl Failure {
  /// The read at `position`, or the query of the length where it is none, that failed with `cause`.
  pub(crate) fn new(position: Option<u64>, cause: io::Error) -> Failure {
    // no byte filled before it, outside a fill, until `after` says otherwise
    #[cfg(any(fuzzing, cc_media_probe_repository))]
    let filled = 0;
    Failure {
      position,
      cause,
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      filled,
    }
  }

  /// The failure of a fill that filled `filled` bytes of its range before it, which only the toy walker reads until
  /// a format of the published build keeps the bytes before a failure.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn after(self, filled: usize) -> Failure {
    Failure { filled, ..self }
  }
}
