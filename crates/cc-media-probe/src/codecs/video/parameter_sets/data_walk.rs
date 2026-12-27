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

//! ITU-T H.264, section 7.4.1 and Annex B, ITU-T H.265, section 7.4.2 and Annex B, and ITU-T H.266, section 7.4.2 and
//! Annex B, which write it alike: the walk over the NAL units of a stream's own data, a start-code byte stream or a sample's length-prefixed units, to its
//! first coded slice, as far as the codecs share it (plan Phase 4, tasks 8 and 9; R36). In a byte stream each unit
//! follows a start code prefix, `0x000001`, and ends before the next byte-aligned `0x000000` or `0x000001`, or at the
//! end of its packet or stream, less the zero bytes after it, and only zero bytes follow it before the next start code;
//! no unit holds `0x000002`, nor `0x000003` before a byte above `0x03`. A parameter set is held from its payload's
//! first byte until its end shows, its scan kept between calls so that no byte is examined twice, nor counted against a
//! later call's allowance, then read; one within which a byte sequence that no unit holds shows keeps the fields before
//! it and is malformed there, as soon as the scan meets it. The first coded slice's payload is read as it is scanned,
//! each byte once, until its header's first fields hold. The end of the data within a parameter set cuts it, in a
//! packet as in a stream, and the set keeps the fields that its bytes hold, since running out of bytes is never
//! malformed; zero bytes before that end may be the unit's, which then goes on, or follow a unit that ended before
//! them, so that the unit is malformed only where it is both ways, keeping then what it holds where it ended before
//! them. A set held where the work allowance cut a call, or in the last call that the stream's end gives, whose bytes,
//! read as the end of the data there would read them, show it malformed or damaging, is malformed, so that no limit
//! hides what they establish, while a wait for more bytes judges nothing (plan section 7.4, "Malformed" and "Bound on
//! repeated work"; the reviews of revisions 216, 223, 224, 230 to 232, 236, 237 and 239 of plan Phase 4, task 8). The
//! unit after the end of a bitstream, H.264's end of stream, is the first of another: nothing of the bitstream before
//! it but the findings of its units counts any more, its sets among them, which no picture of another activates (ITU-T
//! H.264, section 7.4.2.6; ITU-T H.265, section 7.4.3.7; the review of revision 262 of task 9), and the walk reads the
//! new one from its first unit on, so that its own sets are every candidate, whatever unit leads it (the review of
//! revision 263).

use super::constants::{
  EMULATION_PREVENTION, FORBIDDEN_AFTER_ZEROS, LARGEST_ESCAPED_BYTE, PREFIX_ONE, PREFIX_ZEROS, UNIT_END_ZEROS,
};
use super::rbsp::{Ending, Halt};
use super::record::UnitWalk;
use crate::codecs::reading::{Fields, Record, Stop};
use crate::utilities::ByteReader;

/// Where the scan of a byte stream is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ByteStream {
  /// The zero bytes just scanned: while holding a unit, at most the two of a start code prefix, and while searching, at
  /// most the three of `0x000000`, which ends a unit.
  pub(crate) zeros: u8,
  /// Whether the last bytes scanned are `0x000003`, after which a byte above `0x03` is malformed.
  escaped: bool,
  /// Whether the walk met the stream's first start code.
  started: bool,
  /// While holding a unit, the bytes of its payload through the last byte other than 0 scanned so far.
  unit_end: usize,
}

impl ByteStream {
  /// Whether no NAL unit, nor the zero bytes after one, hold `byte` after the bytes scanned: 0x000002, 0x000003 before
  /// a byte above 0x03, and after 0x000000, which ends a unit, another byte than a zero byte before the next start
  /// code.
  fn forbids(self, byte: u8) -> bool {
    (self.zeros >= PREFIX_ZEROS && byte == FORBIDDEN_AFTER_ZEROS)
      || (self.zeros >= UNIT_END_ZEROS && byte != 0)
      || (self.escaped && byte > LARGEST_ESCAPED_BYTE)
  }

