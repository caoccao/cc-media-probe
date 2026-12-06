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

//! Matroska and WebM: the EBML header and its `DocType` (RFC 8794, sections 4, 8.1 and 11.2.6; RFC 9559, section
//! 4.3, "The docType of the EBML Header MUST be "matroska""; the WebM Container Guidelines, "webm"). Every child's ID,
//! size and data lie inside the header's declared size (RFC 8794, section 6.1), which the review of the G3.5 proposal
//! read broken by a `DocType` beyond a header of one byte. A header that the bytes read cut short waits for the least
//! input that can still hold the wanted `DocType` inside the header: the element whose ID is cut, as `DocType` with a
//! size of one byte, or the next element after one whose size the bytes read fix in part. Sizes keep their eight bytes
//! (RFC 8794, section 4.4), as the second review of the proposal asked, which read a header of 2^32 bytes ruled out.
//! A child whose ID the bytes read show is not `DocType` is another element, at least its ID and a size of one byte,
//! and the `DocType` can only follow it, as the third review of the proposal asked, which read a child ID starting
//! with `41` wait in a header of seven bytes. Detection reads the children up to the `DocType`; the validation check
//! of section 10 of the proposal parses the rest. The walk resumes past the children that an earlier pass passed
//! (section 5.1), as the maintainer chose at the seventh review of the proposal, whose sibling read 8,000 children
//! from a forward-only source walked again from the first at each pass. The `DocType`'s value ends at its first null
//! octet, past which RFC 8794, section 13, has the bytes ignored, as the eighth review of the proposal asked, which
//! read "webm" followed by a null octet and another byte not match: the rule decides at the byte after the name.

use crate::detect::constants::containers::{
  DOCUMENT_TYPE_IDENTIFIER, EBML_MAGIC, LONGEST_HEADER_IDENTIFIER, LONGEST_SIZE, SMALLEST_ELEMENT,
};
use crate::detect::constants::containers::{MATROSKA_DOCUMENT_TYPE, WEBM_DOCUMENT_TYPE};
use crate::detect::ebml_string::{agrees, deciding_length};
use crate::detect::evaluation::Evaluation;
use crate::detect::level::Level;
use crate::detect::progress::Walker;
use crate::detect::view::View;

/// Matroska: an EBML header whose `DocType` is "matroska".
pub(crate) fn matroska(view: &View) -> Evaluation {
  document_type_is(view, MATROSKA_DOCUMENT_TYPE)
}

/// WebM: an EBML header whose `DocType` is "webm".
pub(crate) fn webm(view: &View) -> Evaluation {
  document_type_is(view, WEBM_DOCUMENT_TYPE)
}

