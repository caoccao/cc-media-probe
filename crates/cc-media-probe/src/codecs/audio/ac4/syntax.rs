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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.5 to E.7, and ETSI TS 103 190-1 V1.4.1, annex E section E.4: the
//! decoder specific information that the AC-4 specific box holds to its end, `ac4_dsi_v1()` or TS 103 190-1's
//! `ac4_dsi()` of version 0. Its header ends at a byte, and each presentation starts at one: in `ac4_dsi_v1()`, after
//! its `presentation_version` and `pres_bytes`, which bound its fields and the skip area after them; in `ac4_dsi()`,
//! after the presentation before it, which ends at a byte. A later `ac4_dsi_version` makes a decoder skip the rest of
//! the box (table E.6), a version that this version does not read. Each field that states more bytes makes them due
//! where it is read (`due.rs`), and a packet whose known length the fields read let the box take no longer, or that
//! holds more bytes than the most that they let it take, is malformed there (`reach.rs`, `most.rs`).

use super::super::bits::Bits;
use super::super::due::Due;
use super::super::record::{Record, Stop};
use super::constants::{
  ADDITIONAL_PRESENTATION_BYTES_BITS, EXTENDED_PRESENTATION_BYTES, LATEST_PRESENTATION_VERSION,
  PART_ONE_PRESENTATION_BITS, PRESENTATION_BYTES_BITS, PRESENTATION_HEAD_BITS, PRESENTATION_HEAD_BYTES,
  PRESENTATION_VERSION_BITS, PROGRAM_IDENTIFIER_DUE_BITS,
};
use super::most;
use super::reach::{Held, Lengths, Program, lead_bits};
use super::sink::{Kind, Sink};
use crate::details::ac4::Ac4Values;
use crate::details::ac4::constants::{
  BIT_RATE_BITS, BIT_RATE_INFORMATION_BITS, BIT_RATE_MODE_BITS, BITSTREAM_VERSION_BITS, DSI_VERSION_BITS,
  FRAME_RATE_INDEX_BITS, LATEST_DSI_VERSION, LEAST_PRESENTATION_BYTES, PRESENTATION_COUNT_BITS,
  PROGRAM_IDENTIFIER_AFTER, PROGRAM_UNIQUE_IDENTIFIER_BITS, PROGRAM_UNIQUE_IDENTIFIER_LENGTH,
  SHORT_PROGRAM_IDENTIFIER_BITS,
};
use crate::details::ac4::least::largest;
use crate::utilities::{BitRemainder, widen};

