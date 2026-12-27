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

//! ITU-T H.266, sections 7.3.1.2, 7.4.2.4 and Annex B: the walk over a start-code byte stream to its first coded slice of
//! a type that this version of the specification defines, as far as H.266's differs from H.264's and H.265's
//! (`parameter_sets::data_walk`; plan Phase 4, task 9, part 9c). Each parameter set ahead of the slice is read, of
//! whatever layer, the first of each kind kept and the others counted, and so is each picture header in a unit of its
//! own, the last of which names the picture parameter set of the first slice's picture unless the slice's header holds a
//! picture header itself. It names none once a unit comes that never lies between a picture header and its picture's
//! first slice, a delimiter, the operating points, the decoding capability, a parameter set, a suffix adaptation
//! parameter set or an end, nor for a slice of another layer: such a header is of a picture before the slice's. A slice
//! after a sequence parameter set with neither belongs to a picture that lacks its header (section 7.4.2.4.4), and the
//! stream is malformed there. The messages of each prefix SEI NAL unit are scanned as its bytes come and held by nothing.
//! Every other unit is passed over, those of a reserved type or layer among them, which decoders remove (section
//! 7.4.2.2). Units out of their order give no warning, since none changes what the header says (the maintainer's choice
//! at part 9c). The end of a sequence, and a coded slice passed over before the first sequence parameter set, end the
//! pictures that the messages before them describe; and the unit after the end of a bitstream begins another, whose
//! pictures no set before that end describes.

use super::activation::resolve;
use super::constants::{MESSAGE_FINDINGS, PICTURE_HEADER_MISSING, SUPPLEMENTAL_MESSAGE};
use super::parser::{H266Header, Stage};
use super::picture_header::{OwnHeader, PictureFields};
use super::sequence::sequence;
use super::sets::{picture, video};
use super::unit::{Kind, UnitHeader, header};
use crate::codecs::reading::{Record, Stop};
use crate::codecs::video::parameter_sets::data_walk::{Beginning, ByteStream, DataWalk, Held};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt, Rbsp, SliceHeader};
use crate::codecs::video::parameter_sets::reading::read_fields;
use crate::codecs::video::parameter_sets::record::FieldBytes;
use crate::codecs::video::parameter_sets::source::Source;

impl H266Header {
  /// The walk of the stream from its place to the first coded slice after a sequence parameter set, or after the end of
  /// a bitstream.
  pub(super) fn stream_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    loop {
      self.stage = match (self.stage, self.judged) {
        (Stage::Between, _) if self.search(record)? => Stage::Header,
        (Stage::Between, _) => return self.exhausted(record),
        (Stage::Header, _) => self.stream_unit(record)?,
        (Stage::Holding, Some(unit)) => match self.hold(record, unit)? {
          Held::Slice => {
            self.undamaged()?;
            self.end(Stage::Done);
            return Ok(());
          }
          Held::Read(true) => Stage::Header,
          Held::Read(false) => Stage::Between,
          Held::Cut => {
            self.stage = Stage::Between;
            return self.exhausted(record);
          }
        },
        _ => return Ok(()),
      };
    }
  }

  /// The NAL unit header after a start code, each of its bytes judged as it comes, which decides whether the unit is
  /// held, scanned for its messages, ends a packet's walk or is passed over, and so where the reader is next.
  fn stream_unit(&mut self, record: &mut Record<'_>) -> Result<Stage, Stop> {
    let unit = loop {
      let Ok(byte) = record.reader.byte() else {
        return self.exhausted(record).map(|()| Stage::Header);
      };
      self.begun.push(byte);
      if let Some(unit) = header(self.begun.read()).map_err(|_| Stop::Malformed)? {
        break unit;
      }
    };
    self.begun = FieldBytes::default();
    self.note(unit);
    self.supplemental = unit.kind() == Kind::Supplemental;
    let described = self.beginning.whole() || self.sets.sequences.any();
    match unit.kind() {
      Kind::Slice if !described && !record.is_stream() => return Err(Stop::Absent),
      Kind::Slice if !described => {
        self.slices = self.slices.saturating_add(1);
        self.end_messages();
      }
      Kind::Supplemental => self.messages.begin(),
      // A picture header before every sequence parameter set names one that came before the bytes.
      Kind::Header if !described => {}
      Kind::Other => {}
      Kind::Slice | Kind::Header | Kind::Video | Kind::Sequence | Kind::Picture => {
        self.start_holding(record, unit);
        self.slice = PictureFields::of_slice();
        return Ok(Stage::Holding);
      }
    }
    Ok(Stage::Between)
  }

  /// Notes the unit of `unit`, whose header the walk judged: the bitstream that it begins, what it shows of the bytes
  /// before the walk's, the picture header before it whose reach it ends, and the end of a sequence, after which no
  /// message before it counts. A unit that follows the picture of its unit, where it comes before any that does not,
  /// and a VCL NAL unit before any sequence parameter set, come after sets that the walk could not read; a unit that
  /// decoders ignore shows nothing.
  fn note(&mut self, unit: UnitHeader) {
    self.stand(unit.ends_bitstream());
    self.header = self.header.filter(|own| !unit.ends_picture_header(own.layer));
    if let Some(follows) = unit.follows_picture().filter(|_| !self.beginning.whole()) {
      let begun = follows && !self.beginning.anchored;
      self.beginning.within |= begun || (unit.coded() && !self.sets.sequences.any());
      self.beginning.anchored |= !follows;
    }
    if unit.ends_sequence() {
      self.end_messages();
    }
  }

  /// Ends the pictures that the messages before the walk's place describe, whose findings stand.
  fn end_messages(&mut self) {
    let (ended, sets) = (std::mem::take(&mut self.messages.kept), &mut self.sets);
    ended.findings(&MESSAGE_FINDINGS, &mut |finding| sets.warn(finding));
  }
}

