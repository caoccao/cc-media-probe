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

//! The validation check of the ISO base media family's probed formats, MP4, 3GPP, 3GPP2, F4V and QuickTime (section
//! 10 of the proposal): the top-level boxes chain by their sizes from the first, each header read as the family's
//! rules read it (`iso-iec-14496-12.md`, section 2: the box header's `size`, 0 to the end of the file and 1 for a
//! 64-bit `largesize`, and the 128-bit `usertype` of a `uuid` box, after `largesize` where both are present). The
//! candidate validates at the header of a movie box or a movie fragment box, or where the chain ends exactly at the
//! input's end, which a box that extends to the end does once the input holds its header; a size smaller than its
//! box's header rejects it, decided from the size field alone where the type cannot change that; and a header that the
//! bytes held lack leaves it not checkable, with the reason that kept them. Like the rules, the check has no count of
//! its own: the limits bound it.
//!
//! The fifth review of the proposal read the spike take the check of the first candidate as passing, and the
//! maintainer chose there that the spike run this check. The sixth review read four of its inputs wrong: a `largesize`
//! of `u64::MAX`, whose next header was asked past the largest offset and read as empty, validated; a `uuid` box of 8
//! bytes, which cannot hold its `usertype`, was chained; a size field of 3 waited for its type; and a whole input whose
//! length a positional source does not state was taken as cut where the chain ended at it. A read that gives nothing at
//! a position says only that the input ends there or before (`api.md` section 4.4; plan section 7.5), so where the
//! chain reaches such a position, the check asks for the byte before it, which shows whether the input ends exactly
//! there, as the maintainer chose at that review. The seventh review read two more: a movie box at offset 8 whose
//! `largesize` is `u64::MAX` validated before its end was computed, and a `uuid` box of a stated size was chained
//! without its `usertype` read, which one of size 0 needed. Every box's header is now read whole, its `largesize` and
//! `usertype` included, before the box counts, and a box whose end would pass the largest offset holds the input's
//! end, a movie box's too. The eighth review read a `uuid` box whose `largesize` passes the largest offset give the
//! read limit where the limit kept its `usertype`, which cannot move its end: the end is decided before the
//! `usertype` is asked for, and from the least value of a `largesize` held in part.

use crate::bits::least_big_endian;
use crate::check::state::{Checked, State, Step, bytes, ended, stop};
use crate::constants::checks::{USER_TYPE_BOX, USER_TYPE_LENGTH};
use crate::constants::containers::{
  BOX_HEADER_LENGTH, BOX_SIZE_LENGTH, LARGE_BOX_HEADER_LENGTH, LARGE_BOX_SIZE, LARGE_SIZE_LENGTH, SMALLEST_BOX_SIZE,
  TO_END_BOX_SIZE, VALIDATING_BOXES,
};
use crate::input::{Cut, Input};

/// The ISO check over `input`, from the box at `from`, the first box or one that an earlier run of the check reached.
#[must_use]
pub fn iso(input: &Input, from: usize) -> Checked {
  ended(chain(input, from))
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
fn ends_at(input: &Input, at: usize) -> Step<bool> {
  if input.length() == Some(at) {
    return Ok(true);
  }
  if input.length().is_none()
    && input.reason(at) == Cut::InputEnd
    && let Some(before) = at.checked_sub(1)
  {
    bytes(input, at, before, 1)?;
  }
  Ok(false)
}

/// The chain of top-level boxes from the box at `from`, to the box at which the check finishes or lacks bytes.
fn chain(input: &Input, from: usize) -> Step<Checked> {
  let mut at = from;
  loop {
    input.progress().visit();
    if at > 0 && ends_at(input, at)? {
      return Ok(Checked::finished(State::Validated, at));
    }
    // A size field held whole that is smaller than any box's header rejects the box before its type is read.
    let held = input.run(at);
    let field = least_big_endian(held, BOX_SIZE_LENGTH);
    if held.len() >= BOX_SIZE_LENGTH && field != TO_END_BOX_SIZE && field != LARGE_BOX_SIZE && field < SMALLEST_BOX_SIZE
    {
      return stop(State::Rejected, at);
    }
    let header = bytes(input, at, at, BOX_HEADER_LENGTH)?;
    let (size, name) = header.split_at_checked(BOX_SIZE_LENGTH).unwrap_or((header, &[]));
    let user_type = if name == USER_TYPE_BOX { USER_TYPE_LENGTH } else { 0 };
    let (length, extent) = match least_big_endian(size, BOX_SIZE_LENGTH) {
      TO_END_BOX_SIZE => (BOX_HEADER_LENGTH, None),
      LARGE_BOX_SIZE => {
        let large_at = at.saturating_add(BOX_HEADER_LENGTH);
        // A `largesize` whose least value, its bytes lacked taken as zeros, already ends the box past the largest
        // offset holds the input's end before its other bytes are asked for.
        end_of(at, least_big_endian(input.run(large_at), LARGE_SIZE_LENGTH))?;
        let large = bytes(input, at, large_at, LARGE_SIZE_LENGTH)?;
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
    bytes(input, at, at, length)?;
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
