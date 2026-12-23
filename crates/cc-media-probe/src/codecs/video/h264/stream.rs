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

//! ITU-T H.264, Annex B and section 7.4.1: the walk over a byte stream's NAL units to the first coded slice after its
//! first sequence parameter set. Each unit follows a start code prefix, `0x000001`, and ends before the next
//! byte-aligned `0x000000` or `0x000001`, or at the end of its packet or stream, less the zero bytes after it, and only
//! zero bytes follow it before the next start code; no unit holds `0x000002`, nor `0x000003` before a byte above `0x03`
//! (sections 7.4.1, B.1.1 and B.2), the rules of detection's runs too. A parameter set is held until its end shows, its
//! scan kept between calls so that no byte is examined twice, nor counted against a later call's allowance, then read,
//! its own bytes checked as its payload is read; a set within which `0x000002`, or `0x000003` before a byte above
//! `0x03`, shows keeps the fields before it and is malformed there, as soon as the scan meets it. The access unit's
//! first SEI NAL unit is held and read so, for its buffering-period message, its first message scanned as the bytes
//! come, each zero byte once a byte other than 0 shows it the unit's, so that the message is malformed as soon as its
//! bytes show it (the review of revision 230), a zero byte among them, after which the unit is malformed both where the
//! zero bytes are its own and where it ended before them, which then reads them as its own (the reviews of revisions
//! 231 and 232), and the first coded slice after a sequence parameter set, its header kept and its payload read as it
//! is scanned, each byte once, until a bit of 1 follows the first fields of its header, which ends the walk, its sets
//! alone the candidates, so that a link that resolves to nothing among them is malformed (part 8b; `api.md` section
//! 11.5; the review of revision 223), and once the walk read the stream from its start and a sequence parameter set,
//! the buffering-period message's own damages and a set of its identifier with another RBSP after it are malformed as
//! soon as the bytes read show them, before the slice (the review of revision 234), a zero byte that both ways of
//! reading it show them among them; and a parameter set held where the work allowance cut a call, or in the last call
//! that the stream's end gives, at a limit or another end, whose bytes, read as the end of the data there would read
//! them, show it malformed both ways, whatever the activation, or, in such a walk, damaging, is malformed, so that no
//! limit hides what they establish, while a wait for more bytes judges nothing (the review of revision 235; the
//! maintainer's choices at the reviews of revisions 236 and 237; the review of revision 239); a held unit is read from
//! its payload after the header kept, which no call reads again (the review of revision 224).
//! Every other unit is passed over as the search for the next start code examines it, a stream releasing what it
//! passed; an access unit delimiter or the end of a sequence or of the stream after the access unit's first SEI NAL
//! unit is malformed at its header with no unit that may hold its primary coded picture since that SEI NAL unit, and
//! after such a unit since the access unit began, whether or not an SEI NAL unit came before it, any unit that starts
//! an access unit, either end, and after a unit of types 20 to 23, or after a slice of an auxiliary coded picture that
//! follows such a unit, a coded slice, ends the walk at its header where it read a sequence parameter set, any message
//! standing, and a slice data partition B or C after that SEI NAL unit is malformed at its header, as is a sequence
//! parameter set extension that is not the next unit after a sequence parameter set, wherever the walk judged the unit
//! before it (`activation`; the maintainer's choices at the reviews of revisions 234 to 238 and 240), while a
//! delimiter or either end before any such unit and before that SEI NAL unit, or after such a unit in a walk that read
//! no such set yet, or a coded slice passed over, starts another access unit, and units that section 7.4.1.2.3 places
//! after another, a sequence parameter set extension after its set, or after the first VCL NAL unit of the primary
//! coded picture of their access unit, slice data partitions B and C, a slice of an auxiliary coded picture, the ends
//! of a sequence and of the stream, filler data and types 0 and 20 to 31, show where they lead the walk's units that it
//! began within an access unit, after units that it could not read, the first access unit delimiter, parameter set, SEI
//! NAL unit or unit of types 14 to 18 after the latter ending it (the reviews of revisions 231 and 232). A packet, an
//! AVI chunk, holds zero bytes alone before its first start code, and one whose first coded slice comes before any
//! sequence parameter set holds no header, so that a later packet is read; a stream, which a transport or program
//! stream may begin anywhere, passes such slices over and counts them (the maintainer's choice at plan Phase 4, task
//! 8). The end of the data within a parameter set cuts it, in a packet as in a stream, and the set keeps the fields
//! that its bytes hold, since running out of bytes is never malformed; zero bytes before that end may be the unit's,
//! which then goes on, or follow a unit that ended before them, so that the unit is malformed only where it is both
//! ways, keeping then what it holds where it ended before them, and ended the way that is not (the reviews of revisions
//! 230 and 231); an end before the first coded slice keeps the sets read and the slices counted, whether a set or
//! another unit came last, and the next packet's walk starts afresh (the review of revision 216 of plan Phase 4, task
//! 8).

