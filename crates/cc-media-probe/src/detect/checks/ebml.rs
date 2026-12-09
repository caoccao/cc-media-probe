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

//! The validation check of Matroska and WebM (`docs/design/detection.md` section 10): the EBML header parses whole
//! within its size, each child's ID, size and data inside it (RFC 8794, section 6.1), its `DocType` the format's (RFC
//! 9559, section 4.3; the WebM Container Guidelines), then the elements at the root after it, past the `Void` elements
//! that "MAY also occur at Root Level" (RFC 8794, section 11.1), to the first other one, which must be the `Segment`,
//! `18 53 80 67` (RFC 9559, section 5.1), whose element header the input holds whole: its ID and its size, of any
//! value, unknown included, which the `Segment` may have (RFC 9559, sections 5.1 and 23.2). An ID longer than four
//! bytes, one whose bits after its marker are all ones or that a shorter encoding holds (RFC 8794, section 5, which RFC
//! 9559, section 4.2, updates to allow 0x80), a size of more than eight bytes or of unknown length, which no child of
//! the header and no `Void` element may have (RFC 8794, sections 4 and 6.2), a second `DocType`, or a second of any
//! of the six other children that the header holds at most once, `EBMLVersion`, `EBMLReadVersion`,
//! `EBMLMaxIDLength`, `EBMLMaxSizeLength`, `DocTypeVersion` and `DocTypeReadVersion` (RFC 8794, sections 11.1.6.5
//! and 11.2.2 to 11.2.8), any other element at the root, a header with no room left for a
//! child, or for the `DocType` before it came, and a child that ends past the header, or past the room that the
//! `DocType` still needs, reject the candidate, each as soon as the bytes held show it: a child's extent from its ID's
//! first byte and from its least size, its bytes lacked taken as zeros. The `DocType`'s value ends at its first null
//! octet (RFC 8794, section 13).
//!
//! The reviews of the proposal shaped it, as the spike that modeled it found: the sixth had the check skip the `Void`
//! elements at the root, as the maintainer chose there; the seventh read a header child of the reserved ID 0xFF, and a
//! `Segment` whose size the input did not hold, validate, and each child that a forward-only source delivered parse the
//! header again from its first child, so the check rejects every ID that RFC 8794 forbids, validates at the `Segment`'s
//! whole element header, and resumes at the child where it stopped, with the header's end and whether its `DocType`
//! came before it, as the maintainer chose there; and the eighth read a `Void` element whose size began `3F`, at least
//! 2,031,616 bytes, wait inside a header of 11,631, and a `DocType` "matroska" followed by a null octet and another
//! byte reject, where RFC 8794 has the bytes after the null octet ignored. The review of plan Phase 3, task 18's fourth
//! part read a second `DocType` "matroska" validate, so the check, which judges whether the header conforms, rejects
//! it, as the maintainer chose there, where RFC 8794 has a reader ignore it (section 12); read a child whose ID began
//! `20 00` at the input's end left not checkable for the input's end, where every byte after them gives an ID that a
//! shorter encoding holds, so the check rejects such an ID as soon as the bytes held show it; and, as its case of a
//! box's size field of 3 followed by a read that failed showed of the ISO check, a check asks for the bytes that it
//! lacks one at a time, each judged as soon as it is held, so that a read that fails past a byte that decides cannot
//! replace what that byte decides. Its second review read an ISO box's size held in part that already ended the box
//! past the largest offset wait for its other bytes; an element at the root had the same gap, so its size held in part
//! ends it there from its least value, where the bytes held rule out the size of unknown length. Its third review read
//! a `Void` element at the root whose size of eight bytes passed the largest offset reject the candidate, since the
//! root was bounded as an element that ends there, so a field at the root, which no element encloses, that passes the
//! largest offset holds the input's end, where one that passes the end of the element that encloses it still rejects
//! the candidate. Its fourth review read a `Void` element of unknown size 3 bytes before the largest offset left not
//! checkable, since the `Segment`'s ID, of 4 bytes, passed it before the byte that tells the two apart was read, so the
//! shortest of the IDs that the bytes held allow bounds the bytes asked for. The second `DocType` left the six other
//! children that the header holds at most once open at G3.6, where the maintainer chose on 2026-12-09 that a second
//! of each rejects the candidate too, once its ID is whole, its value unread.

use super::state::{Checked, Enclosing, Position, State, Step, bytes, ended, one_of, reachable_end, stop};
use crate::detect::bits::{greatest_big_endian, least_big_endian};
use crate::detect::constants::checks::{AFTER_HEADER, SEGMENT_IDENTIFIER, SHORTEST_ELEMENT_HEADER};
use crate::detect::constants::containers::{
  DOCUMENT_TYPE_IDENTIFIER, EBML_MAGIC, LONGEST_HEADER_IDENTIFIER, LONGEST_SIZE, ONCE_IDENTIFIERS, SMALLEST_ELEMENT,
};
use crate::detect::ebml_string::{agrees, deciding_length};
use crate::detect::held::Held;

