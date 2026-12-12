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

//! AC-3 and E-AC-3 syncframes (ETSI TS 102 366, sections 4.4.1 and 4.4.2, table 4.13 for an AC-3 syncframe's size,
//! and annex E, sections E.1.2 and E.1.3.1, for E-AC-3's `frmsiz` and `bsid`; `ietf-draft-cellar-codec` sections
//! 3.4.12 and 3.4.13 for AC-3's `bsid` 9 and 10; `docs/design/detection.md` section 6), each found where the last
//! one's length ends. TrueHD's access units, among which AC-3 syncframes may stand, read the
//! AC-3 syncframe here (`rules::truehd`).

use crate::detect::constants::audio::{
  AC3_BSID_BITS, AC3_CODE_BITS, AC3_HEADER_LENGTH, AC3_ODD_RATE, AC3_RATE_BITS, AC3_RESERVED_RATE, AC3_SYNCHRONIZATION,
  AC3_SYNCHRONIZATION_BITS, CRC_BITS, ENHANCED_SIZE_BITS, ENHANCED_SKIPPED_BITS, FRAME_RUN, LARGEST_AC3_BSID,
  LARGEST_ENHANCED_BSID, LARGEST_ENHANCED_STREAM_AC3_BSID, RESERVED_STREAM_TYPE, SMALLEST_ENHANCED_BSID,
  STREAM_TYPE_BITS, SUBSTREAM_BITS, WORD_LENGTH,
};
use crate::detect::constants::tables::AC3_FRAME_WORDS;
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::Fields;
use crate::detect::run::{Shape, Unit, run};
use crate::detect::view::View;

/// The least AC-3 syncframe, 64 words at 48 kHz (table 4.13).
fn smallest_ac3() -> usize {
  AC3_FRAME_WORDS
    .first()
    .and_then(|row| row.iter().min())
    .and_then(|words| usize::try_from(*words).ok())
    .map_or(AC3_HEADER_LENGTH, |words| words.saturating_mul(WORD_LENGTH))
}

/// The least AC-3 syncframe of the sample rate `rate` and the size code `code` read (table 4.13), either lacked
/// taken at the value that gives the least; none where none is valid.
fn least_ac3(rate: Option<u32>, code: Option<u32>) -> Option<usize> {
  let words = AC3_FRAME_WORDS.iter().enumerate().flat_map(|(row, columns)| {
    columns.iter().enumerate().filter_map(move |(column, words)| {
      let row = u32::try_from(row).ok()?;
      let column = u32::try_from(column).ok()?;
      let rows = code.is_none_or(|code| code.checked_shr(1) == Some(row));
      let columns = rate.is_none_or(|rate| rate == column);
      let odd = u32::from(column == AC3_ODD_RATE) & code.unwrap_or_default();
      (rows && columns).then(|| words.checked_add(odd)).flatten()
    })
  });
  words
    .min()
    .and_then(|words| usize::try_from(words).ok())
    .map(|words| words.saturating_mul(WORD_LENGTH))
}

