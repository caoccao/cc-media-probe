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
//! `Delivery`, what one read of the internal source gave, and `Failure`, the read of its input that failed instead.

use std::io;

/// What one read of the internal source gave, short of a failure of its input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Delivery {
  /// This many bytes from the requested position on. 0 answers a nonempty request only at or past the end.
  Bytes(usize),
  /// The range lies behind the forward-only window, or beyond the pinned prefix while detection reads, so it can no
  /// longer be read (D9). The walker treats it as unreadable, records the reason, and goes on.
  Unavailable,
}

/// A read of the input that failed: the position that the read asked the input for, and the input's error, which
/// ends the probe with the error of kind `SourceFailed` (R19). The position is the input's own read, which the block
/// cache aligns and the window makes at its next byte, so it is a byte that the input was asked for, never one that
/// only the walker wanted (`api.md` section 10.1, "A failed range read gives the position it asked for").
#[derive(Debug)]
pub(crate) struct Failure {
  /// The position of the read that failed.
  pub(crate) position: u64,
  /// The input's error.
  pub(crate) cause: io::Error,
}
