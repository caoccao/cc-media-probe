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

//! The validation check of Matroska and WebM (section 10 of the proposal): the EBML header parses whole within its
//! size, each child's ID, size and data inside it (RFC 8794, section 6.1), its `DocType` the format's (RFC 9559,
//! section 4.3; the WebM Container Guidelines), then the elements at the root after it, past the `Void` elements that
//! "MAY also occur at Root Level" (RFC 8794, section 11.1), to the first other one, which must be the `Segment`,
//! `18 53 80 67` (RFC 9559, section 5.1), whose element header the input holds whole: its ID and its size, of any value,
//! unknown included, which the `Segment` may have (RFC 9559, sections 5.1 and 23.2). An ID longer than four bytes, one
//! whose bits after its marker are all ones or that a shorter encoding holds (RFC 8794, section 5, which RFC 9559,
//! section 4.2, updates to allow 0x80), a size of more than eight bytes or of unknown length, which no child of the
//! header and no `Void` element may have (RFC 8794, sections 4 and 6.2), any other element at the root, a header
//! with no room left for a child, or for the `DocType` before it came, and a child that ends past the header, or past
//! the room that the `DocType` still needs, reject the candidate, each as soon as the bytes held show it: a child's
//! extent from its ID's first byte and from its least size, its bytes lacked taken as zeros. The `DocType`'s value ends
//! at its first null octet (RFC 8794, section 13).
//!
//! The sixth review of the proposal read the model take the checks of the formats outside the ISO family as passing,
//! where an ambiguous detection reaches them; the maintainer chose there that the model run every check, and that this
//! one skip the `Void` elements at the root. The seventh review read a header child of the reserved ID 0xFF, and a
//! `Segment` whose size the input did not hold, validate, and each child that a forward-only source delivered parse
//! the header again from its first child; the maintainer chose there that the check reject every ID that RFC 8794
//! forbids and validate at the `Segment`'s whole element header, and the check resumes at the child where it stopped,
//! with the header's end and whether its `DocType` came before it. The eighth review read a `Void` element whose size
//! began `3F`, at least 2,031,616 bytes, wait inside a header of 11,631, and a `DocType` "matroska" followed by a null
//! octet and another byte reject, where RFC 8794 has the bytes after the null octet ignored.

use crate::bits::least_big_endian;
use crate::check::state::{Checked, Enclosing, Position, State, Step, bytes, ended, one_of, stop};
use crate::constants::checks::{AFTER_HEADER, SEGMENT_IDENTIFIER, SHORTEST_ELEMENT_HEADER};
use crate::constants::containers::{
  DOCUMENT_TYPE_IDENTIFIER, EBML_MAGIC, LONGEST_HEADER_IDENTIFIER, LONGEST_SIZE, MATROSKA_DOCUMENT_TYPE,
  SMALLEST_ELEMENT, WEBM_DOCUMENT_TYPE,
};
use crate::ebml_string::{agrees, deciding_length};
use crate::input::{Cut, Input};

/// The Matroska check over `input`, from its start where `from` is the default position, from the child of the EBML
/// header that `from` names, or from the element at the root at `from`, where an earlier run of the check stopped.
#[must_use]
pub fn matroska(input: &Input, from: Position) -> Checked {
  ended(check(input, from, MATROSKA_DOCUMENT_TYPE))
}

/// The WebM check over `input`, from where `from` says, as the Matroska check is.
#[must_use]
pub fn webm(input: &Input, from: Position) -> Checked {
  ended(check(input, from, WEBM_DOCUMENT_TYPE))
}

/// What a variable-size integer is to the check.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
  /// An Element ID, kept with its marker.
  Identifier,
  /// The size of an element that is no Master Element, or of the EBML header, which must be known.
  Size,
  /// The size of the `Segment`, which may be unknown.
  SegmentSize,
}

/// The bits after the marker of a variable-size integer of `length` bytes, each byte giving a bit to the marker and
/// the rest to the value (RFC 8794, section 4), all set.
fn all_set(length: usize) -> u64 {
  let width = u32::try_from(length)
    .unwrap_or(u32::MAX)
    .saturating_mul(u8::BITS.saturating_sub(1));
  1_u64.checked_shl(width).unwrap_or_default().saturating_sub(1)
}

