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
//! TrueHD access units (the Dolby TrueHD high-level bitstream description, sections 3.1, 3.3, 4.1, 4.2 and 4.5;
//! `docs/design/detection.md` section 6), which may be interleaved with AC-3 syncframes (`uspto-us-8086331`, as the
//! maintainer decided in Phase 1, task 17: each frame read by its own sync word and length), of a `bsid` up to 10,
//! as an AC-3 stream's (`etsi-ts-102366` sections 4.4.1 and 4.4.2; `ietf-draft-cellar-codec` sections 3.4.12 and
//! 3.4.13).

use super::ac3::ac3_frame;
use crate::detect::constants::audio::{
  AC3_HEADER_LENGTH, CHANNEL_MEANING_EXTRA_FLAG, CHANNEL_MEANING_EXTRA_FLAG_AT, CHANNEL_MEANING_EXTRA_LENGTH_AT,
  DIRECTORY_ENTRY_LENGTH, EXTRA_SUBSTREAM_WORD, FRAME_RUN, MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH, NIBBLE_BITS,
  NIBBLE_MASK, SUBSTREAMS_AT, TRUEHD_CHECK, TRUEHD_FORMAT_SYNCHRONIZATION, TRUEHD_LENGTH_BITS,
  TRUEHD_SYNCHRONIZATION_OFFSET, TRUEHD_UNIT_HEADER_LENGTH, WORD_LENGTH,
};
use crate::detect::evaluation::Evaluation;
use crate::detect::fields::Fields;
use crate::detect::run::{Shape, Unit, run};
use crate::detect::view::View;
use crate::utilities::ac3::constants::LARGEST_AC3_BSID;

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

/// What the bytes read of `major_sync_info()` give (sections 3.3 and 4.2).
struct Information {
  /// Its least length: 28 bytes, and with an extra channel meaning, `extra_channel_meaning_length` + 1 words more.
  length: usize,
  /// Its `substreams`, where the bytes read hold it.
  substreams: Option<u32>,
  /// Whether the bytes read hold it whole.
  whole: bool,
}

/// What the bytes read of the `major_sync_info()` of the access unit at `offset` give, each field as soon as they hold
/// it.
fn major_synchronization_information(view: &View, offset: usize) -> Information {
  let start = offset.saturating_add(TRUEHD_SYNCHRONIZATION_OFFSET);
  let information = view.available(start, MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH);
  let high_nibble = |at: usize| information.get(at).and_then(|byte| byte.checked_shr(NIBBLE_BITS));
  let extra = information
    .get(CHANNEL_MEANING_EXTRA_FLAG_AT)
    .is_some_and(|flag| flag & CHANNEL_MEANING_EXTRA_FLAG != 0);
  let words = if extra {
    usize::from(high_nibble(CHANNEL_MEANING_EXTRA_LENGTH_AT).unwrap_or_default()).saturating_add(1)
  } else {
    0
  };
  Information {
    length: MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH.saturating_add(words.saturating_mul(WORD_LENGTH)),
    substreams: high_nibble(SUBSTREAMS_AT).map(u32::from),
    whole: information.len() == MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH,
  }
}

/// The bytes of a substream directory of `count` entries without their extra words.
fn directory_length(count: u32) -> usize {
  let count = usize::try_from(count).unwrap_or_default();
  count.saturating_mul(DIRECTORY_ENTRY_LENGTH)
}

/// The TrueHD access unit at `offset`, a major sync where `major` requires one, read with the `substreams` of the last
/// major sync: its MLP sync, whose nibbles give 0xF combined by exclusive or over every item that a minor sync has, the
/// substream directory included and `major_sync_info()` left out (section 4.1), and its `access_unit_length` words,
/// which hold the MLP sync. Gives the substreams of its own major sync, once their byte is read, though the unit is
/// not whole yet.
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
      let information = major_synchronization_information(view, offset);
      let directory_at = TRUEHD_UNIT_HEADER_LENGTH.saturating_add(information.length);
      match information.substreams {
        Some(count) if information.whole => (directory_at, count, Some(count)),
        // The substream count read fixes the least directory, which the unit's declared length must hold, as the
        // review of the second part of plan Phase 3, task 18, asked, which read 21 bytes of a unit of 34 that
        // declares two substreams ask for 34; a directory not read yet has an entry at least.
        count => {
          let directory = count.map_or(DIRECTORY_ENTRY_LENGTH, directory_length);
          return (cut(directory_at.saturating_add(directory)), count);
        }
      }
    }
    // The bytes read cannot tell a major sync yet: a minor sync of the known substreams, which the byte after them
    // can show, or the major sync's information where the unit must carry one.
    None => {
      let major_needs = TRUEHD_UNIT_HEADER_LENGTH.saturating_add(MAJOR_SYNCHRONIZATION_INFORMATION_LENGTH);
      let minor_needs = substreams
        .filter(|_| !major)
        .map(|count| TRUEHD_UNIT_HEADER_LENGTH.saturating_add(directory_length(count)));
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
  for entry in 0..count {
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
      // The entries after this one follow its end, each of two bytes at least, as the review of the second part of
      // plan Phase 3, task 18, asked, which read a unit of 38 bytes whose first of three entries sets its extra word
      // ask for 38 where the directory ends at 40.
      let after = directory_length(count.saturating_sub(entry).saturating_sub(1));
      let through = at.saturating_sub(offset).saturating_add(length).saturating_add(after);
      return (cut(through), own);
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
/// at least one access unit. Once a major sync's substream count is read, it fixes the least later access unit, its
/// header and substream directory, and the bytes that count the run's last unit, that directory or an AC-3 syncframe's
/// header, as the fourth review of the proposal asked, which read 33 bytes of a unit of 128 with one substream ask for
/// 136 under a limit where 140 is the least; and the review of the task's second part, which read the count's byte,
/// the 21st, before the rest of the major sync's information.
pub(crate) fn truehd(view: &View) -> Evaluation {
  let shape = Shape::new(FRAME_RUN, TRUEHD_UNIT_HEADER_LENGTH, TRUEHD_UNIT_HEADER_LENGTH).requiring();
  let mut substreams: Option<u32> = None;
  let mut units = 0_usize;
  run(view, 0, &shape, |view, offset, index| {
    let ac3 = ac3_frame(view, offset, LARGEST_AC3_BSID);
    if matches!(ac3, Unit::Valid(_)) {
      return ac3;
    }
    let (unit, own) = access_unit(view, offset, units == 0, substreams);
    if unit == Unit::Invalid {
      shape.other(index);
    }
    if let Some(count) = own.or(substreams) {
      let least = TRUEHD_UNIT_HEADER_LENGTH.saturating_add(directory_length(count));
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
