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
//! holds at once is read as plain code, and only a read that must wait builds and awaits a future: the I/O spike's
//! measurement showed that an await where nothing waits costs more than a walker's own work, and G3.1 approved the
//! walker on that condition (plan Phase 3, task 2).
//!
//! A buffer that a read requires, which the working memory refused, is asked for again once the caller's room gave
//! back optional memory, a step at a time, as a buffer that the walk requires is (plan section 7.5, "Optional memory
//! gives way"): the texts of the reasons that wait for the stream inventory, which the source cannot reach, as the
//! fourth review of plan Phase 3, task 13, asked. The source refuses such a buffer before it reads, so the read
//! asked again reads what the refused one would have. Only a read that asks the input can need one: what the source
//! gives at once, it holds (`InternalSource::read_now`).

use super::{Budget, Delivery, Failure, InternalSource, Refusal, Refused, Room};
use crate::utilities::widen;

/// How far a range was filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Filled {
  /// Every byte of the range.
  Complete,
  /// The input ended after this many bytes of the range.
  End(usize),
  /// The rest of the range after this many bytes can no longer be read: it lies behind a forward-only input's window,
  /// or beyond its pinned prefix while detection reads (D9). The bytes before it were filled, so a judgment that
  /// they already decide still stands.
  Unavailable(usize),
  /// A limit kept the rest of the range after this many bytes from being read (plan section 7.5): the read
  /// allowance, or the working memory of a buffer that the read requires.
  Limited(usize, Refused),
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
pub(crate) fn fill_now<Source: InternalSource>(
  source: &mut Source,
  budget: &mut Budget,
  position: u64,
  buffer: &mut [u8],
) -> Progress {
  let mut done = 0_usize;
  while let Some(rest) = buffer.get_mut(done..).filter(|rest| !rest.is_empty()) {
    let Some(delivery) = source.read_now(budget, advanced(position, done), rest) else {
      return Progress::Waiting(done);
    };
    if let Some(filled) = settle(delivery, &mut done) {
      return Progress::Done(filled);
    }
  }
  Progress::Done(Filled::Complete)
}

/// The rest of a fill, from `done` bytes on, through reads that may wait, where `room` gives back optional memory
/// for a buffer that a read requires.
pub(crate) async fn fill_rest<Source: InternalSource, Space: Room + ?Sized>(
  source: &mut Source,
  budget: &mut Budget,
  room: &mut Space,
  position: u64,
  buffer: &mut [u8],
  mut done: usize,
) -> Result<Filled, Failure> {
  while let Some(rest) = buffer.get_mut(done..).filter(|rest| !rest.is_empty()) {
    let delivery = source.read_at(budget, advanced(position, done), rest).await;
    #[cfg(feature = "zlib")]
    let delivery = delivery.map_err(|failure| failure.after(done));
    let delivery = delivery?;
    if gives_way(delivery, budget, room) {
      continue;
    }
    if let Some(filled) = settle(delivery, &mut done) {
      return Ok(filled);
    }
  }
  Ok(Filled::Complete)
}

/// Whether `delivery` is a read that the working memory refused a buffer for and `room` gave back optional memory,
/// so that the read is asked again.
fn gives_way<Space: Room + ?Sized>(delivery: Delivery, budget: &mut Budget, room: &mut Space) -> bool {
  let refused = matches!(
    delivery,
    Delivery::Limited(Refused {
      refusal: Refusal::WorkingMemory,
      ..
    })
  );
  refused && room.make_room(budget)
}

/// Counts a delivery into `done`, or gives the fill's end.
fn settle(delivery: Delivery, done: &mut usize) -> Option<Filled> {
  match delivery {
    Delivery::Bytes(0) => Some(Filled::End(*done)),
    Delivery::Bytes(count) => {
      *done = done.saturating_add(count);
      None
    }
    Delivery::Unavailable => Some(Filled::Unavailable(*done)),
    Delivery::Limited(refused) => Some(Filled::Limited(*done, refused)),
  }
}

/// The position `done` bytes after `position`.
fn advanced(position: u64, done: usize) -> u64 {
  position.saturating_add(widen(done))
}

/// Fills `buffer` from `position` on, inside an async function, under the budget `$budget`, where the room `$room`
/// gives back optional memory for a buffer that a read requires, and gives `Result<Filled, Failure>`: the reads that
/// the source can give at once run as plain code, and only a read that must wait builds and awaits `fill_rest`. A
/// failure gives the position of the input's read that failed, which the source knows, and, with the `zlib` feature,
/// the bytes of `buffer` filled before it (`Failure`).
macro_rules! fill {
  ($source:expr, $budget:expr, $room:expr, $position:expr, $buffer:expr) => {
    match $crate::input::fill_now($source, $budget, $position, $buffer) {
      $crate::input::Progress::Done(filled) => Ok(filled),
      $crate::input::Progress::Waiting(done) => {
        $crate::input::fill_rest($source, $budget, $room, $position, $buffer, done).await
      }
    }
  };
}

pub(crate) use fill;

#[cfg(test)]
mod tests {
  use std::io;

  use super::{Filled, Progress, fill_now};
  use crate::input::tests::{Scripted, run};
  use crate::input::{
    BlockCache, Budget, Failure, InternalSource, Memory, NoOptionalMemory, Refusal, Refused, Room, Seekable, poll_once,
  };
  use crate::{Limit, Limits};

