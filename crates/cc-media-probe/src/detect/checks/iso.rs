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

//! The validation check of the ISO base media family's probed formats, MP4, 3GPP, 3GPP2, F4V and QuickTime
//! (`docs/design/detection.md` section 10): the top-level boxes chain by their sizes from the first, each header read as
//! the family's rules read it (`iso-iec-14496-12.md`, section 2: the box header's `size`, 0 to the end of the file and 1
//! for a 64-bit `largesize`, and the 128-bit `usertype` of a `uuid` box, after `largesize` where both are present). The
//! candidate validates at the header of a movie box or a movie fragment box, or where the chain ends exactly at the
//! input's end, which a box that extends to the end does once the input holds its header; a size smaller than its
//! box's header rejects it, decided from the size field alone where the type cannot change that; and a header that the
//! bytes held lack leaves it not checkable, with the reason that kept them. Like the rules, the check has no count of
//! its own: the limits bound it.
//!
//! The reviews of the proposal shaped it, as the spike that modeled it found: the sixth read a `largesize` of
//! `u64::MAX` validate, a `uuid` box of 8 bytes chained, a size field of 3 wait for its type, and a whole input whose
//! length a positional source does not state taken as cut where the chain ended at it, so where the chain reaches a
//! position at which a read gave nothing, which says only that the input ends there or before (`api.md` section 4.4;
//! plan section 7.5), the check asks for the byte before it, as the maintainer chose there; the seventh read a movie
//! box at offset 8 whose `largesize` is `u64::MAX` validate before its end was computed, and a `uuid` box of a stated
//! size chained without its `usertype` read, so every box's header is read whole before the box counts, and a box whose
//! end would pass the largest offset holds the input's end; and the eighth read a `uuid` box whose `largesize` passes
//! the largest offset give the read limit where the limit kept its `usertype`, which cannot move its end, so the end is
//! decided before the `usertype` is asked for, and from the least value of a `largesize` held in part. The review of
//! plan Phase 3, task 18's fourth part read a size field of 3 that a forward-only source delivered before a read that
//! failed end the probe with the failure, since the check asked for the type with the size, so the size field is asked
//! for whole before the type, which decides the box's end where it is neither 0 nor 1, and a `largesize` a byte at a
//! time, since its least value can decide.

use super::state::{Checked, State, Step, bytes, ended, stop, whole};
use crate::detect::bits::least_big_endian;
use crate::detect::constants::checks::{USER_TYPE_BOX, USER_TYPE_LENGTH, VALIDATING_BOXES};
use crate::detect::constants::containers::{
  BOX_HEADER_LENGTH, BOX_SIZE_LENGTH, LARGE_BOX_HEADER_LENGTH, LARGE_BOX_SIZE, LARGE_SIZE_LENGTH, SMALLEST_BOX_SIZE,
  TO_END_BOX_SIZE,
};
use crate::detect::held::{Cut, Held};

/// The ISO check over `held`, from the box at `from`, the first box or one that an earlier run of the check reached.
pub(crate) fn iso(held: &Held, from: usize) -> Checked {
  ended(chain(held, from))
}

/// Whether a size of `size` is smaller than a header of `header` bytes.
fn smaller(size: u64, header: usize) -> bool {
  usize::try_from(size).is_ok_and(|size| size < header)
}

/// The end of the box at `at` of `size` bytes; where it passes the largest offset, the input's end, which no larger
/// limit moves past it.
fn end_of(at: usize, size: u64) -> Step<usize> {
  match usize::try_from(size).ok().and_then(|size| at.checked_add(size)) {
    Some(next) => Ok(next),
    None => stop(State::NotCheckable(Some(Cut::InputEnd)), at),
  }
}

/// Whether the chain that reached the box at `at`, past the first, ends there at the input's end: where detection
/// knows the input's length, whether it is `at`; where a read that gave nothing at `at` only bounds the input's end,
/// the byte before shows which, which the check asks for.
fn ends_at(held: &Held, at: usize) -> Step<bool> {
  if held.length() == Some(at) {
    return Ok(true);
  }
  if held.length().is_none()
    && held.reason(at) == Cut::InputEnd
    && let Some(before) = at.checked_sub(1)
  {
    bytes(held, at, before, 1)?;
  }
  Ok(false)
}

/// The chain of top-level boxes from the box at `from`, to the box at which the check finishes or lacks bytes.
fn chain(held: &Held, from: usize) -> Step<Checked> {
  let mut at = from;
  loop {
    held.progress().visit();
    if at > 0 && ends_at(held, at)? {
      return Ok(Checked::finished(State::Validated, at));
    }
    // The size field, which decides only whole, is asked for before the type: one smaller than any box's header
    // rejects the box, and one whose end passes the largest offset holds the input's end, whatever the bytes after it.
    let field = least_big_endian(whole(held, at, at, BOX_SIZE_LENGTH)?, BOX_SIZE_LENGTH);
    if field != TO_END_BOX_SIZE && field != LARGE_BOX_SIZE {
      if field < SMALLEST_BOX_SIZE {
        return stop(State::Rejected, at);
      }
      end_of(at, field)?;
    }
    let header = whole(held, at, at, BOX_HEADER_LENGTH)?;
    let name = header.get(BOX_SIZE_LENGTH..).unwrap_or_default();
    let user_type = if name == USER_TYPE_BOX { USER_TYPE_LENGTH } else { 0 };
    let (length, extent) = match field {
      TO_END_BOX_SIZE => (BOX_HEADER_LENGTH, None),
      LARGE_BOX_SIZE => {
        let large_at = at.saturating_add(BOX_HEADER_LENGTH);
        // A `largesize` whose least value, its bytes lacked taken as zeros, already ends the box past the largest
        // offset holds the input's end before its other bytes are asked for.
        end_of(at, least_big_endian(held.run(large_at), LARGE_SIZE_LENGTH))?;
        let large = bytes(held, at, large_at, LARGE_SIZE_LENGTH)?;
        (
          LARGE_BOX_HEADER_LENGTH,
          Some(least_big_endian(large, LARGE_SIZE_LENGTH)),
        )
      }
      size => (BOX_HEADER_LENGTH, Some(size)),
    };
    let length = length.saturating_add(user_type);
    if extent.is_some_and(|size| smaller(size, length)) {
      return stop(State::Rejected, at);
    }
    // The box's end is decided before the rest of its header is asked for, which cannot move it.
    let next = extent.map(|size| end_of(at, size)).transpose()?;
    // The box counts once the input holds its whole header, whatever its size says.
    whole(held, at, at, length)?;
    // A box that extends to the end of the file ends the chain at the input's end.
    let Some(next) = next else {
      return Ok(Checked::finished(State::Validated, at));
    };
    if VALIDATING_BOXES.contains(&name) {
      return Ok(Checked::finished(State::Validated, at));
    }
    at = next;
  }
}