/// The AC-3 syncframe at `offset`, of a `bsid` up to `largest`, whose length `fscod` and `frmsizecod` give; before
/// they are read, the least syncframe that those read allow, as the fourth review of the proposal asked, which read
/// `0B 77 00 FF` ask for 6 bytes where E-AC-3's frame of 512 and AC-3's least of 128 are both longer.
pub(crate) fn ac3_frame(view: &View, offset: usize, largest: u32) -> Unit {
  let mut fields = Fields::at(view, offset, AC3_HEADER_LENGTH);
  fields.expect(AC3_SYNCHRONIZATION_BITS, AC3_SYNCHRONIZATION);
  fields.skip(CRC_BITS);
  let rate = fields.read(AC3_RATE_BITS);
  fields.check(rate.map(|rate| rate != AC3_RESERVED_RATE));
  let code = fields.read(AC3_CODE_BITS);
  let words = rate.zip(code).map(|(rate, code)| {
    let row = usize::try_from(code.checked_shr(1).unwrap_or_default()).ok()?;
    let column = usize::try_from(rate).ok()?;
    let odd = u32::from(rate == AC3_ODD_RATE) & code;
    AC3_FRAME_WORDS.get(row)?.get(column)?.checked_add(odd)
  });
  fields.check(words.map(|words| words.is_some()));
  let bsid = fields.read(AC3_BSID_BITS);
  fields.check(bsid.map(|bsid| bsid <= largest));
  let length = words
    .flatten()
    .and_then(|words| usize::try_from(words).ok())
    .map(|words| words.saturating_mul(WORD_LENGTH));
  let least = length.or_else(|| least_ac3(rate, code)).unwrap_or(AC3_HEADER_LENGTH);
  fields
    .verdict()
    .unit(AC3_HEADER_LENGTH, least, || length.map_or(Unit::Invalid, Unit::Valid))
}

/// The E-AC-3 syncframe at `offset`, of `bsid` 11 to 16 and a `strmtyp` that is not reserved, of `frmsiz` + 1 words.
fn enhanced_frame(view: &View, offset: usize) -> Unit {
  let mut fields = Fields::at(view, offset, AC3_HEADER_LENGTH);
  fields.expect(AC3_SYNCHRONIZATION_BITS, AC3_SYNCHRONIZATION);
  let stream_type = fields.read(STREAM_TYPE_BITS);
  fields.check(stream_type.map(|stream_type| stream_type != RESERVED_STREAM_TYPE));
  fields.skip(SUBSTREAM_BITS);
  // The least size that agrees with its bits read and holds the header fixes the least syncframe.
  let smallest = AC3_HEADER_LENGTH.div_ceil(WORD_LENGTH).saturating_sub(1);
  let (size, whole) = fields.least_from(ENHANCED_SIZE_BITS, u32::try_from(smallest).unwrap_or(u32::MAX));
  let least = usize::try_from(size)
    .ok()
    .and_then(|size| size.checked_add(1)?.checked_mul(WORD_LENGTH))
    .unwrap_or(usize::MAX);
  let length = whole.then_some(least);
  fields.skip(ENHANCED_SKIPPED_BITS);
  let bsid = fields.read(AC3_BSID_BITS);
  fields.check(bsid.map(|bsid| (SMALLEST_ENHANCED_BSID..=LARGEST_ENHANCED_BSID).contains(&bsid)));
  fields
    .verdict()
    .unit(AC3_HEADER_LENGTH, least, || length.map_or(Unit::Invalid, Unit::Valid))
}

/// AC-3: a run of syncframes whose `bsid` is at most 10.
pub(crate) fn ac3(view: &View) -> Evaluation {
  let shape = Shape::new(FRAME_RUN, smallest_ac3(), AC3_HEADER_LENGTH);
  run(view, 0, &shape, |view, offset, _| {
    ac3_frame(view, offset, LARGEST_AC3_BSID)
  })
}

/// E-AC-3: a run of syncframes of either syntax that holds at least one of E-AC-3, whose `bsid` is 11 to 16, since an
/// E-AC-3 stream may carry its independent substream as AC-3, of a `bsid` up to 8.
pub(crate) fn enhanced_ac3(view: &View) -> Evaluation {
  let shape = Shape::new(FRAME_RUN, AC3_HEADER_LENGTH, AC3_HEADER_LENGTH).requiring();
  run(view, 0, &shape, |view, offset, index| {
    let enhanced = enhanced_frame(view, offset);
    match enhanced {
      Unit::Valid(_) => shape.hold(index),
      Unit::Invalid => shape.other(index),
      Unit::Short { .. } => {}
    }
    Unit::either(enhanced, ac3_frame(view, offset, LARGEST_ENHANCED_STREAM_AC3_BSID))
  })
}