/// The length of the EBML variable-size integer of `field` at `from`, inside `end`, read for the structure at `at`
/// from its first byte: a rejection where it starts at `end`, and where that byte gives a length longer than the
/// field's or one that passes `end`.
fn length_of(input: &Input, at: usize, from: usize, end: usize, field: Field) -> Step<usize> {
  if from >= end {
    return stop(State::Rejected, at);
  }
  let first = bytes(input, at, from, 1)?.first().copied().unwrap_or_default();
  let length = usize::try_from(first.leading_zeros())
    .unwrap_or(usize::MAX)
    .saturating_add(1);
  let longest = if field == Field::Identifier {
    LONGEST_HEADER_IDENTIFIER
  } else {
    LONGEST_SIZE
  };
  if length > longest {
    return stop(State::Rejected, at);
  }
  inside(at, from, length, end)?;
  Ok(length)
}

/// The least value of the size of `length` bytes at `from` that the bytes held allow, its bytes lacked taken as zeros,
/// without its marker; past the largest offset, the largest offset, which no input holds.
fn least_size(input: &Input, from: usize, length: usize) -> usize {
  let least = least_big_endian(input.run(from), length) & all_set(length);
  usize::try_from(least).unwrap_or(usize::MAX)
}

/// The value of the EBML variable-size integer of `field` of `length` bytes at `from`, read whole for the structure at
/// `at`: a rejection where an ID has all of its bits after its marker set or a shorter encoding holds it, and where a
/// size that must be known has all of those bits set. A value past the largest offset is taken as the largest offset,
/// which no input holds.
fn value_of(input: &Input, at: usize, from: usize, length: usize, field: Field) -> Step<usize> {
  let value = least_big_endian(bytes(input, at, from, length)?, length);
  let every_bit = all_set(length);
  let unmarked = value & every_bit;
  let refused = match field {
    // A length shorter by a byte holds every value below its own all-ones value.
    Field::Identifier => unmarked == every_bit || unmarked < all_set(length.saturating_sub(1)),
    Field::Size => unmarked == every_bit,
    Field::SegmentSize => false,
  };
  if refused {
    return stop(State::Rejected, at);
  }
  let kept = if field == Field::Identifier { value } else { unmarked };
  Ok(usize::try_from(kept).unwrap_or(usize::MAX))
}

/// The EBML variable-size integer of `field` at `from`, inside `end`, and its length, read for the structure at `at`.
fn integer(input: &Input, at: usize, from: usize, end: usize, field: Field) -> Step<(usize, usize)> {
  let length = length_of(input, at, from, end, field)?;
  Ok((value_of(input, at, from, length, field)?, length))
}

/// The end of `length` bytes from `from`, where it passes neither `end` nor the largest offset; a rejection at the
/// structure at `at` where it passes `end`.
fn inside(at: usize, from: usize, length: usize, end: usize) -> Step<usize> {
  match from.checked_add(length) {
    Some(after) if after <= end => Ok(after),
    _ => stop(State::Rejected, at),
  }
}

/// Whether the ID of `length` bytes at `at` can still be the `DocType`'s, as far as the bytes held show it.
fn may_be_document(input: &Input, at: usize, length: usize) -> bool {
  let held = input.run(at);
  let held = held.get(..length).unwrap_or(held);
  u16::try_from(DOCUMENT_TYPE_IDENTIFIER)
    .map(u16::to_be_bytes)
    .is_ok_and(|identifier| identifier.len() == length && identifier.starts_with(held))
}

