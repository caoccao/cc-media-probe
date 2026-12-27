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

//! The RIFF family and its 64-bit relatives: a RIFF form and its form type (Multimedia Programming Interface and Data
//! Specifications 1.0, chapter 2; the AVI RIFF File Reference, "RIFF ('AVI ' …)"); RF64 (EBU Tech 3306 version 1.1,
//! annex A.2: `RF64`, the size -1 or a size used as it is, `WAVE`, then `ds64` as the first chunk); BW64 (ITU-R
//! BS.2088-2, sections 3.1 and 3.2: `BW64` in place of `RIFF`, the size 0xFFFFFFFF, then `ds64`); and Wave64,
//! whose chunks are GUIDs with sizes that include their own header (`multimedia-wiki-wave64`, the known chunk GUIDs
//! `riff` and `wave`, stored as the bytes of a little-endian GUID). Each size must hold what the rule reads inside
//! its chunk, as the second review of the proposal asked, which read sizes of 0 identified.

use crate::detect::bits::little_endian;
use crate::detect::constants::containers::{
  AVI_FORM, BW64_CHUNK_SIZE, BW64_MAGIC, CHUNK_HEADER_LENGTH, DATA_SIZE_CHUNK, FIELD_LENGTH, FORM_TYPE_LENGTH,
  RF64_MAGIC, RIFF_MAGIC, UNUSED_CHUNK_SIZE, WAVE_FORM, WAVE64_LEAST_SIZE, WAVE64_RIFF_GUID, WAVE64_SIZE_LENGTH,
  WAVE64_WAVE_GUID,
};
use crate::detect::entry::Family;
use crate::detect::evaluation::Evaluation;
use crate::detect::level::Level;
use crate::detect::view::{View, index, sum};

/// AVI: a RIFF form of type `AVI `.
pub(crate) fn avi(view: &View) -> Evaluation {
  form_is(view, AVI_FORM)
}

/// WAVE: a RIFF form of type `WAVE`.
pub(crate) fn wave(view: &View) -> Evaluation {
  form_is(view, WAVE_FORM)
}

/// The RIFF family: a RIFF form of a type that no entry lists, decided once the form type is whole.
pub(crate) fn family(view: &View) -> Evaluation {
  let checked = form_type(view).and_then(|()| view.bytes(CHUNK_HEADER_LENGTH, FORM_TYPE_LENGTH));
  match checked {
    Ok(found) if found != AVI_FORM && found != WAVE_FORM => Evaluation::Family(Family::Riff),
    Ok(_) => Evaluation::NoMatch,
    Err(evaluation) => evaluation,
  }
}

/// A RIFF form of type `wanted`: no match as soon as a byte of the form type read differs from it.
fn form_is(view: &View, wanted: &[u8]) -> Evaluation {
  let checked = form_type(view).and_then(|()| view.expect(CHUNK_HEADER_LENGTH, wanted));
  checked.map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

/// `RIFF` and a size that covers the form type, which lies inside the chunk (the review of the G3.5 proposal read
/// `AVI ` outside a chunk of size 0 identified): the size is a little-endian number, so the bytes read of it can rule
/// it out only once whole.
fn form_type(view: &View) -> Result<(), Evaluation> {
  let whole = sum(CHUNK_HEADER_LENGTH, FORM_TYPE_LENGTH)?;
  match view.expect(0, RIFF_MAGIC) {
    Err(Evaluation::Pending(_)) => return Err(Evaluation::pending(view.absolute(whole))),
    Err(evaluation) => return Err(evaluation),
    Ok(()) => {}
  }
  let size = view.available(RIFF_MAGIC.len(), FIELD_LENGTH);
  if size.len() < FIELD_LENGTH {
    return Err(Evaluation::pending(view.absolute(whole)));
  }
  if little_endian(size).is_some_and(|size| index(size).is_ok_and(|size| size < FORM_TYPE_LENGTH)) {
    return Err(Evaluation::NoMatch);
  }
  Ok(())
}

/// RF64: `RF64`, a size of -1 or one that holds `WAVE` and the `ds64` identifier, `WAVE`, then the `ds64` chunk.
/// The size is a little-endian number, so its bytes read rule it out only once whole.
pub(crate) fn rf64(view: &View) -> Evaluation {
  let inside = FORM_TYPE_LENGTH.saturating_add(DATA_SIZE_CHUNK.len());
  let size = view.available(RIFF_MAGIC.len(), FIELD_LENGTH);
  let fits = |size: u32| size == UNUSED_CHUNK_SIZE || index(size).is_ok_and(|size| size >= inside);
  if size.len() == FIELD_LENGTH && little_endian(size).is_some_and(|size| !fits(size)) {
    return Evaluation::NoMatch;
  }
  sixty_four(view, RF64_MAGIC, &[])
}

/// BW64: `BW64`, the size 0xFFFFFFFF, `WAVE`, then the `ds64` chunk.
pub(crate) fn bw64(view: &View) -> Evaluation {
  sixty_four(view, BW64_MAGIC, BW64_CHUNK_SIZE)
}

/// `magic`, a size that starts with `size`, `WAVE`, then the `ds64` chunk.
fn sixty_four(view: &View, magic: &[u8], size: &[u8]) -> Evaluation {
  let first_chunk = CHUNK_HEADER_LENGTH.saturating_add(FORM_TYPE_LENGTH);
  let checked = view.expect_all(&[
    (0, magic),
    (magic.len(), size),
    (CHUNK_HEADER_LENGTH, WAVE_FORM),
    (first_chunk, DATA_SIZE_CHUNK),
  ]);
  checked.map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}

/// Wave64: the `riff` GUID, a 64-bit size that holds the chunk's header and the `wave` GUID, then the `wave` GUID.
pub(crate) fn wave64(view: &View) -> Evaluation {
  let size_at = WAVE64_RIFF_GUID.len();
  let size = view.available(size_at, WAVE64_SIZE_LENGTH);
  if size.len() == WAVE64_SIZE_LENGTH {
    let value = size.iter().rev().fold(0_u64, |value, byte| {
      value.checked_shl(u8::BITS).unwrap_or_default() | u64::from(*byte)
    });
    if value < WAVE64_LEAST_SIZE {
      return Evaluation::NoMatch;
    }
  }
  let form_at = size_at.saturating_add(WAVE64_SIZE_LENGTH);
  let checked = view.expect_all(&[(0, WAVE64_RIFF_GUID), (form_at, WAVE64_WAVE_GUID)]);
  checked.map_or_else(|evaluation| evaluation, |()| Evaluation::Match(Level::Certain))
}
