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
//! and annex E, sections E.1.2 and E.1.3.1, for E-AC-3's `frmsiz` and `bsid`), and TrueHD access units (the Dolby
//! TrueHD high-level bitstream description, sections 3.1, 3.3, 4.1, 4.2 and 4.5), which may be interleaved with AC-3
//! syncframes (`uspto-us-8086331`, as the maintainer decided in Phase 1, task 17: each frame read by its own sync word
//! and length).

use crate::constants::audio::{
  AC3_BSID_BITS, AC3_CODE_BITS, AC3_HEADER_LENGTH, AC3_ODD_RATE, AC3_RATE_BITS, AC3_RESERVED_RATE, AC3_SYNCHRONIZATION,
  AC3_SYNCHRONIZATION_BITS, CHANNEL_MEANING_EXTRA_FLAG, CHANNEL_MEANING_EXTRA_FLAG_AT, CHANNEL_MEANING_EXTRA_LENGTH_AT,
  CRC_BITS, DIRECTORY_ENTRY_LENGTH, ENHANCED_SIZE_BITS, ENHANCED_SKIPPED_BITS, EXTRA_SUBSTREAM_WORD, FRAME_RUN,
  LARGEST_AC3_BSID, LARGEST_ENHANCED_BSID, MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH, NIBBLE_BITS, NIBBLE_MASK,
  RESERVED_STREAM_TYPE, SMALLEST_ENHANCED_BSID, STREAM_TYPE_BITS, SUBSTREAM_BITS, SUBSTREAMS_AT, TRUEHD_CHECK,
  TRUEHD_FORMAT_SYNCHRONIZATION, TRUEHD_LENGTH_BITS, TRUEHD_SYNCHRONIZATION_OFFSET, TRUEHD_UNIT_HEADER_LENGTH,
  WORD_LENGTH,
};
use crate::constants::tables::AC3_FRAME_WORDS;
use crate::evaluation::Evaluation;
use crate::fields::Fields;
use crate::run::{Shape, Unit, run};
use crate::view::View;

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

