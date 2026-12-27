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

//! What an H.265 stream's header was read from, as the details list it: the header of each array of its configuration
//! record, the first parameter sets of each kind, as many as the details keep, the others counted, and the two messages
//! of its SEI NAL units, those of the record first, read again from its bytes as far as the parser read it, then those
//! of the stream's own data, which the walk kept, alone where it passed the end of a sequence before its first slice;
//! each list reserved once, whole and charged to the retained data (the maintainer's choices at plan Phase 4, task 9).

use super::activation::Source;
use super::constants::{
  ARRAY_BYTES, MESSAGE_FINDINGS, RECORD_FIXED_BYTES, SUPPLEMENTAL_MESSAGE, TEMPORAL_IDENTIFIER, UNIT_HEADER_BYTES,
};
use super::parser::H265Header;
use super::picture::Picture;
use super::record::array_header;
use super::sequence::Sequence;
use super::storage::{TakeSets, read_set};
use super::unit::{Kind, UnitHeader, header};
use super::video::Video;
use crate::Limit;
use crate::codecs::CodecFinding;
use crate::codecs::reading::reserved;
use crate::codecs::video::parameter_sets::agreement::add;
use crate::codecs::video::parameter_sets::kept::KeptSet;
use crate::codecs::video::parameter_sets::message::Messages;
use crate::codecs::video::parameter_sets::rbsp::Ending;
use crate::details::h265::constants::{MOST_PICTURE_SETS, MOST_SEQUENCE_SETS, MOST_VIDEO_SETS};
use crate::details::h265::{H265ConfigurationArrayValues, H265Values};
use crate::details::{
  H265ConfigurationArrayDetails, H265ParameterSetOrigin, H265PictureParameterSetDetails,
  H265SequenceParameterSetDetails, H265VideoParameterSetDetails,
};
use crate::input::Budget;
use crate::utilities::ByteReader;

/// One entry of a record, in its order.
pub(super) enum Entry<'bytes> {
  /// The header of an array.
  Array(H265ConfigurationArrayValues),
  /// A NAL unit, its header and its payload.
  Unit(UnitHeader, &'bytes [u8]),
}

/// The entries of a record that the parser read, in their order, with the set that it found malformed, where one was.
pub(super) struct Entries<'bytes> {
  reader: ByteReader<'bytes>,
  /// The arrays whose headers are still to give.
  arrays: u8,
  /// The units still to give.
  units: u32,
  /// The units of the array at the reader's place still to give.
  within: u16,
}

impl<'bytes> Entries<'bytes> {
  /// The entries of `header`'s record, `bytes`.
  pub(super) fn of(header: &H265Header, bytes: &'bytes [u8]) -> Self {
    let fixed = bytes.get(RECORD_FIXED_BYTES..).unwrap_or_default();
    Self {
      reader: ByteReader::new(fixed),
      arrays: header.arrays,
      units: header.units.saturating_add(u32::from(header.failed)),
      within: 0,
    }
  }
}

impl<'bytes> Iterator for Entries<'bytes> {
  type Item = Entry<'bytes>;

  fn next(&mut self) -> Option<Entry<'bytes>> {
    if self.within == 0 {
      self.arrays = self.arrays.checked_sub(1)?;
      let bytes = self.reader.take(ARRAY_BYTES).ok()?;
      let array = array_header(
        bytes
          .iter()
          .fold(0, |value: u64, &byte| value.wrapping_shl(u8::BITS) | u64::from(byte)),
      );
      self.within = array.number_of_units;
      return Some(Entry::Array(array));
    }
    self.units = self.units.checked_sub(1)?;
    self.within = self.within.saturating_sub(1);
    let length = self.reader.big_endian::<u16>().ok()?;
    let unit = self.reader.take(usize::from(length)).ok()?;
    let (first, payload) = unit.split_at_checked(UNIT_HEADER_BYTES)?;
    Some(Entry::Unit(header(first).ok().flatten()?, payload))
  }
}

/// What a header was read from, as the details list it.
pub(super) struct Contents {
  /// The headers of the record's arrays.
  pub(super) arrays: Vec<H265ConfigurationArrayDetails>,
  /// The video parameter sets kept.
  pub(super) videos: Vec<H265VideoParameterSetDetails>,
  /// The sequence parameter sets kept.
  pub(super) sequences: Vec<H265SequenceParameterSetDetails>,
  /// The picture parameter sets kept.
  pub(super) pictures: Vec<H265PictureParameterSetDetails>,
  /// The sets that are not kept, and the other counts.
  pub(super) values: H265Values,
  /// The two messages.
  pub(super) messages: Messages,
  /// The findings of the units, of the sets and of the messages, each once.
  pub(super) findings: Vec<CodecFinding>,
  /// Where the sets being taken were read.
  origin: H265ParameterSetOrigin,
}

/// The sets counted without being kept: those of the `read` sets that a source holds beyond `most`, with the `omitted`
/// that its walk counted; none where nothing was.
fn omitted(read: usize, most: usize, omitted: u32) -> Option<u32> {
  let beyond = u32::try_from(read.saturating_sub(most)).unwrap_or(u32::MAX);
  Some(beyond.saturating_add(omitted)).filter(|&count| count > 0)
}

/// A list with room for the sets that the source holds, as many as the details keep.
fn room<Item: 'static>(read: usize, most: usize, budget: &mut Budget) -> Result<Vec<Item>, Limit> {
  reserved(read.min(most), budget)
}