/// The check of Matroska or WebM, whose `DocType` is `wanted`, over `held`, from its start where `from` is the default
/// position, from the child of the EBML header that `from` names, or from the element at the root at `from`, where an
/// earlier run of the check stopped.
pub(crate) fn ebml(held: &Held, from: Position, wanted: &[u8]) -> Checked {
  ended(check(held, from, wanted))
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

/// The length of the EBML variable-size integer of `field` at `from`, read for the structure at `at` from its first
/// byte, inside `end`, the end of the element that encloses it, where one does: a rejection where that byte gives a
/// length longer than the field's, and where it starts at `end` or that byte gives a length that passes `end`; at the
/// root, which no element encloses, the input's end where that length passes the largest offset, which no input holds.
fn length_of(held: &Held, at: usize, from: usize, end: Option<usize>, field: Field) -> Step<usize> {
  if end.is_some_and(|end| from >= end) {
    return stop(State::Rejected, at);
  }
  let first = bytes(held, at, from, 1)?.first().copied().unwrap_or_default();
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
  match end {
    Some(end) => inside(at, from, length, end)?,
    None => reachable_end(at, from, length)?,
  };
  Ok(length)
}

/// The least value of the size of `length` bytes at `from` that the bytes held allow, its bytes lacked taken as zeros,
/// without its marker; past the largest offset, the largest offset, which no input holds.
fn least_size(held: &Held, from: usize, length: usize) -> usize {
  let least = least_big_endian(held.run(from), length) & all_set(length);
  usize::try_from(least).unwrap_or(usize::MAX)
}

/// The value of the EBML variable-size integer of `field` of `length` bytes at `from`, read whole for the structure at
/// `at`: a rejection where an ID has all of its bits after its marker set or a shorter encoding holds it, the latter as
/// soon as the bytes held show that it does whatever the bytes lacked are, and where a size that must be known has all
/// of those bits set. A value past the largest offset is taken as the largest offset, which no input holds.
fn value_of(held: &Held, at: usize, from: usize, length: usize, field: Field) -> Step<usize> {
  let every_bit = all_set(length);
  // A length shorter by a byte holds every value below its own all-ones value, so an ID whose greatest value, its
  // bytes lacked taken with every bit set, lies below it is rejected before they are asked for.
  let greatest = greatest_big_endian(held.run(from), length) & every_bit;
  if field == Field::Identifier && greatest < all_set(length.saturating_sub(1)) {
    return stop(State::Rejected, at);
  }
  let value = least_big_endian(bytes(held, at, from, length)?, length);
  let unmarked = value & every_bit;
  let refused = match field {
    Field::Identifier | Field::Size => unmarked == every_bit,
    Field::SegmentSize => false,
  };
  if refused {
    return stop(State::Rejected, at);
  }
  let kept = if field == Field::Identifier { value } else { unmarked };
  Ok(usize::try_from(kept).unwrap_or(usize::MAX))
}

/// The EBML variable-size integer of `field` at `from`, inside `end` where an element encloses it, and its length,
/// read for the structure at `at`.
fn integer(held: &Held, at: usize, from: usize, end: Option<usize>, field: Field) -> Step<(usize, usize)> {
  let length = length_of(held, at, from, end, field)?;
  Ok((value_of(held, at, from, length, field)?, length))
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
fn may_be_document(held: &Held, at: usize, length: usize) -> bool {
  let run = held.run(at);
  let run = run.get(..length).unwrap_or(run);
  u16::try_from(DOCUMENT_TYPE_IDENTIFIER)
    .map(u16::to_be_bytes)
    .is_ok_and(|identifier| identifier.len() == length && identifier.starts_with(run))
}

/// The end of the element at the root at `at`, which is no `Segment`, whose size starts at `from`: the input's end
/// where the size's least value, its bytes lacked taken as zeros, already ends the element past the largest offset,
/// before the bytes lacked are asked for, where the bytes held rule out the size of unknown length, all ones, which
/// rejects the candidate instead.
fn element_end(held: &Held, at: usize, from: usize) -> Step<usize> {
  let length = length_of(held, at, from, None, Field::Size)?;
  let data = from.saturating_add(length);
  let every_bit = all_set(length);
  if greatest_big_endian(held.run(from), length) & every_bit != every_bit {
    reachable_end(at, data, least_size(held, from, length))?;
  }
  // Once the size is whole, its least value is the size, so the end that it gives lies inside the largest offset.
  Ok(data.saturating_add(value_of(held, at, from, length, Field::Size)?))
}

/// The bit of the child of the EBML header whose ID is `identifier` among the other children that the header holds at
/// most once, none for any other child.
fn once_bit(identifier: usize) -> u8 {
  ONCE_IDENTIFIERS
    .iter()
    .position(|once| *once == identifier)
    .and_then(|index| 1_u8.checked_shl(u32::try_from(index).ok()?))
    .unwrap_or_default()
}

/// The child of the EBML header at `at`, inside `header`: where it ends, whether it is the `DocType`, whose value
/// must be `wanted` (RFC 8794, sections 7.4 and 13), and its bit among the other children that the header holds at
/// most once, which a second of rejects the candidate, as a second `DocType` does. Each part of the child is judged from the bytes held of it as
/// detection's rule judges it, before the bytes after it are asked for, as the eighth review of the proposal asked,
/// which read a `Void` element whose size began `3F`, at least 2,031,616 bytes, wait inside a header of 11,631: a
/// header without room left for an element, or for the `DocType` of `wanted` where it has not come yet, rejects the
/// candidate; so does a child that its ID's first byte, or its least size, its bytes lacked taken as zeros, ends past
/// the header, or, before the `DocType` came, where it no longer has room after the child, which can be the
/// `DocType` only where its ID's bytes held agree.
fn child(held: &Held, at: usize, header: Enclosing, wanted: &[u8]) -> Step<(usize, bool, u8)> {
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
  let identifier_length = length_of(held, at, at, Some(header.end), Field::Identifier)?;
  let size_at = at.saturating_add(identifier_length);
  let end = if may_be_document(held, at, identifier_length) {
    header.end
  } else {
    other_end
  };
  // An element holds at least its ID and a size of one byte.
  inside(at, size_at, 1, end)?;
  let identifier = value_of(held, at, at, identifier_length, Field::Identifier)?;
  let document = identifier == DOCUMENT_TYPE_IDENTIFIER;
  let once = once_bit(identifier);
  // The header holds one `DocType` (RFC 8794, sections 11.1.6.5 and 11.2.6), and at most one of each of six other
  // children (sections 11.2.2 to 11.2.8), so a second rejects the candidate.
  if document && header.found || once & header.once != 0 {
    return stop(State::Rejected, at);
  }
  let end = if document { header.end } else { other_end };
  let size_length = length_of(held, at, size_at, Some(end), Field::Size)?;
  let data = size_at.saturating_add(size_length);
  let least = least_size(held, size_at, size_length);
  inside(at, data, if document { least.max(wanted.len()) } else { least }, end)?;
  let length = value_of(held, at, size_at, size_length, Field::Size)?;
  let after = inside(at, data, length, end)?;
  if !document {
    return Ok((after, false, once));
  }
  if !agrees(held.run(data), length, wanted) {
    return stop(State::Rejected, at);
  }
  bytes(held, at, data, deciding_length(length, wanted))?;
  Ok((after, true, once))
}

/// The end of the EBML header, from its magic where `from` names no child of it, or from the child that it names,
/// once every child is read inside it and its `DocType` is `wanted`. Where the check lacks a child's bytes, it stops
/// at that child with the header's end and whether the `DocType` came before it.
fn header_end(held: &Held, from: Position, wanted: &[u8]) -> Step<usize> {
  let (mut at, mut header) = if let Some(header) = from.enclosing {
    (from.at, header)
  } else {
    one_of(held, 0, 0, &[EBML_MAGIC])?;
    let (size, size_length) = integer(held, 0, EBML_MAGIC.len(), None, Field::Size)?;
    let first = EBML_MAGIC.len().saturating_add(size_length);
    let end = reachable_end(0, first, size)?;
    (
      first,
      Enclosing {
        end,
        found: false,
        once: 0,
      },
    )
  };
  while at < header.end {
    held.progress().visit();
    let (after, document_type, once) = child(held, at, header, wanted).map_err(|checked| checked.within(header))?;
    header.found |= document_type;
    header.once |= once;
    at = after;
  }
  if !header.found {
    return stop(State::Rejected, at);
  }
  Ok(header.end)
}

/// The check from where `from` says, the EBML header first unless `from` is past it, then the elements at the root,
/// past the `Void` elements, to the `Segment`.
fn check(held: &Held, from: Position, wanted: &[u8]) -> Step<Checked> {
  let mut at = if from.at == 0 || from.enclosing.is_some() {
    header_end(held, from, wanted)?
  } else {
    from.at
  };
  loop {
    held.progress().visit();
    let identifier = one_of(held, at, at, &AFTER_HEADER)?;
    let size_at = at.saturating_add(identifier.len());
    if identifier == SEGMENT_IDENTIFIER {
      integer(held, at, size_at, None, Field::SegmentSize)?;
      return Ok(Checked::finished(State::Validated, at));
    }
    at = element_end(held, at, size_at)?;
  }
}