  /// Scans `byte`, counting at most `most` zero bytes.
  fn scan(&mut self, byte: u8, most: u8) {
    self.escaped = self.zeros >= PREFIX_ZEROS && byte == EMULATION_PREVENTION;
    self.zeros = if byte == 0 {
      self.zeros.saturating_add(1).min(most)
    } else {
      0
    };
  }

  /// The same place of the stream at the start of a unit, or after one with `zeros` zero bytes scanned.
  fn at_unit(self, zeros: u8) -> Self {
    Self {
      zeros,
      started: self.started,
      ..Self::default()
    }
  }
}

/// What a byte stream's walk established of the bytes before its own (`api.md` section 11.5; the reviews of revisions
/// 227, 230 and 232 of plan Phase 4, task 8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Beginning {
  /// Whether the walk began after parameter sets that it could not read, so that its own need not be every candidate of
  /// the first picture: the stream's first start code follows other bytes than zero bytes, or its first unit is one
  /// that the specification places after another, of its access unit or its sequence parameter set, which came before
  /// the walk's bytes.
  pub(crate) within: bool,
  /// Whether the walk met a unit other than those that follow the first VCL NAL unit of their access unit's picture, so
  /// that the unit that a later one follows lies within the walk's bytes, where the stream conforms, and the later one
  /// shows nothing of the bytes before them.
  pub(crate) anchored: bool,
  /// Which of the stream's bitstreams the walk is in.
  bitstream: Bitstream,
}

/// Which of a stream's bitstreams a walk is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Bitstream {
  /// The first that the stream's bytes hold, which may have begun before them.
  #[default]
  First,
  /// One whose end is the last unit that lies within the stream's data, so that the next unit is the first of another.
  Ended,
  /// One whose first unit followed the end of the one before.
  Later,
}

impl Beginning {
  /// That of a bitstream whose first unit follows the end of the one before.
  pub(crate) fn after_end() -> Self {
    Self {
      within: false,
      anchored: true,
      bitstream: Bitstream::Later,
    }
  }

  /// Whether the walk read the end of the bitstream before its own, and so its own from its first unit on: none of its
  /// units shows that it began after sets that the walk could not read, and its first coded slice is its first
  /// picture's, whether or not a sequence parameter set came before it (the review of revision 263 of plan Phase 4,
  /// task 9).
  pub(crate) fn whole(self) -> bool {
    self.bitstream == Bitstream::Later
  }
}

/// How the holding of a unit ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Held {
  /// The first fields of the first coded slice's header hold, which ends the walk.
  Slice,
  /// The unit ended and was read; a start code prefix followed it at once where the flag says so.
  Read(bool),
  /// The data ended within the unit, which was read as far as its bytes go.
  Cut,
}

/// The walk over a stream's own data, which the walker of a codec keeps the place of.
pub(crate) trait DataWalk: UnitWalk + Fields {
  /// The scan of a byte stream.
  fn stream(&mut self) -> &mut ByteStream;

  /// What the walk established of the bytes before its own.
  fn beginning(&mut self) -> &mut Beginning;

  /// Notes that a stream holds other bytes than zero bytes before its first start code, so that it began within a unit.
  fn begin_within(&mut self);

  /// Forgets what the walk read of a bitstream that ended, all but the findings of its units.
  fn begin_bitstream(&mut self);

  /// Notes a unit that lies within the stream's data, the end of its bitstream where `last` says so: the unit after
  /// one begins another. A stream that holds nothing after such an end keeps what the walk read before it.
  fn stand(&mut self, last: bool) {
    if self.beginning().bitstream == Bitstream::Ended {
      self.begin_bitstream();
    }
    if last {
      self.beginning().bitstream = Bitstream::Ended;
    }
  }

  /// Whether the unit of `header` is a parameter set.
  fn is_set(header: Self::Header) -> bool;

  /// Whether the unit of `header` is a coded slice.
  fn is_slice(header: Self::Header) -> bool;

  /// Reads `payload`, that of a held unit of `header`, whose bytes end as `ending` says, and keeps what it gives.
  fn keep(&mut self, payload: &[u8], header: Self::Header, ending: Ending) -> Result<(), Halt>;

