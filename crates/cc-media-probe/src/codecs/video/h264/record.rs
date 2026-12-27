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

//! The committed description of ISO/IEC 14496-15, section 2: the `AVCDecoderConfigurationRecord`, its fixed fields,
//! then each parameter set behind its 16-bit length, held whole before it is read, a whole NAL unit of the type that
//! its list names (ITU-T H.264, sections 7.3.1 and 7.4.1). A `configurationVersion` other than 1 stops the reader at
//! once, and a record of version 1 whose known end leaves fewer than its seven bytes at their fewest is malformed
//! there, a record whose end is not known waiting for them before its next field. The record's end is known, so a
//! length or a field that runs past it is malformed where it is read, and so is a count or a length that leaves fewer
//! bytes than the entries after it take at their fewest, each entry its length and a NAL unit of the fewest bits that
//! its syntax takes, and a length below the fewest bytes of its own NAL unit. Each byte of a length is judged as it
//! comes and kept, so that a first byte that already runs past the end is malformed before the second (the review of
//! revision 247 of plan Phase 4, task 9), and the unit's header byte is checked, its header kept judged, before the
//! entry waits until the assembler holds the rest of the record at its fewest, so that no set is read that the end
//! would show malformed, whatever the deliveries; the set is read from its payload after the header kept, which
//! no call reads again. Every field is kept as it is read, its place kept first, so that a wait for the next keeps it,
//! and no later call examines or judges it again (plan section 7.4, "Malformed" and "Bound on repeated work"; the
//! reviews of revisions 215 to 219 and 224 of plan Phase 4, task 8). After the picture parameter sets, a record of
//! `AVCProfileIndication` 100, 110, 122 or 144 reads the High-profile extension where bytes remain, its sequence
//! parameter set extensions passed over; any other remainder, a legacy Matroska `mvcC` block, an extension after
//! another profile or trailing bytes, is passed over and counted, its length alone needed (the maintainer's choice at
//! plan Phase 4, task 8).

use super::constants::{
  FEWEST_EXTENSION_BITS, PICTURE_COUNT_BYTES, PICTURE_PARAMETER_SET, RECORD_FIXED_BYTES, SEQUENCE_PARAMETER_SET,
  SEQUENCE_PARAMETER_SET_EXTENSION, UNIT_HEADER_BYTES,
};
use super::parser::{H264Header, List, Stage};
use super::picture::{Picture, fewest as fewest_picture};
use super::sequence::{Sequence, fewest as fewest_sequence};
use super::unit::{UnitHeader, read_picture, read_sequence, unit_header};
use crate::codecs::reading::{Record, Stop};
use crate::codecs::video::parameter_sets::constants::RECORD_LENGTH_BYTES;
use crate::codecs::video::parameter_sets::rbsp::Ending;
use crate::codecs::video::parameter_sets::record::{Unit, UnitWalk, claim, field, low, version};
use crate::details::h264::constants::{PAIR_BITS, RECORD_VERSION, SET_COUNT_BITS};

/// What an entry of the record holds, and what a parameter set of a sample is.
#[derive(Clone, Copy)]
pub(super) enum Entry {
  /// A sequence parameter set.
  Sequence,
  /// A picture parameter set.
  Picture,
  /// A sequence parameter set extension.
  Extension,
}

impl Entry {
  /// The header of the entry's NAL unit, whose header is `bytes`, which must name the type of the entry: a unit of
  /// another type, or with `forbidden_zero_bit` set, is malformed at its header, before its bytes are held. A sequence
  /// parameter set extension is of the kind of any other unit that the walk passes over.
  fn header(self, bytes: &[u8]) -> Result<Option<UnitHeader>, Stop> {
    let expected = match self {
      Self::Sequence => SEQUENCE_PARAMETER_SET,
      Self::Picture => PICTURE_PARAMETER_SET,
      Self::Extension => SEQUENCE_PARAMETER_SET_EXTENSION,
    };
    match unit_header(bytes) {
      Ok(header) if header.unit_type == expected => Ok(Some(header)),
      _ => Err(Stop::Malformed),
    }
  }
}

/// The fewest bytes of a NAL unit that holds `entry`: its header, then the fewest bytes of its payload, the fewest bits
/// that its syntax takes and the stop bit (ITU-T H.264, sections 7.3.2.1.1, 7.3.2.1.2, 7.3.2.2 and 7.3.2.11;
/// `details::h264::layout`). A sample's walk shares it (R36).
pub(super) fn fewest_unit(entry: Entry) -> usize {
  let bits = match entry {
    Entry::Sequence => fewest_sequence(&Sequence::default()),
    Entry::Picture => fewest_picture(&Picture::default(), false),
    Entry::Extension => FEWEST_EXTENSION_BITS,
  };
  // The payload's bits, then its rbsp_stop_one_bit, in whole bytes.
  let payload = bits.saturating_add(1).div_ceil(u64::from(u8::BITS));
  usize::try_from(payload)
    .unwrap_or(usize::MAX)
    .saturating_add(UNIT_HEADER_BYTES)
}

/// The fewest bytes of an entry that holds `entry`: its 16-bit length, then the fewest bytes of its NAL unit.
fn fewest_entry(entry: Entry) -> usize {
  fewest_unit(entry).saturating_add(RECORD_LENGTH_BYTES)
}

/// The fewest bytes of the record after its entry at `read` of the `count` of `entry`: the entries after it, then the
/// `tail` of fields after the last of them.
pub(super) fn rest(entry: Entry, count: Option<u8>, read: u8, tail: usize) -> usize {
  let left = count.unwrap_or(0).saturating_sub(read).saturating_sub(1);
  usize::from(left)
    .saturating_mul(fewest_entry(entry))
    .saturating_add(tail)
}