/// The decoder specific information, from the box's first byte after its header. Its last presentation must end the
/// box: reach its known end and the bytes that it holds (plan section 7.4; the fifth review of plan Phase 4, task 5,
/// part 5c). A packet whose known length the fields read let the box take no longer, or that holds more bytes than the
/// most that they let it take, is malformed at the field that shows it: `ac4_dsi_version`, `bitstream_version`,
/// `n_presentations` and the program identifier's flags, then each presentation's size in `ac4_dsi_v1()`, and each
/// field of a presentation of TS 103 190-1's `ac4_dsi()` that takes fewer bits than its largest, whose end the box's end
/// may cut (the reviews of plan Phase 4, task 5, part 5d).
pub(super) fn information(record: &mut Record<'_>, sink: &mut impl Sink) -> Result<(), Stop> {
  let mut version = 0;
  let mut count = 0;
  let held = Held::of(record);
  record.bits(BitRemainder::default(), |bits| {
    let header = sink.header();
    version = bits.read(DSI_VERSION_BITS)?; // ac4_dsi_version
    header.dsi_version = Some(version);
    if version > LATEST_DSI_VERSION {
      return Err(Stop::Version);
    }
    // The header's lengths that the fields read leave, and those of each presentation of the version.
    let part_one = version == 0;
    let lead = u64::from(lead_bits().div_ceil(u8::BITS));
    let lengths = |program: Program| {
      if part_one {
        [Some(lead), None, None, None]
      } else {
        program.lengths()
      }
    };
    let each = if part_one {
      Lengths::part_one()
    } else {
      Lengths::presentation(0)
    };
    let none = Lengths::range(0, 0);
    let any = 0..=largest(PRESENTATION_COUNT_BITS);
    // Before `n_presentations`, a known end that cuts it contradicts none of these fields.
    let before = held.before(lead);
    let mut program = Program::default();
    before.settle(&lengths(program), none, any.clone(), each)?;
    let bitstream: u8 = bits.read(BITSTREAM_VERSION_BITS)?; // bitstream_version
    header.bitstream_version = Some(bitstream);
    let flagged = bitstream > PROGRAM_IDENTIFIER_AFTER;
    program.read = Some(flagged);
    before.settle(&lengths(program), none, any, each)?;
    header.sampling_frequency_index = Some(bits.read(1)?); // fs_index
    header.frame_rate_index = Some(bits.read(FRAME_RATE_INDEX_BITS)?); // frame_rate_index
    count = bits.read(PRESENTATION_COUNT_BITS)?; // n_presentations
    header.presentation_count = Some(count);
    // The count makes each presentation's fewest bits due, after the rest of the header.
    let (rest, fewest) = if part_one {
      (0, PART_ONE_PRESENTATION_BITS)
    } else {
      (
        BIT_RATE_INFORMATION_BITS.saturating_add(u32::from(flagged)),
        PRESENTATION_HEAD_BITS,
      )
    };
    let least = rest.saturating_add(fewest.saturating_mul(u32::from(count)));
    let mut due = Due::new(bits.position(), least, bits.known_end())?;
    let counted = u32::from(count)..=u32::from(count);
    let settle = |program: Program| held.settle(&lengths(program), none, counted.clone(), each);
    settle(program)?;
    if part_one {
      return Ok(());
    }
    let unique = flagged && self::program(bits, header, &mut due, settle)?;
    if unique {
      let mut identifier = [0; PROGRAM_UNIQUE_IDENTIFIER_LENGTH];
      for byte in &mut identifier {
        *byte = bits.read(u8::BITS)?; // program_uuid
      }
      header.program_unique_identifier = Some(identifier);
    }
    header.bit_rate_mode = Some(bits.read(BIT_RATE_MODE_BITS)?); // bit_rate_mode
    header.bit_rate = Some(bits.read(BIT_RATE_BITS)?); // bit_rate
    header.bit_rate_precision = Some(bits.read(BIT_RATE_BITS)?); // bit_rate_precision
    // byte_align: the bits left of the last byte read are passed over with it.
    Ok(())
  })?;
  let each = widen(most::part_one_bytes());
  for index in 0..count {
    // The presentations after this one, whose fewest bits are due after it, and whose most bytes a packet may hold.
    let later = u32::from(count.saturating_sub(index).saturating_sub(1));
    sink.begin(Kind::Presentation)?;
    if version == 0 {
      // The bits that a packet holds for this presentation, past the most of those after it.
      let held = record.packet_least().map_or(0, |least| {
        widen(least)
          .saturating_sub(each.saturating_mul(u64::from(later)))
          .saturating_mul(u64::from(u8::BITS))
      });
      record.bits(BitRemainder::default(), |bits| {
        super::presentation::version_zero(bits, sink, Some(held))
      })?;
    } else {
      presentation(record, sink, later)?;
    }
    sink.end(Kind::Presentation);
  }
  Ok(())
}

/// The fewest bytes of the fields of a presentation of `version`: none for a later version than this version reads.
fn least(version: u8) -> u32 {
  if version <= LATEST_PRESENTATION_VERSION {
    LEAST_PRESENTATION_BYTES
  } else {
    0
  }
}

/// `presentation_version`, which makes the fewest bytes of the fields that it reads due after `pres_bytes`, with the
/// heads of the presentations `later` (the review of plan Phase 4, task 5, part 5d). A stream whose end is still unknown
/// waits for those bytes before `pres_bytes`, which could contradict the version where its end could not yet, so that
/// every delivery stops where the stream read whole does (plan section 7.4).
fn version(record: &mut Record<'_>, sink: &mut impl Sink, later: u32) -> Result<u8, Stop> {
  let mut version = 0;
  record.bits(BitRemainder::default(), |bits| {
    let heads = PRESENTATION_HEAD_BITS.saturating_mul(later.saturating_add(1));
    let mut due = Due::new(bits.position(), heads, bits.known_end())?;
    version = bits.read(PRESENTATION_VERSION_BITS)?; // presentation_version
    sink.presentation().version = Some(version);
    due.promise(least(version).saturating_mul(u8::BITS))
  })?;
  let heads = PRESENTATION_HEAD_BYTES.saturating_mul(usize::try_from(later).unwrap_or(usize::MAX));
  let fields = usize::try_from(least(version)).unwrap_or(usize::MAX);
  record.hold(
    record
      .position()
      .saturating_add(1)
      .saturating_add(fields)
      .saturating_add(heads),
  )?;
  Ok(version)
}