  /// Malformed where what the walk read damages the stream.
  fn undamaged(&self) -> Result<(), Stop>;

  /// Reads `byte`, the next of the first coded slice's payload: whether the first fields of its header hold.
  fn slice_byte(&mut self, byte: u8) -> Result<bool, Stop>;

  /// The fewest bits that the first fields of the slice's header not read take, with the bit of 1 that follows them.
  fn slice_fewest(&self) -> u64;

  /// Reads `byte` of a unit of another kind that the walk holds, after `zeros` zero bytes, as it is scanned.
  fn held_byte(&mut self, _header: Self::Header, _zeros: u8, _byte: u8) -> Result<(), Stop> {
    Ok(())
  }

  /// Reads `byte`, other than 0, of a unit that a byte stream's walk passes over, after `zeros` zero bytes, which it
  /// shows to be the unit's.
  fn passed_byte(&mut self, _zeros: u8, _byte: u8) {}

  /// Notes the end of a unit that a byte stream's walk passed over, where it has not been noted yet.
  fn passed_end(&mut self) {}

  /// Notes that the unit that a byte stream's walk passes over, or the zero bytes after it, hold a byte that neither
  /// can (`ByteStream::forbids`), which is malformed but where the header does not need the unit.
  fn passed_fault(&mut self) -> Result<(), Stop> {
    Err(Stop::Malformed)
  }

  /// Returns to `before`, a copy of this state from before a reading that is not to stand, whose sets the room outside
  /// the state still holds.
  fn rewind(&mut self, mut before: Self) {
    self.hand_over(&mut before);
    *self = before;
  }

  /// The search for the next start code prefix, passing over what comes before it, the rest of a unit and the zero
  /// bytes after it, held to their rules once the walk met its first start code, since a stream may begin anywhere:
  /// whether the prefix came, after which the walk is.
  fn search(&mut self, record: &mut Record<'_>) -> Result<bool, Stop> {
    let packet = !record.is_stream();
    loop {
      let Ok(byte) = record.reader.byte() else {
        return Ok(false);
      };
      let mut place = *self.stream();
      if place.zeros >= PREFIX_ZEROS && byte == PREFIX_ONE {
        self.passed_end();
        place = place.at_unit(0);
        place.started = true;
        *self.stream() = place;
        *self.place().resume = record.resume_offset();
        return Ok(true);
      }
      if !place.started && byte != 0 {
        // leading_zero_8bits alone may come before a packet's first start code (section B.1.1); a stream that holds
        // other bytes first began within a unit.
        self.begin_within();
        if packet {
          return Err(Stop::Malformed);
        }
      } else if place.started && place.forbids(byte) {
        self.passed_fault()?;
      } else if byte != 0 {
        self.passed_byte(place.zeros, byte);
      }
      place.scan(byte, UNIT_END_ZEROS);
      if place.zeros >= UNIT_END_ZEROS {
        self.passed_end();
      }
      *self.stream() = place;
    }
  }

  /// The end of the bytes that a call was given before the walk found what it seeks: a wait for more, or, at the end of
  /// the packet or the stream, a wait for bytes that cannot come where the walk established fields, which the end keeps
  /// as it keeps a set that it cut, and no header otherwise (the review of revision 216 of plan Phase 4, task 8).
  fn exhausted(&mut self, record: &Record<'_>) -> Result<(), Stop> {
    *self.place().resume = record.resume_offset();
    if record.has_more()? {
      return Err(Stop::Resume(None));
    }
    let position = record.position();
    if record.is_stream() {
      // A stream's end states no total: no byte comes after it.
      if self.has_fields() {
        Err(Stop::Resume(None))
      } else {
        Err(Stop::Absent)
      }
    } else if position == 0 || self.has_fields() {
      // An empty packet holds no unit to read, as an empty packet of another codec holds no field. The wait saves what
      // the walk established, as every wait of the walk does, so that no later call reads a set again (the review of
      // revision 242 of plan Phase 4, task 8).
      Err(Stop::Resume(Some(position.saturating_add(1))))
    } else {
      Err(Stop::Absent)
    }
  }