/// The AC-3 syncframe at `offset`, of `bsid` 0 to 8, whose length `fscod` and `frmsizecod` give; before they are read,
/// the least syncframe that those read allow, as the fourth review of the proposal asked, which read `0B 77 00 FF`
/// ask for 6 bytes where E-AC-3's frame of 512 and AC-3's least of 128 are both longer.
fn ac3_frame(view: &View, offset: usize) -> Unit {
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
  fields.check(bsid.map(|bsid| bsid <= LARGEST_AC3_BSID));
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

/// AC-3: a run of syncframes whose `bsid` is at most 8.
pub fn ac3(view: &View) -> Evaluation {
  let shape = Shape::new(FRAME_RUN, smallest_ac3(), AC3_HEADER_LENGTH);
  run(view, 0, &shape, |view, offset, _| ac3_frame(view, offset))
}

/// E-AC-3: a run of syncframes of either syntax that holds at least one of E-AC-3, whose `bsid` is 11 to 16, since an
/// E-AC-3 stream may carry its independent substream as AC-3.
pub fn enhanced_ac3(view: &View) -> Evaluation {
  let shape = Shape::new(FRAME_RUN, AC3_HEADER_LENGTH, AC3_HEADER_LENGTH).requiring();
  run(view, 0, &shape, |view, offset, index| {
    let enhanced = enhanced_frame(view, offset);
    match enhanced {
      Unit::Valid(_) => shape.hold(index),
      Unit::Invalid => shape.other(index),
      Unit::Short { .. } => {}
    }
    Unit::either(enhanced, ac3_frame(view, offset))
  })
}

/// Whether the 32 bits at bit offset 32 of an access unit are `format_sync`, as far as the bytes read hold them: a
/// major sync, a minor sync, or not known yet (section 3.1).
fn major_synchronization(view: &View, offset: usize) -> Option<bool> {
  let read = view.available(
    offset.saturating_add(TRUEHD_SYNCHRONIZATION_OFFSET),
    TRUEHD_FORMAT_SYNCHRONIZATION.len(),
  );
  if read.len() == TRUEHD_FORMAT_SYNCHRONIZATION.len() {
    Some(read == TRUEHD_FORMAT_SYNCHRONIZATION)
  } else if TRUEHD_FORMAT_SYNCHRONIZATION.starts_with(read) {
    None
  } else {
    Some(false)
  }
}

/// The length of `major_sync_info()` and its `substreams` (sections 3.3 and 4.2): 28 bytes, and with an extra channel
/// meaning, `extra_channel_meaning_length` + 1 words more; none where the bytes read end first.
fn major_synchronization_information(view: &View, offset: usize) -> Option<(usize, u32)> {
  let start = offset.saturating_add(TRUEHD_SYNCHRONIZATION_OFFSET);
  let information = view.available(start, MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH);
  if information.len() < MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH {
    return None;
  }
  let substreams = u32::from(information.get(SUBSTREAMS_AT)?.checked_shr(NIBBLE_BITS)?);
  let extra = information.get(CHANNEL_MEANING_EXTRA_FLAG_AT)? & CHANNEL_MEANING_EXTRA_FLAG != 0;
  let words = if extra {
    usize::from(
      information
        .get(CHANNEL_MEANING_EXTRA_LENGTH_AT)?
        .checked_shr(NIBBLE_BITS)?,
    )
    .checked_add(1)?
  } else {
    0
  };
  Some((
    MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH.checked_add(words.checked_mul(WORD_LENGTH)?)?,
    substreams,
  ))
}

/// The TrueHD access unit at `offset`, a major sync where `major` requires one, read with the `substreams` of the last
/// major sync: its MLP sync, whose nibbles give 0xF combined by exclusive or over every item that a minor sync has, the
/// substream directory included and `major_sync_info()` left out (section 4.1), and its `access_unit_length` words,
/// which hold the MLP sync. Gives the substreams of its own major sync, once its information is read, though the unit
/// is not whole yet.
fn access_unit(view: &View, offset: usize, major: bool, substreams: Option<u32>) -> (Unit, Option<u32>) {
  // The `access_unit_length` read fixes the least unit, the bits lacked taken as zeros; a length read whole that cannot
  // hold the MLP sync that the unit needs rules it out at once (the review of the proposal, which read a unit that
  // declared 128 bytes ask for 34).
  let mut declared = Fields::at(view, offset, TRUEHD_UNIT_HEADER_LENGTH);
  declared.skip(NIBBLE_BITS);
  let words = declared.partial(TRUEHD_LENGTH_BITS);
  let cut = |needs: usize| {
    let fewest = u32::try_from(needs.div_ceil(WORD_LENGTH)).unwrap_or(u32::MAX);
    words.least(fewest).map_or(Unit::Invalid, |words| {
      let least = usize::try_from(words).map_or(usize::MAX, |words| words.saturating_mul(WORD_LENGTH));
      Unit::short_of(needs, least)
    })
  };
  let (directory_at, count, own) = match major_synchronization(view, offset) {
    Some(false) if major => return (Unit::Invalid, None),
    Some(false) => match substreams {
      Some(count) => (TRUEHD_UNIT_HEADER_LENGTH, count, None),
      None => return (Unit::Invalid, None),
    },
    Some(true) => {
      let Some((length, count)) = major_synchronization_information(view, offset) else {
        let needed = TRUEHD_UNIT_HEADER_LENGTH.saturating_add(MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH);
        return (cut(needed.saturating_add(DIRECTORY_ENTRY_LENGTH)), None);
      };
      (TRUEHD_UNIT_HEADER_LENGTH.saturating_add(length), count, Some(count))
    }
    // The bytes read cannot tell a major sync yet: a minor sync of the known substreams, which the byte after them
    // can show, or the major sync's information where the unit must carry one.
    None => {
      let major_needs = TRUEHD_UNIT_HEADER_LENGTH.saturating_add(MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH);
      let minor_needs = substreams.filter(|_| !major).map(|count| {
        let directory = usize::try_from(count)
          .unwrap_or_default()
          .saturating_mul(DIRECTORY_ENTRY_LENGTH);
        TRUEHD_UNIT_HEADER_LENGTH.saturating_add(directory)
      });
      return (
        cut(minor_needs.map_or(major_needs, |minor| minor.min(major_needs))),
        None,
      );
    }
  };
  // Bytes 4 to 8 were read to tell a major sync from a minor one, so the four bytes of the header were too.
  let header = view.available(offset, TRUEHD_UNIT_HEADER_LENGTH);
  let mut combined = nibbles(header);
  let mut at = offset.saturating_add(directory_at);
  for _ in 0..count {
    let extra = view
      .available(at, 1)
      .first()
      .is_some_and(|first| first & EXTRA_SUBSTREAM_WORD != 0);
    let length = if extra {
      DIRECTORY_ENTRY_LENGTH.saturating_add(DIRECTORY_ENTRY_LENGTH)
    } else {
      DIRECTORY_ENTRY_LENGTH
    };
    let item = view.available(at, length);
    if item.len() < length {
      let entries = usize::try_from(count)
        .unwrap_or_default()
        .saturating_mul(DIRECTORY_ENTRY_LENGTH);
      let through = at.saturating_sub(offset).saturating_add(length);
      return (cut(directory_at.saturating_add(entries).max(through)), own);
    }
    combined ^= nibbles(item);
    at = at.saturating_add(length);
  }
  let mut fields = Fields::new(header);
  fields.skip(NIBBLE_BITS);
  let length = fields
    .read(TRUEHD_LENGTH_BITS)
    .and_then(|words| usize::try_from(words).ok()?.checked_mul(WORD_LENGTH));
  let synchronization = at.saturating_sub(offset);
  match length {
    Some(length) if combined == TRUEHD_CHECK && length >= synchronization => (Unit::Valid(length), own),
    _ => (Unit::Invalid, None),
  }
}

/// The nibbles of `bytes` combined by exclusive or.
fn nibbles(bytes: &[u8]) -> u32 {
  bytes.iter().fold(0_u32, |combined, byte| {
    combined ^ u32::from(byte.checked_shr(NIBBLE_BITS).unwrap_or_default()) ^ u32::from(byte & NIBBLE_MASK)
  })
}

/// TrueHD: a run of access units, the first of which carries a major sync, interleaved with AC-3 syncframes, holding
/// at least one access unit. Once a major sync's information is read, its substream count fixes the least later
/// access unit, its header and substream directory, and the bytes that count the run's last unit, that directory or an
/// AC-3 syncframe's header, as the fourth review of the proposal asked, which read 33 bytes of a unit of 128 with one
/// substream ask for 136 under a limit where 140 is the least.
pub fn truehd(view: &View) -> Evaluation {
  let shape = Shape::new(FRAME_RUN, TRUEHD_UNIT_HEADER_LENGTH, TRUEHD_UNIT_HEADER_LENGTH).requiring();
  let mut substreams: Option<u32> = None;
  let mut units = 0_usize;
  run(view, 0, &shape, |view, offset, index| {
    let ac3 = ac3_frame(view, offset);
    if matches!(ac3, Unit::Valid(_)) {
      return ac3;
    }
    let (unit, own) = access_unit(view, offset, units == 0, substreams);
    if unit == Unit::Invalid {
      shape.other(index);
    }
    if let Some(count) = own.or(substreams) {
      let directory = usize::try_from(count)
        .unwrap_or_default()
        .saturating_mul(DIRECTORY_ENTRY_LENGTH);
      let least = TRUEHD_UNIT_HEADER_LENGTH.saturating_add(directory);
      shape.narrow(least);
      shape.narrow_last(least.min(AC3_HEADER_LENGTH));
    }
    if matches!(unit, Unit::Valid(_)) {
      shape.hold(index);
      units = units.saturating_add(1);
      substreams = own.or(substreams);
    }
    Unit::either(ac3, unit)
  })
}
