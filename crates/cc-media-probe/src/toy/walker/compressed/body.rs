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

//! The inflate of a range of a toy file that holds one zlib stream (RFC 1950) of DEFLATE data (RFC 1951), with the
//! `zlib` feature: the body of a `ZDCL`, or the payload of a `ZSTR` stream's packet (`docs/design/toy-format.md`
//! sections 2.3 and 2.4). The range is read in pieces and inflated through the shared inflater, whose state and window
//! the range requires once the two bytes of the zlib header hold a stream, and its output goes to an `Outlet` as it
//! comes: the declarations of a `ZDCL`, or the header assembler of a `ZSTR` stream.
//!
//! A piece holds at most the output that the decompressed output still allows, and at least the bytes that the
//! inflater needs next, the zlib header whole and then one, so that the bytes read past the limit are fewer than the
//! output that it allowed, none where it allows none, as the maintainer chose at the third review of plan Phase 3,
//! task 14. The bytes of a piece that a read gave before the input's end, a range that left the window, a limit or a
//! failure stopped it are inflated before the caller records the stop, so that the output that they complete is kept,
//! as the review of that task asked; a first byte that no zlib stream starts with ends the range as one that does not
//! inflate before the second is read, as its second review asked; and the inflater's buffers are released before the
//! caller records how the range ended, so that a diagnostic or a reason that needs memory finds it, as its first
//! review asked.

use super::super::packets::Stop;
use super::super::state::Walk;
use crate::Limit;
use crate::input::{Failure, Filled, InternalSource, Room, Rooms, fill};
use crate::toy::constants::MAXIMUM_TEXT_LENGTH;
use crate::utilities::{Inflater, Inflation, ZLIB_HEADER_LENGTH, widen};

/// How the inflate of a range ended, which the caller records once the inflater is released.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ending {
  /// The zlib stream ended with the range, after output that the outlet took whole.
  Finished,
  /// The range does not inflate: no header of a zlib stream, bytes after the stream, a stream that ends where the
  /// outlet holds part of an item, or that does not inflate, or a range that ends before its stream.
  BadBody,
  /// Output remains that the decompressed output does not allow.
  Limited,
  /// The outlet wants no more of the range, or the walk ended.
  Taken,
}

/// Where the zlib stream of a range stands after the output of a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StreamState {
  /// It goes on, as far as the input and the decompressed output let it.
  Open,
  /// It ended with the range.
  Whole,
  /// It does not inflate any further, or bytes of the range follow it.
  Damaged,
}

/// What takes the output of a range's inflate as it comes.
pub(super) trait Outlet {
  /// Takes `output`, in the walk `walk`, where `room` gives back optional memory, after which the zlib stream stands
  /// as `state` says, and gives how the inflate ends there, where the outlet decides it: otherwise the step's inflation
  /// does.
  fn take(&mut self, walk: &mut Walk, room: &mut dyn Room, output: &[u8], state: StreamState) -> Option<Ending>;

  /// Whether the output taken so far can end the zlib stream: no item of it is begun and unfinished.
  fn whole(&self) -> bool;

  /// The most output that the next step of the inflater gives the outlet, at least 1, so that output that the outlet
  /// cannot take is never inflated and counted against the decompressed output beyond what it took.
  fn step_output(&self, walk: &Walk) -> usize;

  /// Ends the inflate where the inflater's buffers do not fit, once the sources and the reasons that wait gave back
  /// what they can, and the working memory names `limit`.
  fn out_of_memory(&mut self, walk: &mut Walk, room: &mut dyn Room, limit: Limit) -> Ending;
}