  /// Starts holding the unit of `header`, whose header a byte stream's walk read, from its payload's first byte.
  fn start_holding(&mut self, record: &Record<'_>, header: Self::Header) {
    let place = self.stream().at_unit(0);
    *self.stream() = place;
    let place = self.place();
    (*place.remaining, *place.judged, *place.resume) = (0, Some(header), record.resume_offset());
  }

  /// Leaves a held unit with `zeros` zero bytes scanned after it, keeping no place of its scan, so that what the walk
  /// established is the same whatever the deliveries were.
  fn leave_held(&mut self, zeros: u8) {
    let place = self.stream().at_unit(zeros);
    *self.stream() = place;
    let place = self.place();
    (*place.remaining, *place.judged) = (0, None);
  }

  /// Holds the unit of `header` from its payload's first byte, scanned for its end from where the last call stopped,
  /// and reads it once its end shows; the first slice's payload is read as it is scanned, and is malformed where its
  /// end shows before the first fields of its header hold (the review of revision 223 of plan Phase 4, task 8).
  fn hold(&mut self, record: &mut Record<'_>, header: Self::Header) -> Result<Held, Stop> {
    let boundary = record.reader.clone();
    let start = record.position();
    let scanned = *self.place().remaining;
    record.skip(scanned)?;
    while let Ok(byte) = record.reader.byte() {
      let mut place = *self.stream();
      // 0x000000 or 0x000001 ends the unit (section B.2), and no unit holds 0x000002, nor 0x000003 before a byte above
      // 0x03, either of which leaves the set malformed after the fields that its bytes before it hold.
      let ends = place.zeros >= PREFIX_ZEROS && byte < FORBIDDEN_AFTER_ZEROS;
      if ends || place.forbids(byte) {
        if Self::is_slice(header) {
          // The unit ended before the first fields of its header held: its stop bit is within them.
          return Err(Stop::Malformed);
        }
        let ending = if ends { Ending::Whole } else { Ending::Spoiled };
        let payload = boundary.clone().take(place.unit_end).map_err(Stop::from)?;
        self.keep(payload, header, ending).map_err(|_| Stop::Malformed)?;
        self.undamaged()?;
        let prefix = byte == PREFIX_ONE;
        self.leave_held(if prefix { 0 } else { UNIT_END_ZEROS });
        *self.place().resume = record.resume_offset();
        return Ok(Held::Read(prefix));
      }
      let before = place.zeros;
      place.scan(byte, PREFIX_ZEROS);
      if byte != 0 {
        place.unit_end = record.position().saturating_sub(start);
      }
      *self.stream() = place;
      if !Self::is_slice(header) {
        self.held_byte(header, before, byte)?;
      } else if self.slice_byte(byte)? {
        return Ok(Held::Slice);
      }
    }
    // The scan's place, the same whatever the deliveries were.
    *self.place().remaining = record.position().saturating_sub(start);
    if record.has_more().unwrap_or(true) {
      // A call that the work allowance cut, or the last call that the stream's end gives, judges the bytes held as the
      // end of the data there would (`judge_held`).
      if record.is_limited() {
        self.judge_held(&boundary, header)?;
      }
      // The end has not shown: the next call scans on from here, the bytes scanned held unexamined.
      let total = record.position().saturating_add(1);
      return Err(record.wait_after_skip(boundary, scanned, total));
    }
    // The end of the data may have cut the unit, as it would cut a stream at the same byte: a set whose bytes end
    // within a field keeps the fields before it, and the walk ends as at the end of any other unit.
    if !Self::is_slice(header) {
      self.keep_cut(&boundary, header)?;
      self.undamaged()?;
    }
    self.leave_held(0);
    Ok(Held::Cut)
  }