/// The parts of the walk that H.266 shares with H.264 and H.265.
impl DataWalk for H266Header {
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
    (self.slices, self.header, self.picture) = (0, None, None);
    self.beginning = Beginning::after_end();
  }

  /// A picture header is held as a parameter set is, and read by `keep`.
  fn is_set(header: UnitHeader) -> bool {
    matches!(
      header.kind(),
      Kind::Video | Kind::Sequence | Kind::Picture | Kind::Header
    )
  }

  fn is_slice(header: UnitHeader) -> bool {
    header.kind() == Kind::Slice
  }

  fn keep(&mut self, payload: &[u8], header: UnitHeader, ending: Ending) -> Result<(), Halt> {
    let (rbsp, sets) = (Rbsp::new(payload, ending), &mut self.sets);
    match header.kind() {
      Kind::Video => read_fields(rbsp, video, |set| sets.keep_video(set)),
      Kind::Sequence => read_fields(rbsp, sequence, |set| sets.keep_sequence(set)),
      Kind::Picture => read_fields(rbsp, picture, |set| sets.keep_picture(set)),
      Kind::Header => {
        self.header = Some(OwnHeader {
          picture: PictureFields::unit(payload, ending)?,
          layer: header.layer(),
        });
        Ok(())
      }
      Kind::Slice | Kind::Supplemental | Kind::Other => Ok(()),
    }
  }

  /// The stream's own sets are every candidate where the walk read it from its start, and a link of the first picture
  /// that resolves to nothing among them makes it malformed (`api.md` section 11.7).
  fn undamaged(&self) -> Result<(), Stop> {
    let resolution = resolve(&Source::alone(self, &[]));
    resolution.damage.map_or(Ok(()), |_| Err(Stop::Malformed))
  }

  /// The picture parameter set of the slice's own picture header, or of the one in a unit of its own before it.
  fn slice_byte(&mut self, byte: u8) -> Result<bool, Stop> {
    let holds = self.slice.read(byte).map_err(|_| Stop::Malformed)?;
    if holds {
      let own = self.header.map(|own| own.picture);
      self.picture = self.slice.picture().or(own);
      if self.picture.is_none() {
        self.sets.warn(PICTURE_HEADER_MISSING);
        return Err(Stop::Malformed);
      }
    }
    Ok(holds)
  }

  fn slice_fewest(&self) -> u64 {
    self.slice.fewest_bits()
  }

  /// The bytes of a prefix SEI NAL unit, whose messages stand as soon as they hold.
  fn passed_byte(&mut self, zeros: u8, byte: u8) {
    let faulty = self.messages.read(zeros, byte);
    self.sets.warn_where(faulty, SUPPLEMENTAL_MESSAGE);
  }

  fn passed_end(&mut self) {
    let faulty = self.messages.end();
    self.sets.warn_where(faulty, SUPPLEMENTAL_MESSAGE);
  }

  /// A prefix SEI NAL unit keeps the messages that hold before the fault, and nothing after it counts, since the header
  /// does not need its messages; such bytes elsewhere are damage to the byte stream, which they delimit.
  fn passed_fault(&mut self) -> Result<(), Stop> {
    if !self.supplemental {
      return Err(Stop::Malformed);
    }
    self.messages.leave();
    self.sets.warn(SUPPLEMENTAL_MESSAGE);
    Ok(())
  }
}