/// Inflates the range from `start` to `end` of `source`, reading it into `input` a piece at a time, each at most the
/// output that the limit still allows and at least the bytes that the inflater needs next, and gives its output to
/// `outlet`, up to how the inflate ended, where it did, and how the reads stopped before the range's end, where they
/// did. The bytes of a piece that a read gave before it stopped are inflated first, and the inflater's buffers are
/// released before this returns.
pub(super) async fn inflate<Source: InternalSource, Into: Outlet>(
  source: &mut Source,
  walk: &mut Walk,
  (start, end): (u64, u64),
  input: &mut [u8; MAXIMUM_TEXT_LENGTH],
  outlet: &mut Into,
) -> (Option<Ending>, Option<Stop>) {
  let mut position = start;
  let mut inflater: Option<Inflater> = None;
  let ended = loop {
    let rest = end.saturating_sub(position);
    let least = if inflater.is_none() { ZLIB_HEADER_LENGTH } else { 1 };
    let longest = walk.budget.output_allowance(MAXIMUM_TEXT_LENGTH).max(least);
    let wanted = usize::try_from(rest).map_or(longest, |rest| rest.min(longest));
    let Some(piece) = input.get_mut(..wanted).filter(|piece| !piece.is_empty()) else {
      break (Some(Ending::BadBody), None);
    };
    let filled: Result<Filled, Failure> = fill!(source, &mut walk.budget, &mut walk.shortfalls, position, piece);
    let (read, stop) = Stop::of(filled, wanted);
    position = position.saturating_add(widen(read));
    let more = stop.is_some() || position < end;
    let piece = piece.get(..read).unwrap_or_default();
    let ending = walk.inflate_piece(source, &mut inflater, piece, more, outlet);
    if ending.is_some() || stop.is_some() {
      break (ending, stop);
    }
  };
  if let Some(inflater) = inflater {
    inflater.release(&mut walk.budget);
  }
  ended
}

impl Walk {
  /// Inflates `piece` of a range, which more of the range follows where `more` says so, through the inflater that the
  /// range's first piece starts (`start_inflate`), and gives the output to `outlet`. Gives how the inflate ended, or
  /// none where it needs the next piece.
  fn inflate_piece<Into: Outlet>(
    &mut self,
    room: &mut dyn Room,
    inflater: &mut Option<Inflater>,
    piece: &[u8],
    more: bool,
    outlet: &mut Into,
  ) -> Option<Ending> {
    let inflating = if let Some(inflating) = inflater {
      inflating
    } else {
      match self.start_inflate(room, piece, more, outlet) {
        Ok(started) => inflater.insert(started),
        Err(ending) => return ending,
      }
    };
    let mut taken = 0_usize;
    loop {
      let input = piece.get(taken..).unwrap_or_default();
      let most = outlet.step_output(self);
      let step = inflating.step(&mut self.budget, input, more, most);
      taken = taken.saturating_add(step.consumed);
      let state = match step.inflation {
        Inflation::HasOutput | Inflation::NeedsInput | Inflation::Limited => StreamState::Open,
        Inflation::Done if taken == piece.len() && !more => StreamState::Whole,
        Inflation::Done | Inflation::Malformed => StreamState::Damaged,
      };
      if let Some(ending) = outlet.take(self, room, inflating.output(), state) {
        return Some(ending);
      }
      match step.inflation {
        Inflation::HasOutput => {}
        Inflation::NeedsInput => return None,
        Inflation::Limited => return Some(Ending::Limited),
        Inflation::Done if state == StreamState::Whole && outlet.whole() => return Some(Ending::Finished),
        Inflation::Done | Inflation::Malformed => return Some(Ending::BadBody),
      }
    }
  }

  /// The inflater of the zlib stream that `piece`, the first piece of a range, starts, with the window that its header
  /// states, or how the inflate ended where none starts: a piece without the two bytes of a header ends nothing where
  /// `more` of the range follows and its first byte, where it has one, can start a stream; a header of no stream does
  /// not inflate, checked before the inflater's buffers, which `outlet` ends the inflate for where they do not fit
  /// once `room` and the reasons that wait gave back what they can.
  fn start_inflate<Into: Outlet>(
    &mut self,
    room: &mut dyn Room,
    piece: &[u8],
    more: bool,
    outlet: &mut Into,
  ) -> Result<Inflater, Option<Ending>> {
    let Some(header) = piece.first_chunk() else {
      let starts = piece.first().is_none_or(|first| Inflater::starts_stream(*first));
      return Err((!more || !starts).then_some(Ending::BadBody));
    };
    let size = Inflater::window_size(*header).ok_or(Some(Ending::BadBody))?;
    match Inflater::new(&mut self.budget, &mut Rooms::new(room, &mut self.shortfalls), size) {
      Ok(inflater) => Ok(inflater),
      Err(limit) => Err(Some(outlet.out_of_memory(self, room, limit))),
    }
  }
}
