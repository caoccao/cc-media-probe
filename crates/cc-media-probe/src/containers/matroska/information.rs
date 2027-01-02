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
  CODEC_IDENTIFIER, CODEC_NAME, CODEC_PRIVATE, DATE, DURATION, IDENTITIES, NEXT_FILENAME, PREVIOUS_FILENAME,
  SEEK_IDENTIFIER, SEEK_POSITION, SEGMENT_FAMILY, SEGMENT_IDENTIFIER, TRACK_NUMBER, TRACK_TYPE,
  TRACK_UNIQUE_IDENTIFIER,
};
use super::ebml::constants::{DOCUMENT_TYPE_READ_VERSION, DOCUMENT_TYPE_VERSION};
use super::ebml::{Element, Value, ValueFault, before_null, big_endian, stored_value};
use super::notices::Notice;
use super::schema::Definition;
use super::schema::constants::{
  FLAG_COMMENTARY, FLAG_DEFAULT, FLAG_ENABLED, FLAG_FORCED, FLAG_HEARING_IMPAIRED, FLAG_LACING, FLAG_ORIGINAL,
  FLAG_TEXT_DESCRIPTIONS, FLAG_VISUAL_IMPAIRED, INFORMATION, NEXT_SEGMENT, PREVIOUS_SEGMENT, TIMESTAMP_SCALE,
  TRACK_ENTRY,
};
use super::staging::Group;
use crate::Limit;
use crate::completeness::{Part, Reason, ReasonKind};
use crate::details::StoredValue;
use crate::input::{Budget, MATROSKA_FAMILY_CHARGE, Room, Rooms};
use crate::model::Identifier;
use crate::utilities::{encode_bytes, widen};

pub(super) fn family_charge(family: &Identifier) -> u64 {
  MATROSKA_FAMILY_CHARGE.saturating_add(widen(family.as_str().len()))
}

impl Definition {
  /// The walker and the report reader use the same boundary between
  /// implemented track fields and fields left for a later task.
  pub(crate) fn defers_track_field(&self, is_flag: bool) -> bool {
    self.parent == TRACK_ENTRY
      && !is_flag
      && !IDENTITIES.contains(&self.identifier)
      && !matches!(self.identifier, CODEC_NAME | CODEC_PRIVATE)
  }
}

impl Group {
  pub(super) fn track_flag(&mut self, identifier: u32) -> Option<&mut Option<StoredValue<u64>>> {
    let track = &mut self.entries.last_mut()?.details;
    Some(match identifier {
      FLAG_ENABLED => &mut track.flag_enabled,
      FLAG_DEFAULT => &mut track.flag_default,
      FLAG_FORCED => &mut track.flag_forced,
      FLAG_HEARING_IMPAIRED => &mut track.flag_hearing_impaired,
      FLAG_VISUAL_IMPAIRED => &mut track.flag_visual_impaired,
      FLAG_TEXT_DESCRIPTIONS => &mut track.flag_text_descriptions,
      FLAG_ORIGINAL => &mut track.flag_original,
      FLAG_COMMENTARY => &mut track.flag_commentary,
      FLAG_LACING => &mut track.flag_lacing,
      _ => return None,
    })
  }
}

impl Walk {
  /// Keeps `value`, which `element` stores, and which can be one that it cannot have: the details have it all the same,
  /// and no field of the common model does (plan Phase 5, task 1; the review of plan revision 312).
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
        // A link that names a segment is told ahead of any try to keep its fields, so that the copy which is chosen
        // counts it once where neither the UUID nor the filename was kept. An identifier without a bit set names none
        // (RFC 9559 section 5.1.2.1).
        if bytes.iter().any(|byte| *byte != 0) {
          group.name_a_segment(identifier);
        }
        let [text] = group.copies(budget, room, &encode_bytes(bytes), 0)?;
        group.link_to(identifier, Identifier::new(text));
      }
      (CODEC_IDENTIFIER, Value::Text(text)) => group.codec(budget, room, text.as_bytes())?,
      (CODEC_IDENTIFIER, Value::Binary(bytes)) => group.codec(budget, room, bytes)?,
      (TRACK_NUMBER | TRACK_UNIQUE_IDENTIFIER, Value::Unsigned(number)) => {
        if identifier == TRACK_NUMBER {
          group.take_number(number, element.position);
        }
        group.number(budget, room, identifier, number)?;
      }
      (TRACK_TYPE, Value::Unsigned(number)) => {
        if let Some(track) = group.entries.last_mut() {
          track.details.track_type = Some(number);
        }
      }
      (_, Value::Unsigned(number)) => {
        if let Some(flag) = group.track_flag(identifier) {
          // An empty unsigned element without a default explicitly states zero (RFC 8794 section 7.2).
          *flag = Some(StoredValue::new(
            number,
            stored || element.entry.definition.default.is_none(),
          ));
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
    let Definition { identifier, name, .. } = *element.entry.definition;
    let text = before_null(&payload);
    let (length, is_text) = (text.len(), std::str::from_utf8(text).is_ok());
    if matches!(identifier, PREVIOUS_FILENAME | NEXT_FILENAME) {
      self.current.name_a_segment(identifier);
    }
    let rooms = &mut Rooms::new(&mut *room, &mut self.shortfalls);
    if let Err(limit) = self.current.text(budget, rooms, identifier, (payload, length)) {
      self.current.refused_value(identifier, limit);
    }
    if is_text {
      return Ok(());
    }
    self.warn(budget, room, element.position, Notice::Undecoded(name))
  }

  /// Takes that the working memory has no room for the text of the element of `definition`. A copy lacks the field
  /// then, while a text of an EBML header says nothing that a report tells.
  pub(super) fn refuse_text(&mut self, definition: &Definition, limit: Limit) {
    if !matches!(definition.parent, INFORMATION | TRACK_ENTRY) {
      return;
    }
    if matches!(definition.identifier, PREVIOUS_FILENAME | NEXT_FILENAME) {
      self.current.name_a_segment(definition.identifier);
    }
    self.current.refused_value(definition.identifier, limit);
  }

  /// Takes that `element` has no value that it can have, for `fault`. `data` are its bytes, which the details keep as
  /// they are, and absent where its length alone says so, since nothing holds them then (plan Phase 5, task 1). The
  /// warning names the element and the rule that it breaks (`docs/guide/fields.md` section 2).
  pub(super) fn invalid(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    element: &Element,
    (fault, data): (ValueFault, Option<&[u8]>),
  ) -> Result<(), Limit> {
    let definition = element.entry.definition;
    match definition.identifier {
      DOCUMENT_TYPE_VERSION => self.header.bad_version = true,
      DOCUMENT_TYPE_READ_VERSION => self.header.bad_read_version = true,
      TIMESTAMP_SCALE => self.current.invalid.scale = true,
      DURATION => self.current.invalid.duration = true,
      TRACK_NUMBER | TRACK_UNIQUE_IDENTIFIER | TRACK_TYPE | CODEC_IDENTIFIER => self.current.spoil_track(),
      identifier if self.current.track_flag(identifier).is_some() => self.current.spoil_track(),
      _ => {}
    }
    if let Some(value) = data.and_then(|data| stored_value(definition, data))
      && let Err(limit) = self.keep(budget, room, element, value)
    {
      self.current.refused_value(definition.identifier, limit);
    }
    self.warn(
      budget,
      room,
      element.position,
      Notice::Value(definition, element.standing, fault),
    )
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
