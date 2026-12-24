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

//! ITU-T H.265, sections 7.3.1.2, 7.4.2.4.4 and Annex B, and the committed description of ISO/IEC 14496-15, section 4:
//! the walk over a stream's own data to its first coded slice segment of a type that this version of the specification
//! defines, in a sample's length-prefixed NAL units or in a start-code byte stream, as far as H.265's differs from
//! H.264's (`parameter_sets::data_walk`; plan Phase 4, task 9, part 9b). Each parameter set of the base layer ahead of
//! the slice is read, the first of each kind kept and the others counted, and the slice's header to its
//! `slice_pic_parameter_set_id`, which alone activates. A malformed set ends the walk. The messages of each prefix SEI
//! NAL unit are scanned as its bytes come and held by nothing, so that a unit of any size, which the header does not
//! need, takes no storage. Every other unit is passed over, those of another layer and of a reserved type among them,
//! which decoders remove (section 7.4.2.2): a coded picture of a reserved type is no picture that the walk could end at
//! (the maintainer's choice at part 9b, over a header partially parsed by design there). A unit out of its order warns
//! (`access_unit`). The end of a sequence, and a coded slice that a byte stream passes over before its first sequence
//! parameter set, end the pictures that the messages before them describe, so that those are kept no more; and the unit
//! after the end of a bitstream begins another, whose pictures no set before that end describes (section 7.4.3.7; the
//! review of revision 262), and whose first coded slice the walk ends at, with or without a sequence parameter set
//! before it, as in a sample (the review of revision 263). A prefix SEI NAL unit whose bytes no NAL unit holds breaks
//! its syntax alone, in a byte stream as in a sample, whatever comes before the next start code, since the header does
//! not need its messages (the review of revision 262); such bytes elsewhere are damage to the byte stream, which they
//! delimit, and malformed.
//!
//! In a sample the findings of a unit, and its messages, stand once the unit lies within the sample, since a stream may
//! show its end only later; in a byte stream they stand as the bytes read show them. A sample that ends before its
//! first coded slice, or a byte stream's packet whose first slice comes before any sequence parameter set, with no end
//! of a bitstream before it in the packet, holds no header, or the sets that it read alone, and the next packet's walk
//! starts afresh.

use super::activation::{Activation, resolve};
use super::constants::{FIRST_SLICE_SEGMENT, SUPPLEMENTAL_MESSAGE, TEMPORAL_IDENTIFIER, UNIT_HEADER_BYTES, UNIT_ORDER};
use super::message::MessageScan;
use super::parser::{Format, H265Header, Stage};
use super::record::fewest_unit;
use super::slice::SliceFields;
use super::storage::read_set;
use super::unit::{Kind, UnitHeader, header};
use crate::codecs::reading::{Record, Stop};
use crate::codecs::video::parameter_sets::data_walk::{Beginning, ByteStream, DataWalk, Held};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, SliceHeader};
use crate::codecs::video::parameter_sets::record::{FieldBytes, UnitWalk};
use crate::codecs::video::parameter_sets::source::Source;

