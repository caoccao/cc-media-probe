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

//! What a configuration record holds, read again from its bytes as far as the parser read it: the header of each array,
//! the first parameter sets of each kind, as many as the details keep, the others counted, and the two messages of its
//! SEI NAL units; each list reserved once, whole and charged to the retained data (the maintainer's choices at plan
//! Phase 4, task 9).

use super::constants::{
  ARRAY_BYTES, MESSAGES_DISAGREE, RECORD_FIXED_BYTES, SUPPLEMENTAL_MESSAGE, TEMPORAL_IDENTIFIER, UNIT_HEADER_BYTES,
};
use super::message::Messages;
use super::normalized::{mastering_display, picture_findings, set_fields, video_findings};
use super::parser::H265Header;
use super::picture::{Picture, picture};
use super::record::array_header;
use super::sequence::{Sequence, sequence};
use super::unit::{Kind, UnitHeader, header};
use super::video::{Video, video};
use crate::Limit;
use crate::codecs::CodecFinding;
use crate::codecs::reading::reserved;
use crate::codecs::video::parameter_sets::agreement::add;
use crate::codecs::video::parameter_sets::rbsp::{Ending, Rbsp};
use crate::details::h265::constants::{MOST_PICTURE_SETS, MOST_SEQUENCE_SETS, MOST_VIDEO_SETS};
use crate::details::h265::{H265ConfigurationArrayValues, H265Values};
use crate::details::{
  H265ConfigurationArrayDetails, H265ParameterSetOrigin, H265PictureParameterSetDetails,
  H265SequenceParameterSetDetails, H265VideoParameterSetDetails,
};
use crate::input::Budget;
use crate::utilities::ByteReader;

/// One entry of a record, in its order.
enum Entry<'bytes> {
  /// The header of an array.
  Array(H265ConfigurationArrayValues),
  /// A NAL unit, its header and its payload.
  Unit(UnitHeader, &'bytes [u8]),
}

/// The entries of a record that the parser read, in their order, with the set that it found malformed, where one was.
struct Entries<'bytes> {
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
  fn of(header: &H265Header, bytes: &'bytes [u8]) -> Self {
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

/// What a record holds, as the details list it.
pub(super) struct Contents {
  /// The headers of the arrays.
  pub(super) arrays: Vec<H265ConfigurationArrayDetails>,
  /// The video parameter sets kept.
  pub(super) videos: Vec<H265VideoParameterSetDetails>,
  /// The sequence parameter sets kept.
  pub(super) sequences: Vec<H265SequenceParameterSetDetails>,
  /// The picture parameter sets kept.
  pub(super) pictures: Vec<H265PictureParameterSetDetails>,
  /// The sets that are not kept.
  pub(super) values: H265Values,
  /// The two messages.
  pub(super) messages: Messages,
}

/// `count` as the details state it: none where nothing was omitted.
fn omitted(count: usize, most: usize) -> Option<u32> {
  let omitted = u32::try_from(count.saturating_sub(most)).unwrap_or(u32::MAX);
  (omitted > 0).then_some(omitted)
}

impl Contents {
  /// What the record of `header`, `bytes`, holds as far as the parser read it, and the findings of its units, of the
  /// header of a set too short to hold one, and of the messages kept.
  pub(super) fn read(
    header: &H265Header,
    bytes: &[u8],
    findings: &mut Vec<CodecFinding>,
    budget: &mut Budget,
  ) -> Result<Self, Limit> {
    let entries = || Entries::of(header, bytes);
    let count = |wanted: Kind| {
      entries()
        .filter(|entry| matches!(entry, Entry::Unit(unit, _) if unit.kind() == wanted))
        .count()
    };
    let (videos, sequences, pictures) = (count(Kind::Video), count(Kind::Sequence), count(Kind::Picture));
    let mut contents = Self {
      arrays: reserved(usize::from(header.arrays), budget)?,
      videos: reserved(videos.min(MOST_VIDEO_SETS), budget)?,
      sequences: reserved(sequences.min(MOST_SEQUENCE_SETS), budget)?,
      pictures: reserved(pictures.min(MOST_PICTURE_SETS), budget)?,
      values: H265Values {
        omitted_video_parameter_sets: omitted(videos, MOST_VIDEO_SETS),
        omitted_sequence_parameter_sets: omitted(sequences, MOST_SEQUENCE_SETS),
        omitted_picture_parameter_sets: omitted(pictures, MOST_PICTURE_SETS),
        unread_bytes: (header.unread_bytes > 0).then_some(header.unread_bytes),
      },
      messages: Messages::default(),
    };
    for entry in entries() {
      match entry {
        Entry::Array(array) => {
          contents.arrays.push(H265ConfigurationArrayDetails::new(array));
        }
        Entry::Unit(unit, payload) => contents.keep(unit, payload, findings),
      }
    }
    if header.short.is_some_and(UnitHeader::forbidden_temporal) {
      add(findings, TEMPORAL_IDENTIFIER);
    }
    if contents.messages.disagree {
      add(findings, MESSAGES_DISAGREE);
    }
    if let Some(display) = &contents.messages.display {
      mastering_display(display, &mut |finding| add(findings, finding));
    }
    Ok(contents)
  }

  /// Keeps what the unit of `unit` and `payload` gives, a set only while its list has room, with the findings of its
  /// header, of its messages, and of a set's fields, kept or counted.
  fn keep(&mut self, unit: UnitHeader, payload: &[u8], findings: &mut Vec<CodecFinding>) {
    if unit.forbidden_temporal() {
      add(findings, TEMPORAL_IDENTIFIER);
    }
    let mut rbsp = Rbsp::new(payload, Ending::Whole);
    let origin = H265ParameterSetOrigin::ConfigurationRecord;
    // A malformed set, the last that the parser read, gives the fields before its fault.
    match unit.kind() {
      Kind::Video => {
        let mut fields = Video::default();
        let _ = video(&mut rbsp, &mut fields);
        video_findings(&fields, findings);
        if self.videos.len() < MOST_VIDEO_SETS {
          self
            .videos
            .push(H265VideoParameterSetDetails::new(fields.with_origin(origin)));
        }
      }
      Kind::Sequence => {
        let mut fields = Sequence::default();
        let _ = sequence(&mut rbsp, &mut fields);
        // The findings alone: the mapping derives the fields again, one set at a time, so that no list of them takes
        // memory that the budget does not see (the review of revision 247).
        set_fields(&fields, &mut |finding| add(findings, finding));
        if self.sequences.len() < MOST_SEQUENCE_SETS {
          self
            .sequences
            .push(H265SequenceParameterSetDetails::new(fields.with_origin(origin)));
        }
      }
      Kind::Picture => {
        let mut fields = Picture::default();
        let _ = picture(&mut rbsp, &mut fields);
        picture_findings(&fields, findings);
        if self.pictures.len() < MOST_PICTURE_SETS {
          self
            .pictures
            .push(H265PictureParameterSetDetails::new(fields.with_origin(origin)));
        }
      }
      Kind::Supplemental => {
        if self.messages.read(payload).is_err() {
          add(findings, SUPPLEMENTAL_MESSAGE);
        }
      }
      Kind::Other => {}
    }
  }
}
