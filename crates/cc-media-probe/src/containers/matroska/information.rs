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

//! The values of Info and Tracks as the walk reads them, each for the copy that it stands in, and what the copy that
//! was chosen leaves open (RFC 9559 sections 5.1.2 and 5.1.4).

use super::Walk;
use super::constants::{
  AUDIO_TRACK, BUTTONS_TRACK, CODEC_IDENTIFIER, DATA_TRACKS, DATE, DURATION, NEXT_FILENAME, PREVIOUS_FILENAME,
  SEEK_IDENTIFIER, SEEK_POSITION, SEGMENT_FAMILY, SEGMENT_IDENTIFIER, SUBTITLE_TRACK, TIMESTAMP_SCALE, TRACK_NUMBER,
  TRACK_TYPE, TRACK_UNIQUE_IDENTIFIER, VIDEO_TRACK,
};
use super::ebml::constants::{DOCUMENT_TYPE_READ_VERSION, DOCUMENT_TYPE_VERSION};
use super::ebml::{Element, Value, before_null, big_endian};
use super::notices::Notice;
use super::schema::Definition;
use super::schema::constants::{INFORMATION, NEXT_SEGMENT, PREVIOUS_SEGMENT, TRACK_ENTRY};
use crate::completeness::{Part, Reason, ReasonKind};
use crate::details::StoredValue;
use crate::input::{Budget, MATROSKA_FAMILY_CHARGE, Room, Rooms};
use crate::model::Identifier;
use crate::utilities::{encode_bytes, widen};
use crate::{Limit, StreamKind};

pub(super) fn family_charge(family: &Identifier) -> u64 {
  MATROSKA_FAMILY_CHARGE.saturating_add(widen(family.as_str().len()))
}

/// The kind of stream of a `TrackType` (RFC 9559 section 5.1.4.1.3).
fn kind_of(stored_type: u64) -> StreamKind {
  match stored_type {
    VIDEO_TRACK => StreamKind::Video,
    AUDIO_TRACK => StreamKind::Audio,
    SUBTITLE_TRACK => StreamKind::Subtitle,
    BUTTONS_TRACK => StreamKind::Buttons,
    _ if DATA_TRACKS.contains(&stored_type) => StreamKind::Data,
    _ => StreamKind::Unknown,
  }
}

impl Walk {
  pub(super) fn keep(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    element: &Element,
    value: Value<'_>,
  ) -> Result<(), Limit> {
    let identifier = element.entry.definition.identifier;
    let stored = element.end != Some(element.data);
    let group = &mut self.current;
    let room = &mut Rooms::new(room, &mut self.shortfalls);
    match (identifier, value) {
      (DOCUMENT_TYPE_VERSION, Value::Unsigned(number)) => {
        self.details.document_type_version = Some(StoredValue::new(number, stored));
      }
      (DOCUMENT_TYPE_READ_VERSION, Value::Unsigned(number)) => {
        self.details.document_type_read_version = Some(StoredValue::new(number, stored));
      }
      (SEEK_IDENTIFIER, Value::Binary(data)) => self.index.identifier = u32::try_from(big_endian(data)).ok(),
      (SEEK_POSITION, Value::Unsigned(position)) => self.index.position = Some(position),
      (TIMESTAMP_SCALE, Value::Unsigned(scale)) => group.scale = Some(StoredValue::new(scale, stored)),
      (DURATION, Value::Float(duration)) => group.duration = Some(duration),
      (DATE, Value::Signed(date)) => group.date = Some(date),
      (SEGMENT_FAMILY, Value::Binary(bytes)) => {
        budget.giving_way(Some(&mut *room), |budget| budget.try_reserve_one(&mut group.families))?;
        let [text] = group.copies(budget, room, &encode_bytes(bytes), MATROSKA_FAMILY_CHARGE)?;
        group.families.push(Identifier::new(text));
      }
      (SEGMENT_IDENTIFIER, Value::Binary(bytes)) => {
        let [text] = group.copies(budget, room, &encode_bytes(bytes), 0)?;
        group.unique = Some(Identifier::new(text));
      }
      (PREVIOUS_SEGMENT | NEXT_SEGMENT, Value::Binary(bytes)) => {
        // Record a declared link before trying to retain either of its fields. At selection
        // an empty link counts as one omission, even if both the UUID and the filename failed.
        group.link(identifier);
        let [text] = group.copies(budget, room, &encode_bytes(bytes), 0)?;
        group.link(identifier).unique_identifier = Some(Identifier::new(text));
      }
      (CODEC_IDENTIFIER, Value::Text(text)) => group.codec(budget, room, text.as_bytes())?,
      (TRACK_NUMBER | TRACK_UNIQUE_IDENTIFIER, Value::Unsigned(number)) => {
        // One spelling for the details and one for the normalized stream.
        let [text, twin] = group.copies(budget, room, &number.to_string(), 0)?;
        if let Some(track) = group.entries.last_mut() {
          let (field, own) = if identifier == TRACK_NUMBER {
            (&mut track.details.track_number, &mut track.twin.number)
          } else {
            (&mut track.details.track_unique_identifier, &mut track.twin.unique)
          };
          (*field, *own) = (Some(Identifier::new(text)), Some(Identifier::new(twin)));
        }
      }
      (TRACK_TYPE, Value::Unsigned(number)) => {
        if let Some(track) = group.entries.last_mut() {
          track.kind = Some(kind_of(number));
          track.stored_type = Some(number);
        }
      }
      _ => {}
    }
    Ok(())
  }