fn document_type_is(view: &View, wanted: &'static [u8]) -> Evaluation {
  document_type(view, wanted).map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

/// A variable-size integer of RFC 8794, section 4, as far as the bytes read hold it.
enum Integer {
  /// Its value, with the marker where it was read with it, and its length.
  Whole(usize, usize),
  /// The bytes read end inside it, which is `length` bytes long and at least `least`, its bytes lacked taken as
  /// zeros.
  Cut {
    /// Its length.
    length: usize,
    /// The least value that the bytes read allow.
    least: usize,
  },
}

/// The input that holds an element at `at` and the `DocType` of `wanted` right after it, or at it where `at` is
/// where the `DocType` can start: no match where that passes `end`, the header's end, since the `DocType` lies inside
/// it (the second review of the proposal, which read a header of seven bytes wait past them).
fn least_document_type(view: &View, at: usize, end: usize, wanted: &[u8]) -> Evaluation {
  let least = at.saturating_add(SMALLEST_ELEMENT).saturating_add(wanted.len());
  if least > end {
    Evaluation::NoMatch
  } else {
    Evaluation::pending(view.absolute(least))
  }
}

/// Whether the EBML header at the view's start has the `DocType` `wanted`, its value ending at its first null octet
/// (RFC 8794, sections 7.4 and 13), its children walked from the first that an earlier pass did not pass.
fn document_type(view: &View, wanted: &'static [u8]) -> Result<(), Evaluation> {
  let after_magic = EBML_MAGIC.len();
  match view.expect(0, EBML_MAGIC) {
    Err(Evaluation::Pending(_)) => {
      return Err(least_document_type(
        view,
        after_magic.saturating_add(1),
        usize::MAX,
        wanted,
      ));
    }
    other => other?,
  }
  let (size, size_length) = match variable_integer(view, after_magic, false)? {
    Integer::Whole(size, length) => (size, length),
    Integer::Cut { length, .. } => {
      return Err(least_document_type(
        view,
        after_magic.saturating_add(length),
        usize::MAX,
        wanted,
      ));
    }
  };
  let first = after_magic.saturating_add(size_length);
  let end = first.saturating_add(size);
  let walker = Walker::Header(wanted);
  let start = view.absolute(0);
  let mut at = view.progress().resume(walker, start).max(first);
  while at < end {
    view.progress().visit();
    // The header must still have room for the `DocType` after what was read of it.
    if let Evaluation::NoMatch = least_document_type(view, at, end, wanted) {
      return Err(Evaluation::NoMatch);
    }
    let (identifier, identifier_length) = match variable_integer(view, at, true)? {
      Integer::Whole(identifier, length) => (identifier, length),
      Integer::Cut { length, .. } if length > LONGEST_HEADER_IDENTIFIER => return Err(Evaluation::NoMatch),
      Integer::Cut { length, .. } => {
        // No byte read leaves the ID's length unknown, so it can still be `DocType`.
        let read = view.available(at, length);
        let document = read.is_empty()
          || u16::try_from(DOCUMENT_TYPE_IDENTIFIER)
            .map(u16::to_be_bytes)
            .is_ok_and(|identifier| identifier.len() == length && identifier.starts_with(read));
        let from = if document {
          at
        } else {
          at.saturating_add(length).saturating_add(1)
        };
        return Err(least_document_type(view, from, end, wanted));
      }
    };
    let size_at = at.saturating_add(identifier_length);
    if identifier_length > LONGEST_HEADER_IDENTIFIER || size_at >= end {
      return Err(Evaluation::NoMatch);
    }
    let document = identifier == DOCUMENT_TYPE_IDENTIFIER;
    let (length, length_length) = match variable_integer(view, size_at, false)? {
      Integer::Whole(length, length_length) => (length, length_length),
      Integer::Cut { length, least } => {
        let data = size_at.saturating_add(length);
        if document {
          // The element holds at least `wanted`, and the byte after it decides where the element holds more.
          let least = least.max(wanted.len());
          return Err(if data.saturating_add(least) > end {
            Evaluation::NoMatch
          } else {
            Evaluation::pending(view.absolute(data.saturating_add(deciding_length(least, wanted))))
          });
        }
        // The element ends no earlier than its least size allows, and the `DocType` can only follow it.
        let next = data.saturating_add(least);
        return Err(least_document_type(view, next, end, wanted));
      }
    };
    let data = size_at.saturating_add(length_length);
    let after = data.saturating_add(length);
    if after > end {
      return Err(Evaluation::NoMatch);
    }
    if document {
      return string_is(view, data, length, wanted);
    }
    at = after;
    view.progress().keep(walker, start, after);
  }
  Err(Evaluation::NoMatch)
}

/// Whether the string of `length` bytes at `data` has the value `wanted`, each byte read that decides compared.
fn string_is(view: &View, data: usize, length: usize, wanted: &[u8]) -> Result<(), Evaluation> {
  let deciding = deciding_length(length, wanted);
  let read = view.available(data, deciding);
  if !agrees(read, length, wanted) {
    return Err(Evaluation::NoMatch);
  }
  if read.len() < deciding {
    return Err(Evaluation::pending(view.absolute(data.saturating_add(deciding))));
  }
  Ok(())
}

/// An EBML variable-size integer at `at`, with its marker where `with_marker`, as an Element ID keeps it; no match
/// where its first byte has no marker, or where all of its bits are set, which leaves a size unknown. A value beyond
/// what the platform addresses is taken as the largest it does, which no input holds.
fn variable_integer(view: &View, at: usize, with_marker: bool) -> Result<Integer, Evaluation> {
  let Some(first) = view.available(at, 1).first().copied() else {
    return Ok(Integer::Cut { length: 1, least: 0 });
  };
  let length = usize::try_from(first.leading_zeros())
    .map_err(|_| Evaluation::NoMatch)?
    .saturating_add(1);
  if length > LONGEST_SIZE {
    return Err(Evaluation::NoMatch);
  }
  let bytes = view.available(at, length);
  let mut value = 0_u64;
  for position in 0..length {
    let byte = bytes.get(position).copied().unwrap_or_default();
    value = value.checked_shl(u8::BITS).unwrap_or_default() | u64::from(byte);
  }
  let width = u32::try_from(length)
    .map_err(|_| Evaluation::NoMatch)?
    .saturating_mul(u8::BITS);
  let marker = 1_u64
    .checked_shl(width.saturating_sub(u32::try_from(length).unwrap_or_default()))
    .unwrap_or_default();
  let unmarked = value & marker.saturating_sub(1);
  let kept = if with_marker { value } else { unmarked };
  let kept = usize::try_from(kept).unwrap_or(usize::MAX);
  if bytes.len() < length {
    return Ok(Integer::Cut { length, least: kept });
  }
  if !with_marker && unmarked == marker.saturating_sub(1) {
    return Err(Evaluation::NoMatch);
  }
  Ok(Integer::Whole(kept, length))
}