/// The child of the EBML header at `at`, inside `header`: where it ends, and whether it is the `DocType`, whose value
/// must be `wanted` (RFC 8794, sections 7.4 and 13). Each part of the child is judged from the bytes held of it as
/// detection's rule judges it, before the bytes after it are asked for, as the eighth review of the proposal asked,
/// which read a `Void` element whose size began `3F`, at least 2,031,616 bytes, wait inside a header of 11,631: a
/// header without room left for an element, or for the `DocType` of `wanted` where it has not come yet, rejects the
/// candidate; so does a child that its ID's first byte, or its least size, its bytes lacked taken as zeros, ends past
/// the header, or, before the `DocType` came, where it no longer has room after the child, which can be the
/// `DocType` only where its ID's bytes held agree.
fn child(input: &Input, at: usize, header: Enclosing, wanted: &[u8]) -> Step<(usize, bool)> {
  let document_room = SMALLEST_ELEMENT.saturating_add(wanted.len());
  let least = if header.found {
    SHORTEST_ELEMENT_HEADER
  } else {
    document_room
  };
  if header.end.checked_sub(at).is_none_or(|room| room < least) {
    return stop(State::Rejected, at);
  }
  // Before the `DocType` came, another element ends where the `DocType` still has room after it.
  let other_end = if header.found {
    header.end
  } else {
    header.end.saturating_sub(document_room)
  };
  let identifier_length = length_of(input, at, at, header.end, Field::Identifier)?;
  let size_at = at.saturating_add(identifier_length);
  let end = if may_be_document(input, at, identifier_length) {
    header.end
  } else {
    other_end
  };
  // An element holds at least its ID and a size of one byte.
  inside(at, size_at, 1, end)?;
  let document = value_of(input, at, at, identifier_length, Field::Identifier)? == DOCUMENT_TYPE_IDENTIFIER;
  let end = if document { header.end } else { other_end };
  let size_length = length_of(input, at, size_at, end, Field::Size)?;
  let data = size_at.saturating_add(size_length);
  let least = least_size(input, size_at, size_length);
  inside(at, data, if document { least.max(wanted.len()) } else { least }, end)?;
  let length = value_of(input, at, size_at, size_length, Field::Size)?;
  let after = inside(at, data, length, end)?;
  if !document {
    return Ok((after, false));
  }
  if !agrees(input.run(data), length, wanted) {
    return stop(State::Rejected, at);
  }
  bytes(input, at, data, deciding_length(length, wanted))?;
  Ok((after, true))
}

/// The end of the EBML header, from its magic where `from` names no child of it, or from the child that it names,
/// once every child is read inside it and its `DocType` is `wanted`. Where the check lacks a child's bytes, it stops
/// at that child with the header's end and whether the `DocType` came before it.
fn header_end(input: &Input, from: Position, wanted: &[u8]) -> Step<usize> {
  let (mut at, mut header) = if let Some(header) = from.enclosing {
    (from.at, header)
  } else {
    one_of(input, 0, 0, &[EBML_MAGIC])?;
    let (size, size_length) = integer(input, 0, EBML_MAGIC.len(), usize::MAX, Field::Size)?;
    let first = EBML_MAGIC.len().saturating_add(size_length);
    let Some(end) = first.checked_add(size) else {
      return stop(State::NotCheckable(Some(Cut::InputEnd)), 0);
    };
    (first, Enclosing { end, found: false })
  };
  while at < header.end {
    input.progress().visit();
    let (after, document_type) = child(input, at, header, wanted).map_err(|checked| checked.within(header))?;
    header.found |= document_type;
    at = after;
  }
  if !header.found {
    return stop(State::Rejected, at);
  }
  Ok(header.end)
}

/// The check from where `from` says, the EBML header first unless `from` is past it, then the elements at the root,
/// past the `Void` elements, to the `Segment`.
fn check(input: &Input, from: Position, wanted: &[u8]) -> Step<Checked> {
  let mut at = if from.at == 0 || from.enclosing.is_some() {
    header_end(input, from, wanted)?
  } else {
    from.at
  };
  loop {
    input.progress().visit();
    let identifier = one_of(input, at, at, &AFTER_HEADER)?;
    let size_at = at.saturating_add(identifier.len());
    if identifier == SEGMENT_IDENTIFIER {
      integer(input, at, size_at, usize::MAX, Field::SegmentSize)?;
      return Ok(Checked::finished(State::Validated, at));
    }
    let (size, size_length) = integer(input, at, size_at, usize::MAX, Field::Size)?;
    let Some(next) = size_at.checked_add(size_length).and_then(|data| data.checked_add(size)) else {
      return stop(State::NotCheckable(Some(Cut::InputEnd)), at);
    };
    at = next;
  }
}