use super::activation::Activation;
use super::constants::{PREFIX_ONE, UNIT_END_ZEROS, UNIT_HEADER_BYTES};
use super::links::MessageScan;
use super::parser::{H264Header, Stage};
use super::slice::SliceFields;
use super::unit::{Kind, UnitHeader, header};
use crate::codecs::reading::{Fields, Record, Stop};
use crate::codecs::video::parameter_sets::constants::{
  EMULATION_PREVENTION, FORBIDDEN_AFTER_ZEROS, LARGEST_ESCAPED_BYTE, PREFIX_ZEROS,
};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};
use crate::details::h264::Chroma;
use crate::utilities::ByteReader;

impl H264Header {
  /// The walk from its place to the first coded slice after a sequence parameter set.
  pub(super) fn stream_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    loop {
      match self.stage {
        Stage::Between => self.search(record)?,
        Stage::Header => self.stream_unit(record)?,
        Stage::Holding => self.hold(record)?,
        _ => return Ok(()),
      }
    }
  }

  /// The search for the next start code prefix, passing over what comes before it: the rest of a unit and the zero
  /// bytes after it, held to their rules once the walk met its first start code, since a stream may begin anywhere.
  fn search(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let packet = !record.is_stream();
    loop {
      let Ok(byte) = record.reader.byte() else {
        return self.exhausted(record);
      };
      if self.zeros >= PREFIX_ZEROS && byte == PREFIX_ONE {
        (self.zeros, self.escaped, self.started, self.stage) = (0, false, true, Stage::Header);
        self.resume = record.resume_offset();
        return Ok(());
      }
      let forbidden = if self.started {
        // No unit holds 0x000002, nor 0x000003 before a byte above 0x03, and after 0x000000, which ends a unit, only
        // trailing_zero_8bits come before the next start code (sections 7.4.1, B.1.1 and B.2).
        (self.zeros >= PREFIX_ZEROS && byte == FORBIDDEN_AFTER_ZEROS)
          || (self.zeros >= UNIT_END_ZEROS && byte != 0)
          || (self.escaped && byte > LARGEST_ESCAPED_BYTE)
      } else {
        // leading_zero_8bits alone may come before a packet's first start code (section B.1.1); a stream that holds
        // other bytes first began within a unit, so that its first access unit may lack its first units, and the
        // stream the sets before them.
        let other = byte != 0;
        self.activation.partial |= other;
        self.beginning.within |= other;
        packet && other
      };
      if forbidden {
        return Err(Stop::Malformed);
      }
      self.escaped = self.zeros >= PREFIX_ZEROS && byte == EMULATION_PREVENTION;
      self.zeros = if byte == 0 {
        self.zeros.saturating_add(1).min(UNIT_END_ZEROS)
      } else {
        0
      };
    }
  }

  /// The end of the bytes that a call was given before the walk found what it seeks: a wait for more, or, at the end
  /// of the packet or the stream, a wait for bytes that cannot come where the walk established fields, the sets read
  /// or the slices counted, which the end keeps as it keeps a set that it cut, and no header otherwise (the review of
  /// revision 216 of plan Phase 4, task 8). The walk of length-prefixed NAL units shares it (R36).
  pub(super) fn exhausted(&mut self, record: &Record<'_>) -> Result<(), Stop> {
    self.resume = record.resume_offset();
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
      // the walk established, as every wait of the walk does, so that no later call reads a set again (`storage`; the
      // review of revision 242 of plan Phase 4, task 8).
      Err(Stop::Resume(Some(position.saturating_add(1))))
    } else {
      Err(Stop::Absent)
    }
  }

  /// The NAL unit header after a start code, which decides whether the unit is held, ends the walk or is passed over.
  fn stream_unit(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let boundary = record.reader.clone();
    let Ok(first) = record.reader.byte() else {
      return self.exhausted(record);
    };
    let unit_header = header(first).map_err(|_| Stop::Malformed)?;
    // Every header examined is judged for its nal_ref_idc, whether or not the walk reads its unit (section 7.4.1).
    self.sets.warnings.header(unit_header);
    self.follow(unit_header)?;
    // After the first VCL NAL unit of the primary coded picture of the access unit that the walk began within, the
    // first unit that starts an access unit after a primary coded picture starts another, which the walk reads from its
    // start (section 7.4.1.2.3; the reviews of revisions 231 and 232 of plan Phase 4, task 8).
    if self.activation.past_picture && unit_header.starts_access_unit() {
      self.activation = Activation::default();
    }
    self.lead(unit_header);
    let sequence_read = self.sequence_read();
    // An access unit delimiter starts another access unit, and the end of a sequence or of the stream ends one, and
    // after a unit that may hold the access unit's picture, so does any unit that starts one, and after a unit of types
    // 20 to 23 a coded slice, which ends that access unit, and the walk where it read a sequence parameter set, or is
    // malformed (`activation`; the maintainer's choices at the reviews of revisions 237 and 238 of plan Phase 4, task
    // 8); a walk that read no such set starts the activation again there.
    if self.activation.pass(unit_header)? {
      if sequence_read {
        return self.finish();
      }
      self.activation = Activation::default();
    }
    let read_message = !self.activation.supplemental_read();
    match unit_header.kind {
      Kind::SequenceParameterSet | Kind::PictureParameterSet => self.start_holding(record, boundary, unit_header),
      Kind::Supplemental if read_message => self.start_holding(record, boundary, unit_header),
      Kind::FirstSlice if sequence_read => {
        self.start_holding(record, boundary, unit_header);
        self.start_slice(unit_header);
      }
      Kind::FirstSlice if !record.is_stream() => return Err(Stop::Absent),
      Kind::FirstSlice => {
        // A slice passed over ends its access unit, whose message is not the first picture's.
        self.slices = self.slices.saturating_add(1);
        (self.activation, self.stage) = (Activation::default(), Stage::Between);
      }
      Kind::Delimiter | Kind::Supplemental | Kind::Other => self.stage = Stage::Between,
    }
    Ok(())
  }

  /// Notes what the unit of `unit_header` shows of the bytes before the walk's: one that section 7.4.1.2.3 places after
  /// another, a sequence parameter set extension right after its set, or another after the first VCL NAL unit of the
  /// primary coded picture of its access unit, which may follow one another, shows where it leads the walk's units that
  /// the walk began after that unit, within an access unit and a sequence whose sets it could not read; after any other
  /// unit, the one that it follows lies within the walk's bytes where the stream conforms, and it shows nothing (the
  /// reviews of revisions 231 and 232 of plan Phase 4, task 8).
  fn lead(&mut self, unit_header: UnitHeader) {
    let picture = unit_header.follows_picture();
    if !self.beginning.anchored && (picture || unit_header.follows_sequence()) {
      (self.beginning.within, self.activation.partial) = (true, true);
      self.activation.past_picture |= picture;
    }
    self.beginning.anchored |= !picture;
  }

  /// Holds the unit of `unit_header` that starts at `boundary`, its header byte, from there, keeping the header, so
  /// that no call reads or judges the byte again (the reviews of revisions 223 and 224 of plan Phase 4, task 8).
  fn start_holding<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    boundary: ByteReader<'bytes>,
    unit_header: UnitHeader,
  ) {
    record.reader = boundary;
    self.resume = record.resume_offset();
    (self.stage, self.remaining, self.zeros, self.unit_end) = (Stage::Holding, 0, 0, 0);
    (self.escaped, self.judged, self.slice) = (false, Some(unit_header), SliceFields::default());
  }

  /// Ends the walk at the first picture, whose slice header named its picture parameter set, or at the delimiter that
  /// ends the access unit of the first SEI NAL unit (`activation`), where the activation does not damage the stream
  /// (`undamaged`).
  fn finish(&mut self) -> Result<(), Stop> {
    self.undamaged()?;
    self.end(Stage::Done);
    Ok(())
  }

  /// Stops the walk where the first picture's activation damages the stream: a byte stream has no configuration record,
  /// so its own sets are every candidate where the walk read the stream from its start, and a link that resolves to
  /// nothing among them, or links that break the rules of activation, make it malformed; one that began within a unit,
  /// or that passed slices over, may lack sets before it, which establish nothing then (`api.md` section 11.5; the
  /// reviews of revisions 227 and 229 of plan Phase 4, task 8). The buffering-period message's own damages, and a set
  /// of its identifier read after it with another RBSP, stand once the walk read every set before the message, whatever
  /// comes after them, as soon as the bytes read show them, whether or not a slice follows (the review of revision
  /// 234).
  fn undamaged(&self) -> Result<(), Stop> {
    if self.damages(&self.activation) {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// Whether `activation` damages the stream beside the walk's sets, as `undamaged` judges it.
  fn damages(&self, activation: &Activation) -> bool {
    let resolution = self.sets.resolution(activation, self.message_sets_read());
    resolution.damage.is_some()
  }

  /// Whether the access unit's first SEI NAL unit, as `scan` read it, whose bytes end as `ending` says, damages the
  /// stream, its message noted as `judge_byte` notes it (the review of revision 235 of plan Phase 4, task 8).
  fn message_damages(&self, scan: &MessageScan, ending: Ending) -> bool {
    scan.message(ending, None).is_ok_and(|message| {
      let mut activation = self.activation;
      activation.note(message, &self.sets);
      self.damages(&activation)
    })
  }

  /// A unit held from its header byte, of the kind kept, scanned for its end from where the last call stopped, and read
  /// once its end shows: a set within which `0x000002`, or `0x000003` before a byte above `0x03`, shows keeps the
  /// fields that its bytes before them hold, and is malformed. The first slice's payload is read as it is scanned, each
  /// byte once, until a bit of 1 follows the first fields of its header, and is malformed where its end shows first
  /// (the review of revision 223 of plan Phase 4, task 8).
  fn hold(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let boundary = record.reader.clone();
    let start = record.position();
    let scanned = self.remaining;
    let unit_header = self.judged.unwrap_or_default();
    let kind = unit_header.kind;
    record.skip(scanned)?;
    let (mut zeros, mut escaped) = (self.zeros, self.escaped);
    while let Ok(byte) = record.reader.byte() {
      let offset = record.position().saturating_sub(start);
      // 0x000000 or 0x000001 ends the unit (section B.2), and no unit holds 0x000002, nor 0x000003 before a byte above
      // 0x03 (section 7.4.1), either of which leaves the set malformed after the fields that its bytes before it hold.
      let ends = zeros >= PREFIX_ZEROS && byte <= FORBIDDEN_AFTER_ZEROS;
      if ends || (escaped && byte > LARGEST_ESCAPED_BYTE) {
        let ending = if ends && byte < FORBIDDEN_AFTER_ZEROS {
          Ending::Whole
        } else {
          Ending::Spoiled
        };
        if kind == Kind::FirstSlice {
          // The unit ended before a bit of 1 after the first fields of its header: its stop bit is within them.
          return Err(Stop::Malformed);
        }
        let unit = boundary.clone().take(self.unit_end).map_err(Stop::from)?;
        self
          .keep(unit, unit_header, ending, Chroma::default())
          .map_err(|_| Stop::Malformed)?;
        self.undamaged()?;
        let (zeros, stage) = if byte == PREFIX_ONE {
          (0, Stage::Header)
        } else {
          (UNIT_END_ZEROS, Stage::Between)
        };
        self.leave_unit(zeros, stage);
        self.resume = record.resume_offset();
        return Ok(());
      }
      escaped = zeros >= PREFIX_ZEROS && byte == EMULATION_PREVENTION;
      let before = zeros;
      if byte == 0 {
        zeros = zeros.saturating_add(1).min(PREFIX_ZEROS);
      } else {
        zeros = 0;
        self.unit_end = offset;
      }
      // The slice's payload, read as it is scanned: the zero bytes that may end the unit can give no bit of 1.
      if kind == Kind::FirstSlice && offset > UNIT_HEADER_BYTES && self.slice_byte(byte)?.is_some() {
        return self.finish();
      }
      // The message's bytes, scanned as they come, the zero bytes before a byte other than 0, which shows them the
      // unit's, and a zero byte, after which the unit is malformed where the zero bytes are its own and where it ended
      // before them, is malformed at once, the zero bytes read as its own then, as a known length would show them, so
      // that the fields that they complete stand with their warnings (the reviews of revisions 230 to 232 of plan
      // Phase 4, task 8).
      if kind == Kind::Supplemental && offset > UNIT_HEADER_BYTES {
        if byte != 0 {
          self.scan_message(std::iter::repeat_n(0, usize::from(before)).chain([byte]))?;
        } else if self.malformed_both_ways(zeros) {
          return self
            .scan_message(std::iter::repeat_n(0, usize::from(zeros)))
            .and(Err(Stop::Malformed));
        }
      }
    }
    // The scan's place, the same whatever the deliveries were.
    (self.remaining, self.zeros, self.escaped) = (record.position().saturating_sub(start), zeros, escaped);
    if record.has_more().unwrap_or(true) {
      // A call that the work allowance cut, or the last call that the stream's end gives, judges the bytes held as the
      // end of the data there would (`judge_held`).
      if record.is_limited() {
        self.judge_held(&boundary, zeros, unit_header)?;
      }
      // The end has not shown: the next call scans on from here, the bytes scanned held unexamined.
      let total = record.position().saturating_add(1);
      return Err(record.wait_after_skip(boundary, scanned, total));
    }
    // The end of the data may have cut the unit, as it would cut a stream at the same byte: a set whose bytes end
    // within a field keeps the fields before it, and the walk ends as at the end of any other unit.
    if kind != Kind::FirstSlice {
      let unit = boundary.clone().take(self.unit_end).map_err(Stop::from)?;
      let held = boundary.clone().take(self.remaining).map_err(Stop::from)?;
      self.keep_cut((unit, held), zeros, unit_header)?;
      self.undamaged()?;
    }
    self.leave_unit(0, Stage::Between);
    self.exhausted(record)
  }

  /// Scans `bytes` of the access unit's first SEI NAL unit, the zero bytes among them shown to be the unit's, so that
  /// the message is malformed as soon as its own syntax shows it (plan section 7.4, "Malformed"; the review of revision
  /// 230 of plan Phase 4, task 8), and damages the stream as soon as the message noted does (the review of revision
  /// 234).
  fn scan_message(&mut self, bytes: impl Iterator<Item = u8>) -> Result<(), Stop> {
    for byte in bytes {
      let read = self.message.read(byte);
      let (scan, noted) = (self.message, self.activation);
      self.judge_byte(&scan, read, None).map_err(|_| Stop::Malformed)?;
      if self.activation != noted {
        self.undamaged()?;
      }
    }
    Ok(())
  }

  /// Whether the access unit's first SEI NAL unit is malformed both where the `zeros` zero bytes scanned after its last
  /// byte other than 0 are its own, which the scan of its message then reads, and where it ended before them (section
  /// B.2), so that a zero byte shows the unit malformed as a byte other than 0 would (plan section 7.4, "Malformed";
  /// the review of revision 231 of plan Phase 4, task 8), its syntax or the damage of its message to the stream, which
  /// the walk judges after every byte that the message takes (the review of revision 235).
  fn malformed_both_ways(&self, zeros: u8) -> bool {
    let scan = self.message;
    let ended = scan
      .message(Ending::Whole, None)
      .and_then(|_| scan.close(Ending::Whole))
      .is_err()
      || self.message_damages(&scan, Ending::Whole);
    let mut going = scan;
    ended
      && std::iter::repeat_n(0, usize::from(zeros)).any(|byte| {
        let read = going.read(byte);
        self.judged(&going, read, None).is_err() || self.message_damages(&going, Ending::Cut)
      })
  }

  /// Judges, in a call that the work allowance cut, or in the last call that a limit or another end gives before it
  /// ends the stream, the bytes of a parameter set held from `boundary`, with the `zeros` zero bytes scanned after its
  /// last byte other than 0, as the end of the data there would judge them: where that end would find the set
  /// malformed both ways, whose syntax the bytes held already contradict, whatever the activation, or the stream
  /// damaged, as a sequence parameter set after the buffering-period message, in a walk that read the stream from its
  /// start, of the message's identifier, whose RBSP already differs from the activated set's, or the first read after a
  /// message that named a set before any, damages it, which the bytes held establish whatever bytes come after them,
  /// the walk is malformed, keeping what that end keeps, so that no limit hides what those bytes establish (plan
  /// section 7.4, "Malformed"; the review of revision 235 of plan Phase 4, task 8; the maintainer's choice at the
  /// review of revision 237; the review of revision 239). A wait for more bytes judges nothing, so that the walk reads
  /// the set whole once its end comes, however the bytes came, and the set is read again only in a call that the
  /// allowance cut or in the last call, never at each wait (plan section 7.4, "Bound on repeated work"; the
  /// maintainer's choice at the review of revision 236).
  fn judge_held(&mut self, boundary: &ByteReader<'_>, zeros: u8, unit_header: UnitHeader) -> Result<(), Stop> {
    if !matches!(unit_header.kind, Kind::SequenceParameterSet | Kind::PictureParameterSet) {
      return Ok(());
    }
    let unit = boundary.clone().take(self.unit_end).map_err(Stop::from)?;
    let held = boundary.clone().take(self.remaining).map_err(Stop::from)?;
    let before = self.clone();
    let kept = self.keep_cut((unit, held), zeros, unit_header);
    if kept.is_ok() && self.undamaged().is_ok() {
      self.rewind(before);
      return Ok(());
    }
    kept.and(Err(Stop::Malformed))
  }

  /// Keeps the unit of `unit_header` that the end of the data cut, `unit` through its last byte other than 0 and `held`
  /// with the `zeros` zero bytes after it, which may be the unit's, which then goes on past them, or come after a unit
  /// that ended before them (section B.2): where they come, the unit is malformed only where it is both ways, keeping
  /// what it holds where it ended before them, as a unit that three zero bytes end does, and where it is one way, it
  /// ended the other (the reviews of revisions 230 and 231 of plan Phase 4, task 8). The room of the sets holds one of
  /// the readings at a time, so that the one that stands is made last (the review of revision 242).
  fn keep_cut(&mut self, (unit, held): (&[u8], &[u8]), zeros: u8, unit_header: UnitHeader) -> Result<(), Stop> {
    let before = self.clone();
    let mut read = |bytes, ending| {
      self.rewind(before.clone());
      match self.keep(bytes, unit_header, ending, Chroma::default()) {
        Err(Halt::Malformed) => Err(Stop::Malformed),
        _ => Ok(()),
      }
    };
    if zeros > 0 {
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

  /// Leaves a held unit for `stage`, with `zeros` scanned after it, keeping no place of its scan, so that what the walk
  /// established is the same whatever the deliveries were.
  fn leave_unit(&mut self, zeros: u8, stage: Stage) {
    (self.stage, self.remaining, self.unit_end, self.zeros, self.escaped) = (stage, 0, 0, zeros, false);
    (self.judged, self.slice, self.message) = (None, SliceFields::default(), MessageScan::default());
  }
}