  async fn filled<Source: InternalSource>(
    source: &mut Source,
    position: u64,
    buffer: &mut [u8],
  ) -> Result<Filled, Failure> {
    filled_under(
      source,
      &mut Budget::new(&Limits::new()),
      &mut NoOptionalMemory,
      position,
      buffer,
    )
    .await
  }

  async fn filled_under<Source: InternalSource, Space: Room + ?Sized>(
    source: &mut Source,
    budget: &mut Budget,
    room: &mut Space,
    position: u64,
    buffer: &mut [u8],
  ) -> Result<Filled, Failure> {
    fill!(source, budget, room, position, buffer)
  }

  /// Optional memory of `bytes` that the caller holds and gives back once, as a text that waits for the stream
  /// inventory.
  struct Waiting {
    bytes: u64,
  }

  impl Room for Waiting {
    fn make_room(&mut self, budget: &mut Budget) -> bool {
      budget.release_memory(self.bytes);
      std::mem::take(&mut self.bytes) > 0
    }
  }

  #[test]
  fn fills_from_memory_at_once_up_to_the_end() {
    let bytes = [1, 2, 3, 4, 5];
    let mut source = Memory::new(&bytes);
    let mut buffer = [0; 3];
    let mut budget = Budget::new(&Limits::new());
    assert_eq!(
      fill_now(&mut source, &mut budget, 1, &mut buffer),
      Progress::Done(Filled::Complete)
    );
    assert_eq!(buffer, [2, 3, 4]);
    let ended = poll_once(filled(&mut source, 3, &mut buffer)).unwrap().unwrap();
    assert_eq!((ended, &buffer[..2]), (Filled::End(2), &[4, 5][..]));
    let past = poll_once(filled(&mut source, 9, &mut buffer)).unwrap().unwrap();
    assert_eq!(past, Filled::End(0));
    let empty = poll_once(filled(&mut source, 0, &mut [])).unwrap().unwrap();
    assert_eq!(empty, Filled::Complete);
    assert_eq!(source.bytes_read(), 5);
  }

  #[test]
  fn waits_for_each_read_that_must_wait_and_asks_again_after_a_short_one() {
    let bytes = [1, 2, 3, 4, 5];
    let mut buffer = [0; 5];
    let mut source = Scripted::waiting(&bytes);
    let mut budget = Budget::new(&Limits::new());
    assert_eq!(fill_now(&mut source, &mut budget, 0, &mut buffer), Progress::Waiting(0));
    assert!(poll_once(filled(&mut source, 0, &mut buffer)).is_none());
    let (filled_range, polls) = run(filled(&mut source, 0, &mut buffer));
    assert_eq!((filled_range.unwrap(), buffer), (Filled::Complete, bytes));
    assert_eq!(polls, 4);
    let mut longer = [0; 7];
    let (filled_range, _) = run(filled(&mut source, 0, &mut longer));
    assert_eq!(filled_range.unwrap(), Filled::End(5));
  }

  #[test]
  fn gives_the_position_of_a_read_that_failed_and_a_range_that_is_unavailable() {
    let mut buffer = [0; 6];
    let mut source = Scripted::failing(b"abcd", 2, io::ErrorKind::PermissionDenied);
    let (failed, _) = run(filled(&mut source, 0, &mut buffer));
    let failure = failed.unwrap_err();
    assert_eq!(failure.position, Some(2));
    #[cfg(feature = "zlib")]
    assert_eq!(failure.filled, 2);
    assert_eq!(failure.cause.kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(&buffer[..2], b"ab");
    let mut source = Scripted::unavailable_from(b"abcd", 3);
    let (cut, _) = run(filled(&mut source, 0, &mut buffer));
    assert_eq!((cut.unwrap(), &buffer[..4]), (Filled::Unavailable(4), &b"abcd"[..]));
  }

  #[test]
  fn stops_where_a_limit_refuses_the_rest_and_keeps_what_was_filled() {
    let bytes = [1, 2, 3, 4, 5];
    let mut source = Memory::new(&bytes);
    let mut budget = Budget::new(&Limits::new().with_bytes_read(3));
    let mut buffer = [0; 4];
    let filled = fill_now(&mut source, &mut budget, 0, &mut buffer);
    assert_eq!(
      filled,
      Progress::Done(Filled::Limited(3, Refused::at(Refusal::BytesRead, 3)))
    );
    assert_eq!(&buffer[..3], &[1, 2, 3]);
  }

  /// The fourth review of plan Phase 3, task 13, read a text that waited for the stream inventory leave out a buffer
  /// that the walk required; a read's buffer gives the caller's room the same chance.
  #[test]
  fn reads_again_once_the_room_gave_back_memory_for_a_buffer_that_the_read_requires() {
    let mut buffer = [0; 2];
    for (held, expected) in [
      (8, Filled::Complete),
      (0, Filled::Limited(0, Refused::at(Refusal::WorkingMemory, 0))),
    ] {
      let mut cache = BlockCache::sized(Seekable(std::io::Cursor::new(vec![1; 8])), 8, 2);
      let mut budget = Budget::new(&Limits::new().with_working_memory(8));
      budget.try_charge_memory(8).unwrap();
      let mut room = Waiting { bytes: held };
      let read = poll_once(filled_under(&mut cache, &mut budget, &mut room, 0, &mut buffer))
        .unwrap()
        .unwrap();
      assert_eq!((read, budget.exhausted()), (expected, vec![Limit::WorkingMemory]));
      cache.release(&mut budget);
    }
    assert_eq!(buffer, [1, 1]);
  }
}