  /// Judges, in a call that the work allowance cut, or in the last call that a limit or another end gives before it
  /// ends the stream, the bytes of a parameter set held from `boundary` as the end of the data there would judge them:
  /// where that end would find the set malformed, whose syntax the bytes held already contradict, or the stream
  /// damaged, the walk is malformed, keeping what that end keeps, so that no limit hides what those bytes establish
  /// (plan section 7.4, "Malformed"; the reviews of revisions 235 to 239 of plan Phase 4, task 8). A wait for more
  /// bytes judges nothing, so that the walk reads the set whole once its end comes, however the bytes came.
  fn judge_held(&mut self, boundary: &ByteReader<'_>, header: Self::Header) -> Result<(), Stop> {
    if !Self::is_set(header) {
      return Ok(());
    }
    let before = self.clone();
    let kept = self.keep_cut(boundary, header);
    if kept.is_ok() && self.undamaged().is_ok() {
      self.rewind(before);
      return Ok(());
    }
    kept.and(Err(Stop::Malformed))
  }

  /// Keeps the unit of `header` held from `boundary` that the end of the data cut, with the zero bytes scanned after
  /// its last byte other than 0, which may be the unit's, which then goes on past them, or come after a unit that ended
  /// before them (section B.2): where they come, the unit is malformed only where it is both ways, keeping what it
  /// holds where it ended before them, as a unit that three zero bytes end does, and where it is one way, it ended the
  /// other (the reviews of revisions 230 and 231 of plan Phase 4, task 8). The room of the sets holds one of the
  /// readings at a time, so that the one that stands is made last (the review of revision 242).
  fn keep_cut(&mut self, boundary: &ByteReader<'_>, header: Self::Header) -> Result<(), Stop> {
    let place = *self.stream();
    let scanned = *self.place().remaining;
    let unit = boundary.clone().take(place.unit_end).map_err(Stop::from)?;
    let held = boundary.clone().take(scanned).map_err(Stop::from)?;
    let before = self.clone();
    let mut read = |payload, ending| {
      self.rewind(before.clone());
      match self.keep(payload, header, ending) {
        Err(Halt::Malformed) => Err(Stop::Malformed),
        _ => Ok(()),
      }
    };
    if place.zeros > 0 {
      let going = read(held, Ending::Cut);
      let ended = read(unit, Ending::Whole);
      match (going, ended) {
        // It ended before the zero bytes, malformed or not.
        (Err(_), ended) => return ended,
        // It goes on past them.
        (Ok(()), Err(_)) => return read(held, Ending::Cut),
        (Ok(()), Ok(())) => {}
      }
    }
    read(unit, Ending::Cut)
  }

  /// The first coded slice's payload in a sample, read byte by byte from where the last call stopped, each byte once,
  /// until the first fields of its header hold, which ends the walk: a slice that ends first has its stop bit within
  /// them, or before them, and is malformed, as soon as the bytes read show that the bytes that its length leaves
  /// cannot hold the rest of them at their fewest (plan section 7.4, "Malformed"; the reviews of revisions 223 and 224
  /// of plan Phase 4, task 8).
  fn slice_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    while *self.place().remaining > 0 {
      let left = *self.place().remaining;
      let bits = u64::try_from(left)
        .unwrap_or(u64::MAX)
        .saturating_mul(u64::from(u8::BITS));
      if self.slice_fewest() > bits {
        return Err(Stop::Malformed);
      }
      let Ok(byte) = record.reader.byte() else {
        return self.exhausted(record);
      };
      *self.place().remaining = left.saturating_sub(1);
      if self.slice_byte(byte)? {
        return Ok(());
      }
    }
    Err(Stop::Malformed)
  }

  /// Passes over the rest of a sample's unit, malformed where it runs past the sample's known end, and says whether the
  /// call passed any of it.
  fn pass_unit(&mut self, record: &mut Record<'_>) -> Result<bool, Stop> {
    let place = self.place();
    if record.beyond(record.position().saturating_add(*place.remaining)) {
      return Err(Stop::Malformed);
    }
    let passed = record.pass(place.remaining)?;
    *self.place().resume = record.resume_offset();
    Ok(passed)
  }
}
