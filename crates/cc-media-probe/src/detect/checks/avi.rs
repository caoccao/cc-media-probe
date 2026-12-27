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

//! The validation check of AVI (`docs/design/detection.md` section 10): the chunks of the RIFF form after its form
//! type, from the first, past the `JUNK` chunks that align data ("Data can be aligned in an AVI file by inserting
//! 'JUNK' chunks as needed", AVI RIFF File Reference, "Other Data Chunks"), each padded to an even length (Multimedia
//! Programming Interface and Data Specifications 1.0, chapter 2), up to the first list, which must be the `hdrl` list,
//! "the first required LIST chunk", whose size holds its type and the header of the `avih` chunk that it "begins
//! with" (AVI RIFF File Reference, "AVI RIFF Form" and "AVI Main Header"), which the input holds whole, its size read
//! and not judged. Every chunk read lies inside the RIFF size, its pad byte included; any other chunk before the list,
//! one that the RIFF size does not hold, and a form with no room left for the list reject the candidate.
//!
//! The sixth review of the proposal read `RIFFmoovAVI `, which AVI, MP4 and QuickTime match, use AVI where the spike
//! took its check as passing; the maintainer chose there that the check skip the `JUNK` chunks before the list, which
//! the reference allows and files carry, and reject any other chunk. The seventh review read the list validate where
//! the input ended before the `avih` chunk's size, and a form whose `JUNK` chunk left one byte wait for the next
//! chunk's identifier, where no list fits. A chunk's size held in part is judged by its least value, its bytes lacked
//! taken as zeros, as the eighth review asked of an EBML element's size. The review of plan Phase 3, task 18's fourth
//! part read an odd `hdrl` list whose data ended at the RIFF size, its pad byte past it, validate, so each chunk's end
//! lies inside the RIFF size with its pad byte, which that size counts, a size held in part judged with the pad byte of
//! its least value, whose parity its first byte held fixes; and it read a chunk's ID whose first byte is neither
//! `JUNK`'s nor `LIST`'s, delivered before a read that failed, end the probe with the failure, so the check asks for
//! each byte alone, and for the `avih` size, which decides nothing, whole. Its second review read a list's size held in
//! part whose least value was below the list's least size, where every value of at least that size that agrees with
//! the bytes held ended the list past the RIFF size, leave the candidate not checkable for the input's end, so a list's
//! size held in part is judged by the least of those values, and rejects the candidate where none agrees. Its third
//! review read a chunk's ID whose first byte, `J`, was held where the form left fewer bytes than a `JUNK` chunk's
//! header and the list's room leave the candidate not checkable for the input's end, so a chunk there can only be the
//! list.

use super::state::{Checked, State, Step, bytes, ended, one_of, stop, whole};
use crate::detect::bits::{least_little_endian_reaching, little_endian};
use crate::detect::constants::checks::{
  BEFORE_HEADER_LIST, CHUNK_ALIGNMENT, HEADER_LIST, HEADER_LIST_ROOM, JUNK_CHUNK, JUNK_CHUNK_ROOM,
  LEAST_HEADER_LIST_SIZE, LIST_CHUNK, MAIN_HEADER_CHUNK,
};
use crate::detect::constants::containers::{CHUNK_HEADER_LENGTH, FIELD_LENGTH, FORM_TYPE_LENGTH, RIFF_MAGIC};
use crate::detect::held::Held;
use crate::utilities::widen;

/// The AVI check over `held`, from the chunk at `from`, the first chunk where `from` is 0, or one that an earlier run
/// of the check reached.
pub(crate) fn avi(held: &Held, from: usize) -> Checked {
  ended(walk(held, from))
}

/// The 32-bit little-endian size in the `bytes` of a whole field, as an offset; past the largest offset where it does
/// not fit one, which no input holds.
fn size_of(bytes: &[u8]) -> usize {
  little_endian(bytes).map_or(usize::MAX, |size| usize::try_from(size).unwrap_or(usize::MAX))
}

/// The end of a chunk whose data of `size` bytes start at `data`, with the pad byte that follows data of an odd size,
/// which the size of the chunk that holds it counts; none past the largest offset.
fn padded_end(data: usize, size: usize) -> Option<usize> {
  data
    .checked_add(size)?
    .checked_add(size.checked_rem(CHUNK_ALIGNMENT).unwrap_or_default())
}

/// The chunks from the chunk at `from` to the header list, or to the chunk at which the check lacks bytes.
fn walk(held: &Held, from: usize) -> Step<Checked> {
  let first_chunk = CHUNK_HEADER_LENGTH.saturating_add(FORM_TYPE_LENGTH);
  let form_size = size_of(bytes(held, 0, RIFF_MAGIC.len(), FIELD_LENGTH)?);
  // The RIFF chunk's data, its form type and chunks, ends where its size says.
  let form_end = CHUNK_HEADER_LENGTH.saturating_add(form_size);
  let mut at = from.max(first_chunk);
  loop {
    held.progress().visit();
    // The form must have room for the header list after the chunks before it, and for a `JUNK` chunk's header before
    // that room, or the chunk can only be the list, which its first byte held then shows.
    let room = form_end.saturating_sub(at);
    if room < HEADER_LIST_ROOM {
      return stop(State::Rejected, at);
    }
    let allowed: &[&[u8]] = if room < JUNK_CHUNK_ROOM {
      &[LIST_CHUNK]
    } else {
      &BEFORE_HEADER_LIST
    };
    let identifier = one_of(held, at, at, allowed)?;
    let size_at = at.saturating_add(identifier.len());
    let data = at.saturating_add(CHUNK_HEADER_LENGTH);
    // A size whose least value, its bytes lacked taken as zeros, already ends the chunk past the form, or a `JUNK`
    // chunk past the room that the list needs after it, its pad byte included, rejects the candidate before its other
    // bytes are asked for; once they are held, that value is the size, so the end that it gives is the chunk's.
    let room_end = if identifier == JUNK_CHUNK {
      form_end.saturating_sub(HEADER_LIST_ROOM)
    } else {
      form_end
    };
    // The list holds its type and the header of the main AVI header's chunk, whose size is read and not judged, so
    // its size is judged by its least value of at least that size that agrees with the bytes held, none where no
    // value does. The least value keeps the parity of the size, whose least significant byte comes first, once a byte
    // is held.
    let minimum = if identifier == JUNK_CHUNK {
      0
    } else {
      LEAST_HEADER_LIST_SIZE
    };
    let least = least_little_endian_reaching(held.run(size_at), FIELD_LENGTH, widen(minimum));
    let least = least.map(|least| usize::try_from(least).unwrap_or(usize::MAX));
    let Some(after) = least
      .and_then(|least| padded_end(data, least))
      .filter(|after| *after <= room_end)
    else {
      return stop(State::Rejected, at);
    };
    bytes(held, at, size_at, FIELD_LENGTH)?;
    if identifier == JUNK_CHUNK {
      at = after;
      continue;
    }
    one_of(held, at, data, &[HEADER_LIST])?;
    let main_header = data.saturating_add(FORM_TYPE_LENGTH);
    one_of(held, at, main_header, &[MAIN_HEADER_CHUNK])?;
    whole(
      held,
      at,
      main_header.saturating_add(MAIN_HEADER_CHUNK.len()),
      FIELD_LENGTH,
    )?;
    return Ok(Checked::finished(State::Validated, at));
  }
}