impl H265Header {
  /// The walk of a byte stream from its place to the first coded slice after a sequence parameter set, or after the end
  /// of a bitstream.
  pub(super) fn stream_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    loop {
      match (self.stage, self.judged) {
        (Stage::Between, _) => {
          if !self.search(record)? {
            return self.exhausted(record);
          }
          self.stage = Stage::Header;
        }
        (Stage::Header, _) => self.stream_unit(record)?,
        (Stage::Holding, Some(header)) => match self.hold(record, header)? {
          Held::Slice => {
            self.undamaged()?;
            self.end(Stage::Done);
            return Ok(());
          }
          Held::Read(true) => self.stage = Stage::Header,
          Held::Read(false) => self.stage = Stage::Between,
          Held::Cut => {
            self.stage = Stage::Between;
            return self.exhausted(record);
          }
        },
        _ => return Ok(()),
      }
    }
  }

  /// The NAL unit header after a start code, each of its bytes judged as it comes, which decides whether the unit is
  /// held, scanned for its messages, ends a packet's walk or is passed over.
  fn stream_unit(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let unit = loop {
      let Ok(byte) = record.reader.byte() else {
        return self.exhausted(record);
      };
      self.begun.push(byte);
      if let Some(unit) = header(self.begun.read()).map_err(|_| Stop::Malformed)? {
        break unit;
      }
    };
    self.begun = FieldBytes::default();
    self.note(unit);
    self.stage = Stage::Between;
    self.passing = (unit.kind() == Kind::Supplemental).then_some(unit);
    match unit.kind() {
      Kind::Slice if self.beginning.whole() || self.sets.sequences.any() => {
        self.start_holding(record, unit);
        (self.stage, self.slice) = (Stage::Holding, SliceFields::before(unit.random_access()));
      }
      Kind::Slice if !record.is_stream() => return Err(Stop::Absent),
      Kind::Slice => {
        self.slices = self.slices.saturating_add(1);
        self.end_messages();
      }
      Kind::Supplemental => self.scan = Some(MessageScan::after(self.messages)),
      Kind::Other => {}
      Kind::Video | Kind::Sequence | Kind::Picture => {
        self.start_holding(record, unit);
        self.stage = Stage::Holding;
      }
    }
    Ok(())
  }

  /// Notes what the unit of `unit` shows of the bytes before the walk's: a unit of any layer that follows the picture
  /// of its access unit, where it comes before any unit that starts one, and a VCL NAL unit before any sequence
  /// parameter set, come after sets that the walk could not read, so that its own need not be every candidate of the
  /// first picture. A unit of another layer starts no access unit (section 7.4.2.4.4), so that the picture that a later
  /// unit follows need not lie within the walk's bytes (the review of revision 261 of plan Phase 4, task 9). A
  /// bitstream after the end of another is read from its first unit, so that no unit of it shows any of that (the
  /// review of revision 263).
  fn lead(&mut self, unit: UnitHeader) {
    if self.beginning.whole() {
      return;
    }
    let follows = unit.follows_picture();
    self.beginning.within |= (follows && !self.beginning.anchored) || (unit.coded() && !self.sets.sequences.any());
    self.beginning.anchored |= unit.base() && !follows;
  }

  /// Notes the unit of `unit`, whose header the walk judged and which lies within the stream's data: the bitstream that
  /// it begins, what it shows of the bytes before a byte stream's, the findings of its `TemporalId` and of its place,
  /// the header of a coded slice, and the end of a sequence, after which no message before it counts, a configuration
  /// record's among them.
  fn note(&mut self, unit: UnitHeader) {
    self.stand(unit.ends_bitstream());
    if self.format == Some(Format::ByteStream) {
      self.lead(unit);
    }
    let breach = self.unit.pass(unit);
    if unit.forbidden_temporal() || breach.temporal {
      self.sets.warn(TEMPORAL_IDENTIFIER);
    }
    if breach.order {
      self.sets.warn(UNIT_ORDER);
    }
    if unit.kind() == Kind::Slice {
      self.activation.slice = Some(unit);
    }
    if unit.ends_sequence() {
      self.end_messages();
    }
  }

  /// Ends the pictures that the messages before the walk's place describe, whose findings stand, as those of the units
  /// that held them do (the review of revision 263 of plan Phase 4, task 9).
  fn end_messages(&mut self) {
    let (ended, sets) = (std::mem::take(&mut self.messages), &mut self.sets);
    ended.findings(&mut |finding| sets.warn(finding));
    self.ended_messages.get_or_insert(ended);
  }

  /// The walk of a sample from its place to its first coded slice.
  pub(super) fn sample_walk(&mut self, record: &mut Record<'_>, length_size: u8) -> Result<(), Stop> {
    let mut passed = false;
    loop {
      match self.stage {
        Stage::Passing => {
          passed = self.pass_unit(record)? || passed;
          self.leave_unit();
        }
        Stage::Message => {
          self.message_unit(record)?;
          self.leave_unit();
        }
        Stage::Slice => {
          self.slice_walk(record)?;
          self.end(Stage::Done);
        }
        Stage::Between => {
          // A length read and kept, whole or in part, is the unit's, whose end a later call may show past the record.
          if self.remaining == 0 && self.begun.count() == 0 && !record.has_more()? {
            return self.exhausted(record);
          }
          if passed && record.is_cut() {
            return Err(Stop::Resume(None));
          }
          self.sample_unit(record, length_size)?;
        }
        _ => return Ok(()),
      }
    }
  }

  /// The unit at the walk's place, behind its length: a parameter set, held whole and read, malformed at its header
  /// where it is shorter than its syntax, with the header's findings; the first coded slice, whose first fields end the
  /// walk; a prefix SEI NAL unit, whose messages the walk scans next; or another, which it passes over next.
  fn sample_unit(&mut self, record: &mut Record<'_>, length_size: u8) -> Result<(), Stop> {
    let judge = |bytes: &[u8]| header(bytes).map_err(|_| Stop::Malformed);
    let unit = self.unit_entry(record, usize::from(length_size), (UNIT_HEADER_BYTES, 0), judge)?;
    let (unit_header, kind) = (unit.header, unit.header.kind());
    let payload = unit.length.saturating_sub(UNIT_HEADER_BYTES);
    match kind {
      Kind::Video | Kind::Sequence | Kind::Picture => {
        if unit.length < fewest_unit(kind) {
          self.claim_unit(record, &unit, 0)?;
          self.note(unit_header);
          return Err(Stop::Malformed);
        }
        let payload = self.held_payload(record, unit, 0)?;
        self.note(unit_header);
        self
          .keep(payload, unit_header, Ending::Whole)
          .map_err(|_| Stop::Malformed)?;
      }
      Kind::Slice => {
        self.claim_unit(record, &unit, 0)?;
        self.note(unit_header);
        (self.remaining, self.judged) = (payload, None);
        (self.stage, self.slice) = (Stage::Slice, SliceFields::before(unit_header.random_access()));
      }
      Kind::Supplemental | Kind::Other => {
        (self.passing, self.remaining) = (Some(unit_header), payload);
        self.stage = if kind == Kind::Supplemental {
          self.scan = Some(MessageScan::after(self.messages));
          Stage::Message
        } else {
          Stage::Passing
        };
      }
    }
    self.resume = record.resume_offset();
    Ok(())
  }

  /// The messages of a sample's prefix SEI NAL unit, scanned from where the last call stopped, malformed where the unit
  /// runs past the sample's known end.
  fn message_unit(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    if record.beyond(record.position().saturating_add(self.remaining)) {
      return Err(Stop::Malformed);
    }
    while self.remaining > 0 {
      let Ok(byte) = record.reader.byte() else {
        return self.exhausted(record);
      };
      self.remaining = self.remaining.saturating_sub(1);
      if let Some(scan) = &mut self.scan {
        scan.read(byte);
      }
    }
    self.resume = record.resume_offset();
    Ok(())
  }

  /// Leaves a sample's unit that the walk passed over or scanned whole, which lies within the sample, so that its
  /// findings and its messages stand.
  fn leave_unit(&mut self) {
    if let Some(unit) = self.passing.take() {
      self.note(unit);
    }
    self.passed_end();
    self.stage = Stage::Between;
  }

  /// Takes the messages that `scan` read, and the finding of a unit whose syntax they broke, as `faulty` says.
  fn take_messages(&mut self, scan: &MessageScan, faulty: bool) {
    self.messages = scan.messages();
    if faulty {
      self.sets.warn(SUPPLEMENTAL_MESSAGE);
    }
  }
}

