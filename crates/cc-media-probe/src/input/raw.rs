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

//! The raw inputs under the internal source: positional ones, which the block cache reads, and sequential ones,
//! which the forward-only window reads, with `retried!`, which retries `ErrorKind::Interrupted` as `api.md` section
//! 4.4 asks.

use std::io;

/// A raw input that reads at a position: a caller's positional source, blocking or async, or a seekable reader.
pub(crate) trait RawPositional {
  /// Reads at most `buffer.len()` bytes at `position`. A short read is allowed.
  async fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> io::Result<usize>;

  /// The input's length, or `None` where it does not know it.
  async fn length(&mut self) -> io::Result<Option<u64>>;
}

/// A raw input that reads forward only: a reader that cannot seek.
pub(crate) trait RawSequential {
  /// Reads at most `buffer.len()` bytes where the input stands.
  async fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize>;
}

/// Evaluates `$call`, an expression that gives an `io::Result`, again for as long as it fails with
/// `ErrorKind::Interrupted`, as the standard library's `read_exact` retries a read, and gives its result. A macro,
/// so that one definition serves every call, blocking or awaited.
macro_rules! retried {
  ($call:expr) => {
    loop {
      match $call {
        Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
        result => break result,
      }
    }
  };
}

pub(crate) use retried;

#[cfg(test)]
mod tests {
  use std::io;

  #[test]
  fn retries_an_interrupted_call_and_gives_any_other_result() {
    let mut answers = vec![
      Ok(3),
      Err(io::Error::other("failed")),
      Err(io::Error::from(io::ErrorKind::Interrupted)),
    ];
    let mut call = || answers.pop().unwrap();
    let failed: io::Result<i32> = retried!(call());
    assert_eq!(failed.unwrap_err().kind(), io::ErrorKind::Other);
    let read: io::Result<i32> = retried!(call());
    assert_eq!(read.unwrap(), 3);
    assert!(answers.is_empty());
  }
}