impl H264Header {
  /// The record's `configurationVersion`, which must be 1.
  pub(super) fn version(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    version(record, &mut self.record.configuration_version, RECORD_VERSION)
  }

  /// The record's fixed fields after its version, `AVCProfileIndication` to `numOfSequenceParameterSets`, each kept as
  /// it is read.
  fn fixed(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    let (fields, resume) = (&mut self.record, &mut self.resume);
    if fields.profile_indication.is_none() {
      // The five fixed bytes after the version and numOfPictureParameterSets, which a record of version 1 holds at its
      // fewest, without a set: a known end before them is malformed after the version, and while the end is not known,
      // the record waits for them after the version, so that no field after it is read that the end would show
      // malformed, whatever the deliveries.
      let rest = RECORD_FIXED_BYTES.saturating_sub(1).saturating_add(PICTURE_COUNT_BYTES);
      let (after, total) = (record.reader.clone(), record.position().saturating_add(rest));
      claim(record, after, 0, total)?;
      fields.profile_indication = Some(field(record, resume)?); // AVCProfileIndication
    }
    if fields.profile_compatibility.is_none() {
      fields.profile_compatibility = Some(field(record, resume)?); // profile_compatibility
    }
    if fields.level_indication.is_none() {
      fields.level_indication = Some(field(record, resume)?); // AVCLevelIndication
    }
    if fields.length_size_minus_one.is_none() {
      let sizes = field(record, resume)?; // reserved, then lengthSizeMinusOne
      fields.reserved_before_length_size = Some(sizes.wrapping_shr(PAIR_BITS));
      fields.length_size_minus_one = Some(low(sizes, PAIR_BITS));
    }
    let counts = field(record, resume)?; // reserved, then numOfSequenceParameterSets
    fields.reserved_before_sequence_parameter_set_count = Some(counts.wrapping_shr(SET_COUNT_BITS));
    fields.number_of_sequence_parameter_sets = Some(low(counts, SET_COUNT_BITS));
    self.stage = Stage::Sequences;
    Ok(())
  }

  /// The record's parameter sets, its extension and its end.
  pub(super) fn record_walk(&mut self, record: &mut Record<'_>) -> Result<(), Stop> {
    loop {
      match self.stage {
        Stage::Fixed => self.fixed(record)?,
        Stage::Sequences if self.record_sequences < self.record.number_of_sequence_parameter_sets.unwrap_or(0) => {
          self.entry(record, List::Sequences)?;
        }
        Stage::Sequences => self.stage = Stage::PictureCount,
        Stage::PictureCount => {
          let count = field(record, &mut self.resume)?; // numOfPictureParameterSets
          self.record.number_of_picture_parameter_sets = Some(count);
          self.stage = Stage::Pictures;
          self.resume = record.resume_offset();
        }
        Stage::Pictures if self.record_pictures < self.record.number_of_picture_parameter_sets.unwrap_or(0) => {
          self.entry(record, List::Pictures)?;
        }
        Stage::Pictures => self.stage = Stage::Extension,
        Stage::Extension => self.extension(record)?,
        Stage::Extensions => self.extension_entry(record)?,
        Stage::Passing => self.passed_extension(record)?,
        Stage::Remainder => {
          self.remainder(record)?;
          self.end(Stage::Done);
        }
        _ => return Ok(()),
      }
    }
  }

  /// One parameter set of `list`: its length, then its NAL unit, held whole, of the type that the list names, and read.
  fn entry(&mut self, record: &mut Record<'_>, list: List) -> Result<(), Stop> {
    let (entry, count, read, tail) = match list {
      List::Sequences => (
        Entry::Sequence,
        self.record.number_of_sequence_parameter_sets,
        self.record_sequences,
        PICTURE_COUNT_BYTES,
      ),
      List::Pictures => (
        Entry::Picture,
        self.record.number_of_picture_parameter_sets,
        self.record_pictures,
        0,
      ),
    };
    let rest = rest(entry, count, read, tail);
    let unit = self.entry_unit(record, entry, rest)?;
    let reference = unit.header.reference;
    let payload = self.held_payload(record, unit, rest)?;
    let result = match list {
      List::Sequences => {
        let (fields, result) = read_sequence(payload, reference, Ending::Whole);
        let mut chroma = self.sets.chroma;
        self.note_chroma(&mut chroma, &fields);
        self.sets.chroma = chroma;
        result
      }
      List::Pictures => {
        let chroma = self.sets.chroma;
        read_picture(payload, reference, Ending::Whole, |identifier| chroma.of(identifier)).1
      }
    };
    if result.is_err() {
      self.failed = Some(list);
      return Err(Stop::Malformed);
    }
    match list {
      List::Sequences => self.record_sequences = self.record_sequences.saturating_add(1),
      List::Pictures => self.record_pictures = self.record_pictures.saturating_add(1),
    }
    self.resume = record.resume_offset();
    Ok(())
  }

  /// The NAL unit of the entry at the walk's place, of `entry`, before the `rest` of the record at its fewest, its
  /// header judged (`UnitWalk::unit_entry`).
  pub(super) fn entry_unit<'bytes>(
    &mut self,
    record: &mut Record<'bytes>,
    entry: Entry,
    rest: usize,
  ) -> Result<Unit<'bytes, UnitHeader>, Stop> {
    let fewest = (fewest_unit(entry), rest);
    self.unit_entry(record, RECORD_LENGTH_BYTES, fewest, |bytes| entry.header(bytes))
  }
}