  /// Keeps a field of UTF-8, whose `payload` it takes over, up to its first null octet (RFC 8794 section 13).
  pub(super) fn keep_text(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    element: &Element,
    payload: Vec<u8>,
  ) -> Result<(), Limit> {
    let identifier = element.entry.definition.identifier;
    let text = before_null(&payload);
    let (length, is_text) = (text.len(), std::str::from_utf8(text).is_ok());
    if matches!(identifier, PREVIOUS_FILENAME | NEXT_FILENAME) {
      self.current.link(identifier);
    }
    let rooms = &mut Rooms::new(&mut *room, &mut self.shortfalls);
    if let Err(limit) = self.current.text(budget, rooms, identifier, (payload, length)) {
      self.current.refused_value(identifier, limit);
    }
    if is_text {
      return Ok(());
    }
    self.warn(budget, room, element.position, Notice::Undecoded)
  }

  /// Takes that the working memory has no room for the text of the element of `definition`. A copy lacks the field
  /// then, while a text of an EBML header says nothing that a report tells.
  pub(super) fn refuse_text(&mut self, definition: &Definition, limit: Limit) {
    if !matches!(definition.parent, INFORMATION | TRACK_ENTRY) {
      return;
    }
    if matches!(definition.identifier, PREVIOUS_FILENAME | NEXT_FILENAME) {
      self.current.link(definition.identifier);
    }
    self.current.refused_value(definition.identifier, limit);
  }

  /// Takes that `element` has no value that it can have. `data` are its bytes, absent where its length alone says so.
  pub(super) fn invalid(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    element: &Element,
    data: Option<&[u8]>,
  ) -> Result<(), Limit> {
    match element.entry.definition.identifier {
      DOCUMENT_TYPE_VERSION => self.header.bad_version = true,
      DOCUMENT_TYPE_READ_VERSION => self.header.bad_read_version = true,
      TIMESTAMP_SCALE => self.current.invalid.scale = true,
      DURATION => {
        self.current.invalid.duration = true;
        self.current.duration = data.and_then(super::ebml::stored_float);
      }
      TRACK_NUMBER | TRACK_UNIQUE_IDENTIFIER | TRACK_TYPE => self.current.spoil_track(),
      CODEC_IDENTIFIER => {
        self.current.spoil_track();
        let rooms = &mut Rooms::new(&mut *room, &mut self.shortfalls);
        if let Err(limit) = self.current.codec(budget, rooms, data.unwrap_or_default()) {
          self.current.refused_value(CODEC_IDENTIFIER, limit);
        }
      }
      _ => {}
    }
    self.warn(budget, room, element.position, Notice::Value)
  }

  /// Records what the chosen copies leave open, once no other can take their place. A copy that was given up leaves
  /// nothing, whatever damaged it or was refused in it (the review of plan revision 307).
  pub(super) fn settle(&mut self, budget: &mut Budget) {
    let damaged = Reason::of_kind(ReasonKind::DamagedStructure);
    let has_no_track = self.tracks.copy.whole && self.tracks.entries.is_empty();
    if self.information.damaged || self.tracks.damaged || has_no_track {
      self.short(budget, &[Part::Discovery], &damaged);
    }
    if self.information.damaged || self.information.invalid.scale || self.information.invalid.duration {
      self.short(budget, &[Part::Timing], &damaged);
    }
    for refused in std::mem::take(&mut self.information.refused).reasons() {
      self.short(budget, &[Part::Discovery], &refused);
    }
    if self.information.unsupported {
      self.unsupported(budget, Part::Discovery);
    }
  }
}
