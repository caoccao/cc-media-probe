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
//! for before the type, which decides the box's end where it is neither 0 nor 1, and a `largesize` a byte at a time,
//! since its least value can decide. Its second review read a size field whose first byte, held from a sparse source,
//! already ended the box past the largest offset end the probe with the failure of the read of its other bytes, so the
//! bytes held of the size field are judged before the others are asked for, which are asked for a byte at a time
//! where some value of the field can end the box past the largest offset, and whole otherwise, where no part decides.
//! Its third review read a size field of 1, whose header with a `largesize` of 16 bytes passed the largest offset,
//! end the probe with the failure of the read of the type, so such a header holds the input's end before the type is
//! asked for. Its fourth review read a chain that ended 2 bytes before the largest offset, of an input whose length
//! the source did not state, taken as cut, since the next size field passed the largest offset before the check asked
//! whether the input ended there, so the check asks for the byte at the chain's end first, and at the largest offset,
//! at or before which every input ends, for the byte before it. It also read the check ask for the `largesize` of a
//! `uuid` box whose header of 32 bytes passes the largest offset, which a value under 32 makes reject the box, so the
//! check keeps asking for it, as the maintainer chose: a field that the input can still hold, and that can make a box
//! smaller than its header, rejects the box before its end past the largest offset holds the input's end, which a
//! `largesize` held, and a compact size that a `uuid` type would make smaller than its header, had ended there first.
//! Its fifth review read the check ask for a type's other three bytes after an `f`, of a box whose size of 16 ended
//! it past the largest offset, where only a `uuid` type could still reject it, so the type's bytes held that differ
//! from `uuid`'s rule it out before the others are asked for, which are asked for a byte at a time where the box can
//! end past the largest offset; and the sizes that the bytes held allow are judged before the type is asked for,
//! against the shortest header and the longest, where every type decides alike.

use super::state::{Checked, State, Step, asked, bytes, ended, stop, whole};
use crate::detect::bits::{greatest_big_endian, least_big_endian};
use crate::detect::constants::checks::{LONGEST_COMPACT_HEADER, USER_TYPE_BOX, USER_TYPE_LENGTH, VALIDATING_BOXES};
use crate::detect::constants::containers::{
  BOX_HEADER_LENGTH, BOX_SIZE_LENGTH, BOX_TYPE_LENGTH, LARGE_BOX_HEADER_LENGTH, LARGE_BOX_SIZE, LARGE_SIZE_LENGTH,
  SMALLEST_BOX_SIZE, TO_END_BOX_SIZE,
};
use crate::detect::held::{Cut, Held};
use crate::utilities::widen;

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

/// The least and greatest sizes that the bytes held allow the box at `at` whose size field is `field`: the field's,
/// or the `largesize`'s where the field is 1, its bytes lacked taken as zeros and as ones; none for a box that extends
/// to the end of the file.
fn sizes(held: &Held, at: usize, field: u64) -> Option<(u64, u64)> {
  match field {
    TO_END_BOX_SIZE => None,
    LARGE_BOX_SIZE => {
      let run = held.run(at.saturating_add(BOX_HEADER_LENGTH));
      let least = least_big_endian(run, LARGE_SIZE_LENGTH);
      Some((least, greatest_big_endian(run, LARGE_SIZE_LENGTH)))
    }
    size => Some((size, size)),
  }
}

/// Judges the box at `at` by the least and greatest sizes that the bytes held allow, against a header of `shortest`
/// to `longest` bytes, as its type makes it: where no size is as large as the shortest, the box is rejected, and where
/// every size is as large as the longest, the least decides whether the box ends past the largest offset, which holds
/// the input's end.
fn judge(at: usize, (least, greatest): (u64, u64), shortest: usize, longest: usize) -> Step<()> {
  if smaller(greatest, shortest) {
    return stop(State::Rejected, at);
  }
  if !smaller(least, longest) {
    end_of(at, least)?;
  }
  Ok(())
}

/// Whether the box at `at` is a `uuid` box, as its type says. Bytes held of the type that differ from `uuid`'s rule
/// it out before the others are asked for, which can no longer make the box smaller than its header. The others are
/// asked for a byte at a time where `passes`, where some size that the bytes held allow ends the box past the largest
/// offset, at which only a `uuid` type can still reject it, and whole otherwise, where the box's name is needed too.
fn user_type(held: &Held, at: usize, passes: bool) -> Step<bool> {
  let type_at = at.saturating_add(BOX_SIZE_LENGTH);
  let run = held.run(type_at);
  let compared = run.len().min(BOX_TYPE_LENGTH);
  if run.get(..compared) != USER_TYPE_BOX.get(..compared) {
    return Ok(false);
  }
  Ok(asked(held, at, type_at, BOX_TYPE_LENGTH, !passes)? == USER_TYPE_BOX)
}

