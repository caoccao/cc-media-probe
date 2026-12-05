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

//! The validation check of AVI (section 10 of the proposal): the chunks of the RIFF form after its form type, from the
//! first, past the `JUNK` chunks that align data ("Data can be aligned in an AVI file by inserting 'JUNK' chunks as
//! needed", AVI RIFF File Reference, "Other Data Chunks"), each padded to an even length (Multimedia Programming
//! Interface and Data Specifications 1.0, chapter 2), up to the first list, which must be the `hdrl` list, "the first
//! required LIST chunk", whose size holds its type and the header of the `avih` chunk that it "begins with" (AVI RIFF
//! File Reference, "AVI RIFF Form" and "AVI Main Header"), which the input holds whole, its size read and not judged.
//! Every chunk read lies inside the RIFF size; any other chunk before the list, one that the RIFF size does not hold,
//! and a form with no room left for the list reject the candidate.
//!
//! The sixth review of the proposal read the input `RIFFmoovAVI `, which AVI, MP4 and QuickTime match, use AVI where the
//! model took its check as passing; the maintainer chose there that the check skip the `JUNK` chunks before the list,
//! which the reference allows and files carry, and reject any other chunk. The seventh review read the list validate
//! where the input ended before the `avih` chunk's size, and a form whose `JUNK` chunk left one byte wait for the next
//! chunk's identifier, where no list fits. A chunk's size held in part is judged by its least value, its bytes lacked
//! taken as zeros, as the eighth review asked of an EBML element's size.

use crate::bits::{least_little_endian, little_endian};
use crate::check::state::{Checked, State, Step, bytes, ended, one_of, stop};
use crate::constants::checks::{
  BEFORE_HEADER_LIST, CHUNK_ALIGNMENT, HEADER_LIST, HEADER_LIST_ROOM, JUNK_CHUNK, LEAST_HEADER_LIST_SIZE,
  MAIN_HEADER_CHUNK,
};
use crate::constants::containers::{CHUNK_HEADER_LENGTH, FIELD_LENGTH, FORM_TYPE_LENGTH, RIFF_MAGIC};
use crate::input::Input;

/// The AVI check over `input`, from the chunk at `from`, the first chunk where `from` is 0, or one that an earlier run
/// of the check reached.
#[must_use]
pub fn avi(input: &Input, from: usize) -> Checked {
  ended(walk(input, from))
}

/// The 32-bit little-endian size in the `bytes` of a whole field, as an offset; past the largest offset where it does
/// not fit one, which no input holds.
fn size_of(bytes: &[u8]) -> usize {
  little_endian(bytes).map_or(usize::MAX, |size| usize::try_from(size).unwrap_or(usize::MAX))
}

/// The chunks from the chunk at `from` to the header list, or to the chunk at which the check lacks bytes.
fn walk(input: &Input, from: usize) -> Step<Checked> {
  let first_chunk = CHUNK_HEADER_LENGTH.saturating_add(FORM_TYPE_LENGTH);
  let form_size = size_of(bytes(input, 0, RIFF_MAGIC.len(), FIELD_LENGTH)?);
  // The RIFF chunk's data, its form type and chunks, ends where its size says.
  let form_end = CHUNK_HEADER_LENGTH.saturating_add(form_size);
  let mut at = from.max(first_chunk);
  loop {
    input.progress().visit();
    // The form must have room for the header list after the chunks before it.
    if form_end.checked_sub(at).is_none_or(|room| room < HEADER_LIST_ROOM) {
      return stop(State::Rejected, at);
    }
    let identifier = one_of(input, at, at, &BEFORE_HEADER_LIST)?;
    let size_at = at.saturating_add(identifier.len());
    let data = at.saturating_add(CHUNK_HEADER_LENGTH);
    // A size held in part whose least value, its bytes lacked taken as zeros, already ends the chunk past the form,
    // or a `JUNK` chunk past the room that the list needs after it, rejects the candidate before its other bytes are
    // asked for.
    let room_end = if identifier == JUNK_CHUNK {
      form_end.saturating_sub(HEADER_LIST_ROOM)
    } else {
      form_end
    };
    let least = usize::try_from(least_little_endian(input.run(size_at), FIELD_LENGTH)).unwrap_or(usize::MAX);
    if data.checked_add(least).is_none_or(|after| after > room_end) {
      return stop(State::Rejected, at);
    }
    let size = size_of(bytes(input, at, size_at, FIELD_LENGTH)?);
    let Some(after) = data.checked_add(size).filter(|after| *after <= form_end) else {
      return stop(State::Rejected, at);
    };
    if identifier == JUNK_CHUNK {
      at = after.saturating_add(size.checked_rem(CHUNK_ALIGNMENT).unwrap_or_default());
      continue;
    }
    // The list holds its type and the header of the main AVI header's chunk, whose size is read and not judged.
    if size < LEAST_HEADER_LIST_SIZE {
      return stop(State::Rejected, at);
    }
    one_of(input, at, data, &[HEADER_LIST])?;
    let main_header = data.saturating_add(FORM_TYPE_LENGTH);
    one_of(input, at, main_header, &[MAIN_HEADER_CHUNK])?;
    bytes(
      input,
      at,
      main_header.saturating_add(MAIN_HEADER_CHUNK.len()),
      FIELD_LENGTH,
    )?;
    return Ok(Checked::finished(State::Validated, at));
  }
}
