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

//! The two distinct kinds of one segment record (JSON section 8, RFC 8794 section 11.2.6).

use super::MatroskaDetails;
use super::constants::{
  DATE_UTC_MEMBER, DOCUMENT_TYPE_MEMBER, DOCUMENT_TYPE_MESSAGE, DOCUMENT_TYPE_READ_VERSION_MEMBER,
  DOCUMENT_TYPE_VERSION_MEMBER, FURTHER_SEGMENTS_MEMBER, FURTHER_SEGMENTS_MESSAGE, IDENTIFIER_MESSAGE,
  MUXING_APPLICATION_MEMBER, NEXT_SEGMENT_MEMBER, NOTE_ORDER_MESSAGE, PREVIOUS_SEGMENT_MEMBER, SEGMENT_FAMILIES_MEMBER,
  SEGMENT_UNIQUE_IDENTIFIER_MEMBER, STORED_DURATION_MEMBER, TEXT_MESSAGE, TIMESTAMP_SCALE_MEMBER, TITLE_MEMBER,
  TRACK_ORDER_MESSAGE, TRACKS_MEMBER, UNDECODED_MUXING_APPLICATION_MEMBER, UNDECODED_TITLE_MEMBER,
  UNDECODED_WRITING_APPLICATION_MEMBER, WRITING_APPLICATION_MEMBER,
};
use super::segment::{valid_identifier, valid_text};
use crate::details::{DetailLists, DetailsKind, FormatDetails, read_once, read_value_once, write_value};
use crate::form::{KIND_MESSAGE, ReadAlone};