/// The parts of the walk that H.265 shares with H.264.
impl DataWalk for H265Header {
  fn stream(&mut self) -> &mut ByteStream {
    &mut self.stream
  }

  fn beginning(&mut self) -> &mut Beginning {
    &mut self.beginning
  }

  fn begin_within(&mut self) {
    self.beginning.within = true;
  }

  fn begin_bitstream(&mut self) {
    self.sets.forget();
    (self.slices, self.activation, self.beginning) = (0, Activation::default(), Beginning::after_end());
  }

  fn is_set(header: UnitHeader) -> bool {
    matches!(header.kind(), Kind::Video | Kind::Sequence | Kind::Picture)
  }

  fn is_slice(header: UnitHeader) -> bool {
    header.kind() == Kind::Slice
  }

  fn keep(&mut self, payload: &[u8], header: UnitHeader, ending: Ending) -> Result<(), Halt> {
    read_set(header, payload, ending, &mut self.sets)
  }

  /// A byte stream has no configuration record, so that its own sets are every candidate where the walk read the stream
  /// from its start, and a link of the slice that resolves to nothing among them makes it malformed; one that began
  /// within a sequence may lack sets before it (`api.md` sections 11.5 and 11.6).
  fn undamaged(&self) -> Result<(), Stop> {
    let resolution = resolve(&Source::alone(self, &[]));
    resolution.damage.map_or(Ok(()), |_| Err(Stop::Malformed))
  }

  /// The first field warns once it holds, though a later byte shows the slice malformed.
  fn slice_byte(&mut self, byte: u8) -> Result<bool, Stop> {
    let read = self.slice.read(byte);
    if self.slice.first_segment() == Some(false) {
      self.sets.warn(FIRST_SLICE_SEGMENT);
    }
    self.activation.picture = self.slice.picture();
    read.map_err(|_| Stop::Malformed)
  }

  fn slice_fewest(&self) -> u64 {
    self.slice.fewest_bits()
  }

  /// The bytes of a prefix SEI NAL unit, whose messages stand as soon as they hold.
  fn passed_byte(&mut self, zeros: u8, byte: u8) {
    let Some(mut scan) = self.scan else {
      return;
    };
    let mut settled = false;
    for byte in std::iter::repeat_n(0, usize::from(zeros)).chain([byte]) {
      settled |= scan.read(byte);
    }
    self.scan = Some(scan);
    if settled {
      self.take_messages(&scan, scan.faulty());
    }
  }

  fn passed_end(&mut self) {
    if let Some(scan) = self.scan.take() {
      self.take_messages(&scan, !scan.ends());
    }
  }

  /// A prefix SEI NAL unit keeps the messages that hold before the fault, and nothing after it counts.
  fn passed_fault(&mut self) -> Result<(), Stop> {
    self.passing.ok_or(Stop::Malformed)?;
    self.scan = None;
    self.sets.warn(SUPPLEMENTAL_MESSAGE);
    Ok(())
  }
}