/// Whether the chain that reached the box at `at`, past the first, ends there at the input's end: where detection
/// knows the input's length, whether it is `at`; where a read that gave nothing at `at` only bounds the input's end,
/// or where `at` is the largest offset, at which every input ends or before, the byte before shows which, which the
/// check asks for. Where the box's size field would pass the largest offset, the byte at `at` is asked for first,
/// since a read that gives nothing there bounds the input's end before the field passes it.
fn ends_at(held: &Held, at: usize) -> Step<bool> {
  if let Some(length) = held.length() {
    return Ok(length == at);
  }
  if at != usize::MAX && held.reason(at) != Cut::InputEnd {
    if at.checked_add(BOX_SIZE_LENGTH).is_none() {
      bytes(held, at, at, 1)?;
    }
    return Ok(false);
  }
  // An input that ends at `at` or before and holds the byte before it ends there.
  bytes(held, at, at.saturating_sub(1), 1)?;
  Ok(true)
}

/// The chain of top-level boxes from the box at `from`, to the box at which the check finishes or lacks bytes.
fn chain(held: &Held, from: usize) -> Step<Checked> {
  let mut at = from;
  loop {
    held.progress().visit();
    if at > 0 && ends_at(held, at)? {
      return Ok(Checked::finished(State::Validated, at));
    }
    // The size field is asked for before the type: one smaller than any box's header rejects the box, and one whose
    // end passes the largest offset holds the input's end, where no type makes it smaller than its header, whatever
    // the bytes after it. Bytes held of it that are not all zeros make it neither 0 nor 1 and at least its least
    // value, its bytes lacked taken as zeros, which can decide that before the others are asked for, a byte at a time
    // where its greatest value would pass the largest offset. A smaller size waits for the type, which can reject it.
    let run = held.run(at);
    let least = least_big_endian(run, BOX_SIZE_LENGTH);
    if !smaller(least, LONGEST_COMPACT_HEADER) {
      end_of(at, least)?;
    }
    let greatest = greatest_big_endian(run, BOX_SIZE_LENGTH);
    let size = asked(held, at, at, BOX_SIZE_LENGTH, end_of(at, greatest).is_ok())?;
    let field = least_big_endian(size, BOX_SIZE_LENGTH);
    if field != TO_END_BOX_SIZE && field != LARGE_BOX_SIZE && field < SMALLEST_BOX_SIZE {
      return stop(State::Rejected, at);
    }
    // A size field of 1 gives the header a `largesize`, so a header that would then pass the largest offset holds the
    // input's end before the type is asked for, which cannot change that.
    let large = field == LARGE_BOX_SIZE;
    if large {
      end_of(at, widen(LARGE_BOX_HEADER_LENGTH))?;
    }
    let shortest = if large {
      LARGE_BOX_HEADER_LENGTH
    } else {
      BOX_HEADER_LENGTH
    };
    // The sizes that the bytes held allow are judged before the type is asked for, against the shortest header and
    // the longest, that of a `uuid` box, where every type decides alike, and against the type's own header once the
    // type is known. A `largesize` that can still be smaller than that header waits for its other bytes, asked for a
    // byte at a time, which can reject the box.
    let sizes = sizes(held, at, field);
    if let Some(sizes) = sizes {
      judge(at, sizes, shortest, shortest.saturating_add(USER_TYPE_LENGTH))?;
    }
    let passes = sizes.is_some_and(|(_, greatest)| end_of(at, greatest).is_err());
    let user_type = if user_type(held, at, passes)? {
      USER_TYPE_LENGTH
    } else {
      0
    };
    let length = shortest.saturating_add(user_type);
    if let Some(sizes) = sizes {
      judge(at, sizes, length, length)?;
    }
    if large {
      bytes(held, at, at.saturating_add(BOX_HEADER_LENGTH), LARGE_SIZE_LENGTH)?;
    }
    // The box's end is decided before the rest of its header is asked for, which cannot move it.
    let next = sizes.map(|(size, _)| end_of(at, size)).transpose()?;
    // The box counts once the input holds its whole header, whatever its size says.
    let header = whole(held, at, at, length)?;
    // A box that extends to the end of the file ends the chain at the input's end.
    let Some(next) = next else {
      return Ok(Checked::finished(State::Validated, at));
    };
    if VALIDATING_BOXES.contains(&header.get(BOX_SIZE_LENGTH..BOX_HEADER_LENGTH).unwrap_or_default()) {
      return Ok(Checked::finished(State::Validated, at));
    }
    at = next;
  }
}
