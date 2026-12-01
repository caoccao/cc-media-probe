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

//! The stream declarations of a compressed element, `ZDCL` (`docs/design/toy-format.md` sections 2.3 and 2.4), with
//! the `zlib` feature: the body is read in pieces and inflated through the shared inflater, whose state and window
//! the walk requires once the two bytes of the zlib header hold a stream, and each declaration is acted on as a
//! `STRM`'s, at the element's offset, as soon as its seven bytes are inflated. A body that does not inflate, with
//! bytes after its zlib stream, or whose inflated bytes end inside a declaration, is a bad body, after the
//! declarations inflated before it. Output beyond the decompressed output leaves the rest unread, which discovery
//! lacks with the limit named, and the walk goes on.
//!
//! The input's end, a range that left the window, a limit that refuses a read, and a read that fails inside the body
//! end the walk, as for any element, once the bytes of the piece read before them are inflated, so that every
//! declaration that they complete is kept; a failure stays the input's own. The inflater's buffers are released
//! before the walk records how the body ended, so that a diagnostic or a reason that needs memory finds it. The
//! review of plan Phase 3, task 14, asked for each of these, which read 35 declarations kept of 53 in the bytes before
//! a cut, and a bad body's diagnostic left out of the working memory that the finished inflater still held.
//!
//! The walk records how the reads stopped even where the bytes before the stop ended it, so that a declaration whose
//! storage does not fit stays the cause that ended the walk, with the limit that refused the read, the input's end or
//! the range beside it; and a first byte that no zlib stream starts with is a bad body before the second is read. The
//! second review of that task asked for both, which read a read limit left out of a walk that a declaration's storage
//! ended, and a body cut after a first byte of another compression method give only the input's end.
//!
//! A piece holds at most the output that the decompressed output still allows, and at least the bytes that the
//! inflater needs next, the zlib header whole and then one, so that the bytes read past the limit are fewer than the
//! output that it allowed, none where it allows none, as the maintainer chose at the third review of that task, which
//! read a piece of 255 bytes, read where 7 told that output remained, take the read limit's last bytes from the title
//! after the element. Each declaration costs a work unit, as the `STRM` element whose body it is does, and one that
//! the work units refuse ends the walk with them named, as the maintainer chose then too, which that review read cost
//! nothing beside its element's unit (plan section 7.5).

use super::constants::{DECLARATION_WORK, WALKED_PARTS};
use super::state::Walk;
use crate::Limit;
use crate::completeness::{Part, Reason};
use crate::input::{Failure, Filled, InternalSource, Room, Rooms, fill};
use crate::toy::constants::{MAXIMUM_TEXT_LENGTH, STREAM_BODY_LENGTH};
use crate::toy::element::Element;
use crate::utilities::{Inflater, Inflation, ZLIB_HEADER_LENGTH, widen};

/// The bytes of a declaration that the inflated output gave so far, which two steps can share.
#[derive(Debug, Default)]
struct Partial {
  bytes: [u8; STREAM_BODY_LENGTH],
  length: usize,
}

impl Partial {
  /// Adds `byte`, and gives the declaration that it completes.
  fn push(&mut self, byte: u8) -> Option<[u8; STREAM_BODY_LENGTH]> {
    if let Some(slot) = self.bytes.get_mut(self.length) {
      *slot = byte;
    }
    self.length = self.length.saturating_add(1);
    if self.length < STREAM_BODY_LENGTH {
      return None;
    }
    self.length = 0;
    Some(self.bytes)
  }
}

/// How the inflate of a body ended, which the walk records once the inflater is released.
#[derive(Clone, Copy)]
enum Ending {
  /// The zlib stream ended with the body, after whole declarations.
  Finished,
  /// The body does not inflate: no header of a zlib stream, bytes after the stream, a stream that ends inside a
  /// declaration or that does not inflate, or a body that ends before its stream.
  BadBody,
  /// Output remains that the decompressed output does not allow.
  Limited,
  /// A buffer that the walk requires did not fit, or the work units ran out, which ended the walk.
  Ended,
}

/// How the reads of a body stopped before its end.
enum Stop {
  /// The input ended, the range left the window or a limit refused the rest (`Walk::cut_short`).
  CutShort(Filled),
  /// A read failed.
  Failed(Failure),
}

