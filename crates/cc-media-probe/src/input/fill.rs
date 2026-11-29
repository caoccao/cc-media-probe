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

//! `fill!`, which reads a whole range from the internal source, asking again after each short read. What the source
//! can give at once is read as plain code, and only a read that must wait builds and awaits a future: the I/O
//! spike's measurement showed that an await where nothing waits costs more than a walker's own work, and G3.1
//! approved the walker on that condition (spike README, sections 5 and 6).

use super::InternalSource;

/// How far a range was filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Filled {
  /// Every byte of the range.
  Complete,
  /// The input ended after this many bytes of the range.
  End(usize),
}

/// Where a fill stands after the reads that the source could give at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Progress {
  /// The fill is over.
  Done(Filled),
  /// This many bytes are filled, and the next read must wait.
  Waiting(usize),
}

/// The reads of a fill that the source can give at once.
pub(crate) fn fill_now<Source: InternalSource>(source: &mut Source, position: u64, buffer: &mut [u8]) -> Progress {
  let mut done = 0_usize;
  while let Some(rest) = buffer.get_mut(done..).filter(|rest| !rest.is_empty()) {
    let Some(count) = source.read_now(advanced(position, done), rest) else {
      return Progress::Waiting(done);
    };
    if count == 0 {
      return Progress::Done(Filled::End(done));
    }
    done = done.saturating_add(count);
  }
  Progress::Done(Filled::Complete)
}

/// The rest of a fill, from `done` bytes on, through reads that may wait.
pub(crate) async fn fill_rest<Source: InternalSource>(
  source: &mut Source,
  position: u64,
  buffer: &mut [u8],
  mut done: usize,
) -> Filled {
  while let Some(rest) = buffer.get_mut(done..).filter(|rest| !rest.is_empty()) {
    let count = source.read_at(advanced(position, done), rest).await;
    if count == 0 {
      return Filled::End(done);
    }
    done = done.saturating_add(count);
  }
  Filled::Complete
}

/// The position `done` bytes after `position`.
fn advanced(position: u64, done: usize) -> u64 {
  position.saturating_add(u64::try_from(done).unwrap_or(u64::MAX))
}

/// Fills `buffer` from `position` on, inside an async function, and gives the `Filled` of the range: the reads that
/// the source can give at once run as plain code, and only a read that must wait builds and awaits `fill_rest`.
macro_rules! fill {
  ($source:expr, $position:expr, $buffer:expr) => {
    match $crate::input::fill_now($source, $position, $buffer) {
      $crate::input::Progress::Done(filled) => filled,
      $crate::input::Progress::Waiting(done) => $crate::input::fill_rest($source, $position, $buffer, done).await,
    }
  };
}

pub(crate) use fill;

#[cfg(test)]
mod tests {
  use std::future::Future;
  use std::pin::pin;
  use std::task::{Context, Poll, Waker};

  use super::{Filled, Progress, fill_now};
  use crate::input::{InternalSource, Memory, poll_once};

  /// Bytes that give at most two bytes a read, and only through a read that waits once before it gives them.
  struct Waiting<'bytes> {
    bytes: &'bytes [u8],
    pending: bool,
  }

  /// A future that is pending once before it gives its value.
  struct PendingOnce {
    value: usize,
    pending: bool,
  }

  impl Future for PendingOnce {
    type Output = usize;

    fn poll(mut self: std::pin::Pin<&mut Self>, context: &mut Context<'_>) -> Poll<usize> {
      if self.pending {
        self.pending = false;
        context.waker().wake_by_ref();
        return Poll::Pending;
      }
      Poll::Ready(self.value)
    }
  }

  impl InternalSource for Waiting<'_> {
    fn read_at(&mut self, position: u64, buffer: &mut [u8]) -> impl Future<Output = usize> {
      let start = usize::try_from(position).unwrap().min(self.bytes.len());
      let available = &self.bytes[start..];
      let count = buffer.len().min(available.len()).min(2);
      buffer[..count].copy_from_slice(&available[..count]);
      PendingOnce {
        value: count,
        pending: self.pending,
      }
    }

    fn read_now(&mut self, _position: u64, _buffer: &mut [u8]) -> Option<usize> {
      None
    }

    fn delivered_before(&self, position: u64) -> bool {
      position <= self.bytes.len() as u64
    }

    fn length(&self) -> Option<u64> {
      None
    }
  }

  async fn filled<Source: InternalSource>(source: &mut Source, position: u64, buffer: &mut [u8]) -> Filled {
    fill!(source, position, buffer)
  }

  /// Polls `future` until it is ready, with a waker that does nothing, and gives its output and the polls it took.
  fn run<Output>(future: impl Future<Output = Output>) -> (Output, usize) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    for polls in 1..100 {
      if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
        return (output, polls);
      }
    }
    panic!("the future was never ready");
  }

  #[test]
  fn fills_from_memory_at_once_up_to_the_end() {
    let bytes = [1, 2, 3, 4, 5];
    let mut source = Memory::new(&bytes);
    let mut buffer = [0; 3];
    assert_eq!(fill_now(&mut source, 1, &mut buffer), Progress::Done(Filled::Complete));
    assert_eq!(buffer, [2, 3, 4]);
    assert_eq!(poll_once(filled(&mut source, 3, &mut buffer)), Some(Filled::End(2)));
    assert_eq!(&buffer[..2], [4, 5]);
    assert_eq!(poll_once(filled(&mut source, 9, &mut buffer)), Some(Filled::End(0)));
    assert_eq!(poll_once(filled(&mut source, 0, &mut [])), Some(Filled::Complete));
  }

  #[test]
  fn waits_for_each_read_that_must_wait_and_asks_again_after_a_short_one() {
    let bytes = [1, 2, 3, 4, 5];
    let mut buffer = [0; 5];
    let mut source = Waiting {
      bytes: &bytes,
      pending: true,
    };
    assert_eq!(fill_now(&mut source, 0, &mut buffer), Progress::Waiting(0));
    assert_eq!(poll_once(filled(&mut source, 0, &mut buffer)), None);
    let (filled_range, polls) = run(filled(&mut source, 0, &mut buffer));
    assert_eq!((filled_range, buffer), (Filled::Complete, bytes));
    assert_eq!(polls, 4);
    let mut longer = [0; 7];
    let (filled_range, _) = run(filled(&mut source, 0, &mut longer));
    assert_eq!(filled_range, Filled::End(5));
    assert_eq!((source.delivered_before(5), source.length()), (true, None));
  }
}