impl Contents {
  /// What `source` holds, with the findings of its units, of the header of a set of the record too short to hold one,
  /// and of the messages kept.
  pub(super) fn read(source: &Source<'_>, budget: &mut Budget) -> Result<Self, Limit> {
    let entries = || {
      source
        .record
        .into_iter()
        .flat_map(|(header, bytes)| Entries::of(header, bytes))
    };
    let recorded = |wanted: Kind| {
      entries()
        .filter(|entry| matches!(entry, Entry::Unit(unit, _) if unit.kind() == wanted))
        .count()
    };
    let own = source.walk.map(|walk| &walk.sets);
    let kept = own.map_or((0, 0, 0), |sets| {
      (
        sets.videos.sets().len(),
        sets.sequences.sets().len(),
        sets.pictures.sets().len(),
      )
    });
    let counted = own.map_or((0, 0, 0), |sets| {
      (sets.videos.omitted, sets.sequences.omitted, sets.pictures.omitted)
    });
    let (videos, sequences, pictures) = (
      recorded(Kind::Video).saturating_add(kept.0),
      recorded(Kind::Sequence).saturating_add(kept.1),
      recorded(Kind::Picture).saturating_add(kept.2),
    );
    let arrays = source.record.map_or(0, |(header, _)| header.arrays);
    let unread_bytes = source.record.map_or(0, |(header, _)| header.unread_bytes);
    let slices = source.walk.map_or(0, |walk| walk.slices);
    let mut contents = Self {
      arrays: reserved(usize::from(arrays), budget)?,
      videos: room(videos, MOST_VIDEO_SETS, budget)?,
      sequences: room(sequences, MOST_SEQUENCE_SETS, budget)?,
      pictures: room(pictures, MOST_PICTURE_SETS, budget)?,
      values: H265Values {
        omitted_video_parameter_sets: omitted(videos, MOST_VIDEO_SETS, counted.0),
        omitted_sequence_parameter_sets: omitted(sequences, MOST_SEQUENCE_SETS, counted.1),
        omitted_picture_parameter_sets: omitted(pictures, MOST_PICTURE_SETS, counted.2),
        slices_passed_over: Some(slices).filter(|&slices| slices > 0),
        unread_bytes: Some(unread_bytes).filter(|&count| count > 0),
      },
      messages: Messages::default(),
      findings: Vec::new(),
      origin: H265ParameterSetOrigin::ConfigurationRecord,
    };
    for entry in entries() {
      match entry {
        Entry::Array(array) => contents.arrays.push(H265ConfigurationArrayDetails::new(array)),
        Entry::Unit(unit, payload) => contents.take(unit, payload),
      }
    }
    let short = source.record.and_then(|(header, _)| header.short);
    if short.is_some_and(UnitHeader::forbidden_temporal) {
      contents.add(TEMPORAL_IDENTIFIER);
    }
    if let Some(walk) = source.walk {
      contents.walked(walk);
    }
    contents.judge_messages();
    Ok(contents)
  }

  /// Adds the findings of the messages held.
  fn judge_messages(&mut self) {
    let messages = self.messages;
    messages.findings(&MESSAGE_FINDINGS, &mut |finding| self.add(finding));
  }

  /// Adds `finding` once.
  pub(super) fn add(&mut self, finding: CodecFinding) {
    add(&mut self.findings, finding);
  }

  /// Takes what the record's unit of `unit` and `payload` gives, with the findings of its header and of its messages.
  fn take(&mut self, unit: UnitHeader, payload: &[u8]) {
    if unit.forbidden_temporal() {
      self.add(TEMPORAL_IDENTIFIER);
    }
    if unit.kind() == Kind::Supplemental && self.messages.read(payload).is_err() {
      self.add(SUPPLEMENTAL_MESSAGE);
    }
    // A malformed set, the last that the parser read, gives the fields before its fault.
    let _ = read_set(unit, payload, Ending::Whole, self);
  }

  /// Takes what the walk of the stream's own data kept, with the findings that it noted.
  fn walked(&mut self, walk: &H265Header) {
    self.origin = H265ParameterSetOrigin::Sample;
    let sets = &walk.sets;
    sets.videos.sets().iter().for_each(|set| self.video(set));
    sets.sequences.sets().iter().for_each(|set| self.sequence(set));
    sets
      .pictures
      .sets()
      .iter()
      .for_each(|kept| self.picture(&kept.set, kept.temporal));
    sets.findings().for_each(|finding| self.add(finding));
    if let Some(ended) = &walk.ended_messages {
      // The record's messages and the stream's before the end of their pictures give way, and their findings stand.
      self.messages.join(ended);
      self.judge_messages();
      self.messages = walk.messages.kept;
    } else {
      self.messages.join(&walk.messages.kept);
    }
  }
}

/// Adds `item` to `list` where it has room for it, `most` items at most.
fn within<Item>(list: &mut Vec<Item>, most: usize, item: Item) {
  if list.len() < most {
    list.push(item);
  }
}

impl Contents {
  /// Where `set` was read, its findings given, kept or not.
  fn judged(&mut self, set: &impl KeptSet) -> H265ParameterSetOrigin {
    set.findings(&mut |finding| self.add(finding));
    self.origin.clone()
  }
}

/// The details keep a set while their list has room, with the findings of its fields, kept or not.
impl TakeSets for Contents {
  fn video(&mut self, set: &Video) {
    let details = H265VideoParameterSetDetails::new(set.with_origin(self.judged(set)));
    within(&mut self.videos, MOST_VIDEO_SETS, details);
  }

  fn sequence(&mut self, set: &Sequence) {
    let details = H265SequenceParameterSetDetails::new(set.with_origin(self.judged(set)));
    within(&mut self.sequences, MOST_SEQUENCE_SETS, details);
  }

  fn picture(&mut self, set: &Picture, _temporal: u8) {
    let details = H265PictureParameterSetDetails::new(set.with_origin(self.judged(set)));
    within(&mut self.pictures, MOST_PICTURE_SETS, details);
  }
}