/// Inflates the stream declarations of the compressed element `element`, reading its body into `input` a piece at a
/// time, each at most the output that the limit still allows and at least the bytes that the inflater needs next, and
/// says whether the walk goes on. The bytes of a piece that a read gave before it stopped are inflated first; the inflater's buffers are then released, before the walk records how the body ended and then how the
/// reads stopped, even where the body's end ended the walk.
///
/// # Errors
///
/// The failure of a read of the body, after which the walk holds the declarations inflated before it.
pub(super) async fn declarations<Source: InternalSource>(
  source: &mut Source,
  walk: &mut Walk,
  element: &Element,
  input: &mut [u8; MAXIMUM_TEXT_LENGTH],
) -> Result<bool, Failure> {
  let mut position = element.body_start;
  let mut inflater: Option<Inflater> = None;
  let mut partial = Partial::default();
  let (ending, stop) = loop {
    let rest = element.body_end.saturating_sub(position);
    let least = if inflater.is_none() { ZLIB_HEADER_LENGTH } else { 1 };
    let longest = walk.budget.output_allowance(MAXIMUM_TEXT_LENGTH).max(least);
    let wanted = usize::try_from(rest).map_or(longest, |rest| rest.min(longest));
    let Some(piece) = input.get_mut(..wanted).filter(|piece| !piece.is_empty()) else {
      break (Some(Ending::BadBody), None);
    };
    let (read, stop) = match fill!(source, &mut walk.budget, &mut walk.shortfalls, position, piece) {
      Ok(Filled::Complete) => (wanted, None),
      Ok(filled @ (Filled::End(read) | Filled::Unavailable(read) | Filled::Limited(read, _))) => {
        (read, Some(Stop::CutShort(filled)))
      }
      Err(failure) => (failure.filled, Some(Stop::Failed(failure))),
    };
    position = position.saturating_add(widen(read));
    let more = stop.is_some() || position < element.body_end;
    let piece = piece.get(..read).unwrap_or_default();
    let ending = walk.inflate(source, element, &mut inflater, piece, more, &mut partial);
    if ending.is_some() || stop.is_some() {
      break (ending, stop);
    }
  };
  if let Some(inflater) = inflater {
    inflater.release(&mut walk.budget);
  }
  let goes_on = walk.end_inflate(source, element, ending);
  match stop {
    Some(Stop::Failed(failure)) => Err(failure),
    Some(Stop::CutShort(filled)) => {
      walk.cut_short(source, element.position, filled);
      Ok(false)
    }
    None => Ok(goes_on),
  }
}

impl Walk {
  /// Inflates `piece` of the body of `element`, which more of the body follows where `more` says so, through the
  /// inflater that the body's first piece starts (`start_inflate`), and declares each stream whose declaration the
  /// output completes, at a work unit each, with `partial`, the bytes of one that the output began, up to one whose
  /// work unit or storage ends the walk. Gives how the inflate ended, or none where it needs the next piece.
  fn inflate(
    &mut self,
    room: &mut dyn Room,
    element: &Element,
    inflater: &mut Option<Inflater>,
    piece: &[u8],
    more: bool,
    partial: &mut Partial,
  ) -> Option<Ending> {
    let inflating = if let Some(inflating) = inflater {
      inflating
    } else {
      match self.start_inflate(room, piece, more) {
        Ok(started) => inflater.insert(started),
        Err(ending) => return ending,
      }
    };
    let mut taken = 0_usize;
    loop {
      let step = inflating.step(&mut self.budget, piece.get(taken..).unwrap_or_default(), more);
      taken = taken.saturating_add(step.consumed);
      for byte in inflating.output() {
        if let Some(declaration) = partial.push(*byte) {
          if let Err(limit) = self.budget.charge_work(DECLARATION_WORK) {
            self.stop(&WALKED_PARTS, &Reason::exhausted(limit));
            return Some(Ending::Ended);
          }
          self.declare(room, element, &declaration, false);
          if self.ended {
            return Some(Ending::Ended);
          }
        }
      }
      match step.inflation {
        Inflation::HasOutput => {}
        Inflation::NeedsInput => return None,
        Inflation::Done if taken == piece.len() && !more && partial.length == 0 => return Some(Ending::Finished),
        Inflation::Limited => return Some(Ending::Limited),
        Inflation::Done | Inflation::Malformed => return Some(Ending::BadBody),
      }
    }
  }

  /// The inflater of the zlib stream that `piece`, the first piece of a body, starts, with the window that its header
  /// states, or how the inflate ended where none starts: a piece without the two bytes of a header ends nothing where
  /// `more` of the body follows and its first byte, where it has one, can start a stream; a header of no stream is a
  /// bad body, checked before the inflater's buffers, which end the walk where they do not fit once `room` and the
  /// reasons that wait gave back what they can.
  fn start_inflate(&mut self, room: &mut dyn Room, piece: &[u8], more: bool) -> Result<Inflater, Option<Ending>> {
    let Some(header) = piece.first_chunk() else {
      let starts = piece.first().is_none_or(|first| Inflater::starts_stream(*first));
      return Err((!more || !starts).then_some(Ending::BadBody));
    };
    let size = Inflater::window_size(*header).ok_or(Some(Ending::BadBody))?;
    Inflater::new(&mut self.budget, &mut Rooms::new(room, &mut self.shortfalls), size).map_err(|_| {
      self.out_of_memory();
      Some(Ending::Ended)
    })
  }

  /// Records how the inflate of the body of `element` ended, where it did, and says whether the walk goes on: a bad
  /// body, or the decompressed output that discovery lacks the rest for; a walk that the inflate ended does not.
  fn end_inflate(&mut self, room: &mut dyn Room, element: &Element, ending: Option<Ending>) -> bool {
    match ending {
      Some(Ending::BadBody) => {
        self.bad_body(room, element, &[Part::Discovery]);
      }
      Some(Ending::Limited) => {
        self.fall_short(room, &[Part::Discovery], &Reason::exhausted(Limit::DecompressedOutput));
      }
      Some(Ending::Finished | Ending::Ended) | None => {}
    }
    !self.ended && !matches!(ending, Some(Ending::Ended))
  }
}