/// The message of the first of `rules` that does not hold.
pub(super) fn first_fault<const COUNT: usize>(rules: [(bool, &'static str); COUNT]) -> Result<(), &'static str> {
  let broken = rules.into_iter().find(|(holds, _)| !holds);
  broken.map_or(Ok(()), |(_, message)| Err(message))
}

impl DetailsKind for MatroskaDetails {
  const MEMBERS: &'static [&'static str] = &[
    DOCUMENT_TYPE_MEMBER,
    DOCUMENT_TYPE_VERSION_MEMBER,
    DOCUMENT_TYPE_READ_VERSION_MEMBER,
    SEGMENT_UNIQUE_IDENTIFIER_MEMBER,
    PREVIOUS_SEGMENT_MEMBER,
    NEXT_SEGMENT_MEMBER,
    SEGMENT_FAMILIES_MEMBER,
    TIMESTAMP_SCALE_MEMBER,
    STORED_DURATION_MEMBER,
    DATE_UTC_MEMBER,
    TITLE_MEMBER,
    UNDECODED_TITLE_MEMBER,
    MUXING_APPLICATION_MEMBER,
    UNDECODED_MUXING_APPLICATION_MEMBER,
    WRITING_APPLICATION_MEMBER,
    UNDECODED_WRITING_APPLICATION_MEMBER,
    FURTHER_SEGMENTS_MEMBER,
    TRACKS_MEMBER,
  ];

  fn unread() -> Self {
    Self::empty(DetailLists::unread())
  }

  fn check_kind(&self, kind: &str) -> Result<(), &'static str> {
    (self.document_type() == kind)
      .then_some(())
      .ok_or(DOCUMENT_TYPE_MESSAGE)
  }

  fn read_member<'input, Members: serde::de::MapAccess<'input>>(
    &mut self,
    member: crate::form::Member<'_, '_, Members>,
  ) -> Result<(), Members::Error> {
    let Some(member) = self.lists.read_member(member)? else {
      return Ok(());
    };
    match member.name {
      DOCUMENT_TYPE_MEMBER => read_once(&mut self.document_type, DOCUMENT_TYPE_MEMBER, member),
      DOCUMENT_TYPE_VERSION_MEMBER => read_once(&mut self.document_type_version, DOCUMENT_TYPE_VERSION_MEMBER, member),
      DOCUMENT_TYPE_READ_VERSION_MEMBER => read_once(
        &mut self.document_type_read_version,
        DOCUMENT_TYPE_READ_VERSION_MEMBER,
        member,
      ),
      SEGMENT_UNIQUE_IDENTIFIER_MEMBER => read_once(
        &mut self.segment_unique_identifier,
        SEGMENT_UNIQUE_IDENTIFIER_MEMBER,
        member,
      ),
      PREVIOUS_SEGMENT_MEMBER => read_once(&mut self.previous_segment, PREVIOUS_SEGMENT_MEMBER, member),
      NEXT_SEGMENT_MEMBER => read_once(&mut self.next_segment, NEXT_SEGMENT_MEMBER, member),
      SEGMENT_FAMILIES_MEMBER => read_once(&mut self.segment_families, SEGMENT_FAMILIES_MEMBER, member),
      TIMESTAMP_SCALE_MEMBER => read_once(&mut self.timestamp_scale, TIMESTAMP_SCALE_MEMBER, member),
      STORED_DURATION_MEMBER => read_once(&mut self.stored_duration, STORED_DURATION_MEMBER, member),
      DATE_UTC_MEMBER => read_value_once(&mut self.date_utc, DATE_UTC_MEMBER, member),
      UNDECODED_TITLE_MEMBER => read_once(&mut self.undecoded_title, UNDECODED_TITLE_MEMBER, member),
      TITLE_MEMBER => read_once(&mut self.title, TITLE_MEMBER, member),
      UNDECODED_MUXING_APPLICATION_MEMBER => read_once(
        &mut self.undecoded_muxing_application,
        UNDECODED_MUXING_APPLICATION_MEMBER,
        member,
      ),
      MUXING_APPLICATION_MEMBER => read_once(&mut self.muxing_application, MUXING_APPLICATION_MEMBER, member),
      UNDECODED_WRITING_APPLICATION_MEMBER => read_once(
        &mut self.undecoded_writing_application,
        UNDECODED_WRITING_APPLICATION_MEMBER,
        member,
      ),
      WRITING_APPLICATION_MEMBER => read_once(&mut self.writing_application, WRITING_APPLICATION_MEMBER, member),
      FURTHER_SEGMENTS_MEMBER => read_once(&mut self.further_segments, FURTHER_SEGMENTS_MEMBER, member),
      TRACKS_MEMBER => read_once(&mut self.tracks, TRACKS_MEMBER, member),
      _ => Ok(()),
    }
  }

  fn whole(self) -> Result<Self, &'static str> {
    let texts = [
      (self.title(), self.undecoded_title()),
      (self.muxing_application(), self.undecoded_muxing_application()),
      (self.writing_application(), self.undecoded_writing_application()),
    ];
    let mut identifiers = self
      .segment_unique_identifier()
      .into_iter()
      .chain(self.segment_families());
    let has_its_lists = self.lists.is_whole()
      && self.tracks.is_some()
      && self.segment_families.is_some()
      && self.further_segments.is_some();
    let further = self.further_segments();
    let notes = self.tracks().iter().try_fold(0, |prior, track| track.last_note(prior));
    first_fault([
      (has_its_lists, KIND_MESSAGE),
      (texts.into_iter().all(|(text, raw)| valid_text(text, raw)), TEXT_MESSAGE),
      (identifiers.all(valid_identifier), IDENTIFIER_MESSAGE),
      (
        further.is_sorted_by(|first, last| first.position().offset() < last.position().offset()),
        FURTHER_SEGMENTS_MESSAGE,
      ),
      // A stream that is embedded in another needs no entry, so an index can be left out.
      (
        self
          .tracks()
          .is_sorted_by(|first, last| first.stream_index() < last.stream_index()),
        TRACK_ORDER_MESSAGE,
      ),
      (notes.is_some(), NOTE_ORDER_MESSAGE),
    ])?;
    Ok(self)
  }

  fn write_members<Map: serde::ser::SerializeMap>(&self, map: &mut Map) -> Result<(), Map::Error> {
    self.lists.write(map)?;
    map.serialize_entry(DOCUMENT_TYPE_MEMBER, self.document_type())?;
    if let Some(value) = self.document_type_version() {
      map.serialize_entry(DOCUMENT_TYPE_VERSION_MEMBER, value)?;
    }
    if let Some(value) = self.document_type_read_version() {
      map.serialize_entry(DOCUMENT_TYPE_READ_VERSION_MEMBER, value)?;
    }
    if let Some(value) = self.segment_unique_identifier() {
      map.serialize_entry(SEGMENT_UNIQUE_IDENTIFIER_MEMBER, value)?;
    }
    if let Some(value) = self.previous_segment() {
      map.serialize_entry(PREVIOUS_SEGMENT_MEMBER, value)?;
    }
    if let Some(value) = self.next_segment() {
      map.serialize_entry(NEXT_SEGMENT_MEMBER, value)?;
    }
    map.serialize_entry(SEGMENT_FAMILIES_MEMBER, self.segment_families())?;
    if let Some(value) = self.timestamp_scale() {
      map.serialize_entry(TIMESTAMP_SCALE_MEMBER, value)?;
    }
    if let Some(value) = self.stored_duration() {
      map.serialize_entry(STORED_DURATION_MEMBER, value)?;
    }
    write_value(map, DATE_UTC_MEMBER, self.date_utc.as_ref())?;
    if let Some(value) = self.undecoded_title() {
      map.serialize_entry(UNDECODED_TITLE_MEMBER, value)?;
    }
    if let Some(value) = self.title() {
      map.serialize_entry(TITLE_MEMBER, value)?;
    }
    if let Some(value) = self.undecoded_muxing_application() {
      map.serialize_entry(UNDECODED_MUXING_APPLICATION_MEMBER, value)?;
    }
    if let Some(value) = self.muxing_application() {
      map.serialize_entry(MUXING_APPLICATION_MEMBER, value)?;
    }
    if let Some(value) = self.undecoded_writing_application() {
      map.serialize_entry(UNDECODED_WRITING_APPLICATION_MEMBER, value)?;
    }
    if let Some(value) = self.writing_application() {
      map.serialize_entry(WRITING_APPLICATION_MEMBER, value)?;
    }
    map.serialize_entry(FURTHER_SEGMENTS_MEMBER, self.further_segments())?;
    map.serialize_entry(TRACKS_MEMBER, self.tracks())?;
    Ok(())
  }
}

impl serde::Serialize for MatroskaDetails {
  fn serialize<Output: serde::Serializer>(&self, serializer: Output) -> Result<Output::Ok, Output::Error> {
    crate::details::write_details(serializer, self.document_type(), self)
  }
}

impl<'input> ReadAlone<'input> for MatroskaDetails {
  fn read_members<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    match FormatDetails::read_members(deserializer)? {
      FormatDetails::Matroska(segment) | FormatDetails::WebM(segment) => Ok(segment),
      _ => Err(serde::de::Error::custom(KIND_MESSAGE)),
    }
  }
}

impl<'input> serde::Deserialize<'input> for MatroskaDetails {
  fn deserialize<Input: serde::Deserializer<'input>>(deserializer: Input) -> Result<Self, Input::Error> {
    crate::form::read_alone(deserializer)
  }
}