/// `pres_bytes`, with `add_pres_bytes` where it is 255, which make the presentation's bytes due with the heads of the
/// presentations `later`: 255 makes `add_pres_bytes` and 255 bytes due before the size is known, and a size below
/// `least`, the fewest bytes of the fields that its version reads, is malformed and not kept, as where the end shows
/// those bytes past it at the version (the review of plan Phase 4, task 5, part 5d).
fn size(record: &mut Record<'_>, sink: &mut impl Sink, later: u32, least: u32) -> Result<usize, Stop> {
  let mut size = 0;
  record.bits(BitRemainder::default(), |bits| {
    let values = sink.presentation();
    let heads = PRESENTATION_HEAD_BITS.saturating_mul(later);
    let lead = PRESENTATION_BYTES_BITS.saturating_add(heads);
    let mut due = Due::new(bits.position(), lead, bits.known_end())?;
    let bytes: u32 = bits.read(PRESENTATION_BYTES_BITS)?; // pres_bytes
    size = bytes;
    let mut stated = bytes.saturating_mul(u8::BITS);
    if bytes == EXTENDED_PRESENTATION_BYTES {
      stated = stated.saturating_add(ADDITIONAL_PRESENTATION_BYTES_BITS);
    } else if bytes < least {
      return Err(Stop::Malformed);
    } else {
      values.size = Some(size);
    }
    due.promise(stated)?;
    if bytes == EXTENDED_PRESENTATION_BYTES {
      let additional: u32 = bits.read(ADDITIONAL_PRESENTATION_BYTES_BITS)?; // add_pres_bytes
      size = bytes.saturating_add(additional);
      values.size = Some(size);
      due.promise(additional.saturating_mul(u8::BITS))?;
    }
    Ok(())
  })?;
  Ok(usize::try_from(size).unwrap_or(usize::MAX))
}

/// `b_program_id`, with `short_program_id` and `b_uuid` where it is set, which make due the fields that they state,
/// into `header`, each flag held to the lengths that it leaves the box by `settle`: whether `program_uuid` follows.
fn program(
  bits: &mut Bits<'_>,
  header: &mut Ac4Values,
  due: &mut Due,
  settle: impl Fn(Program) -> Result<(), Stop>,
) -> Result<bool, Stop> {
  let identified = bits.flag()?; // b_program_id
  header.program_identifier_present = Some(identified);
  let mut program = Program {
    read: Some(true),
    identified: Some(identified),
    unique: None,
  };
  if !identified {
    settle(program)?;
    return Ok(false);
  }
  due.promise(PROGRAM_IDENTIFIER_DUE_BITS)?;
  settle(program)?;
  header.short_program_identifier = Some(bits.read(SHORT_PROGRAM_IDENTIFIER_BITS)?); // short_program_id
  let unique = bits.flag()?; // b_uuid
  header.program_unique_identifier_present = Some(unique);
  if unique {
    due.promise(PROGRAM_UNIQUE_IDENTIFIER_BITS)?;
  }
  program.unique = Some(unique);
  settle(program)?;
  Ok(unique)
}

/// A presentation of `ac4_dsi_v1()`: its version and bytes, then its fields within them, of version 0 or 1, and the
/// skip area after them, read for its syntax alone; a presentation of a later version is a skip area whole. Its bytes
/// and the presentations after it, each of the lengths that it can take, must reach the packet's known length and the
/// bytes that it holds; a stream whose end is still unknown waits for its bytes, so that no field within them is read
/// before its end could judge them.
fn presentation(record: &mut Record<'_>, sink: &mut impl Sink, later: u32) -> Result<(), Stop> {
  let version = version(record, sink, later)?;
  let size = size(record, sink, later, least(version))?;
  let bytes = Lengths::range(widen(size), widen(size));
  Held::of(record).settle(&[Some(0)], bytes, later..=later, Lengths::presentation(0))?;
  let heads = PRESENTATION_HEAD_BYTES.saturating_mul(usize::try_from(later).unwrap_or(usize::MAX));
  let total = record.position().saturating_add(size).saturating_add(heads);
  record.hold(total)?;
  record.bits(BitRemainder::default(), |bits| {
    bits.bound(size)?;
    if version == 0 {
      super::presentation::version_zero(bits, sink, None)?;
    } else if version == LATEST_PRESENTATION_VERSION {
      super::presentation::version_one(bits, sink, size)?;
    }
    let left = u32::try_from(size.saturating_sub(bits.loaded())).unwrap_or(u32::MAX);
    bits.skip(left.saturating_mul(u8::BITS)) // skip_area
  })
}
