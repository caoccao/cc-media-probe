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

//! The details and the normalized fields of an H.265 header, and its findings (field guide section 5.1; `api.md`
//! section 11.6): the sequence parameter sets give the fields on which every one that the first picture could activate
//! agrees, the last of each identifier a candidate, once the record alone holds them and all of them were kept,
//! whatever video or picture parameter set was not (the maintainer's choice at the review of revision 250); the
//! configuration record declares the profile, the tier, the level, the bit depth and the chroma format where the sets
//! establish none, but no tier and no level that the specification forbids beside the sets' own; and the first message
//! of each of the two kinds gives the mastering display and the content light level. A malformed header gives no field,
//! and each finding is given once.

use super::conformance::beside;
use super::constants::{
  FIVE_ONES, FORBIDDEN_LENGTH_SIZE, FOUR_ONES, OMITTED_SETS, RECORD_LENGTH_SIZE, RECORD_RESERVED, RECORD_UNREAD_BYTES,
  SIX_ONES,
};
use super::contents::Contents;
use super::declared::declared_values;
use super::finding::H265Finding;
use super::normalized::{content_light_level, mastering_display, set_fields};
use super::parser::{Binding, Format, H265Header};
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Mapped};
use crate::codecs::video::parameter_sets::agreement::{DeclaredValues, add, agreed_fields, joined};
use crate::codecs::{Assembled, AudioHeader, CodecFinding, VideoHeader};
use crate::details::h265::H265ConfigurationRecordValues;
use crate::details::{
  CodecDetails, H265ConfigurationRecordDetails, H265ContentLightLevelDetails, H265Details, H265MasteringDisplayDetails,
  H265SequenceParameterSetDetails,
};
use crate::input::Budget;

/// The details of `header`, read again from its record, `bytes`, its normalized fields, and its findings.
pub(super) fn mapped(
  header: &H265Header,
  ending: &Assembled<H265Header, ()>,
  bytes: &[u8],
  budget: &mut Budget,
) -> Result<Mapped, Limit> {
  let mut findings = Vec::new();
  let contents = Contents::read(header, bytes, &mut findings, budget)?;
  let mut video = VideoHeader::default();
  if *ending == Assembled::UnsupportedVersion {
    findings = vec![CodecFinding::ConfigurationVersionUnsupported];
  } else {
    record_findings(header, &mut findings);
    let declared = declared_values(&header.record, &mut |finding| add(&mut findings, finding));
    let values = &contents.values;
    let omitted = [
      values.omitted_video_parameter_sets,
      values.omitted_sequence_parameter_sets,
      values.omitted_picture_parameter_sets,
    ];
    if omitted.iter().any(Option::is_some) {
      findings.push(OMITTED_SETS);
    }
    if matches!(ending, Assembled::Parsed(_)) {
      video = normalized(header, &contents, declared, &mut findings, budget)?;
    }
  }
  Ok(Mapped {
    audio: AudioHeader::default(),
    video,
    details: details(header, contents),
    findings,
  })
}

/// The normalized fields of a parsed header.
fn normalized(
  header: &H265Header,
  contents: &Contents,
  declared: DeclaredValues,
  findings: &mut Vec<CodecFinding>,
  budget: &mut Budget,
) -> Result<VideoHeader, Limit> {
  let record_only = header.format == Some(Format::ConfigurationRecord(Binding::RecordOnly));
  let candidates = if record_only && contents.values.omitted_sequence_parameter_sets.is_none() {
    let sets = &contents.sequences;
    // Each set's findings were given where it was read.
    let candidates = sets
      .iter()
      .enumerate()
      .filter(|&(index, _)| last_of_identifier(sets, index))
      .map(|(_, set)| set_fields(set.fields(), &mut |_| {}));
    agreed_fields(candidates, findings, |fields| {
      CodecFinding::H265(H265Finding::Disagreement(fields))
    })
  } else {
    findings.push(CodecFinding::H265(H265Finding::CandidatesMissing));
    None
  };
  let sets = candidates.unwrap_or_default();
  let declared = beside(declared, &sets);
  let mut video = joined(sets, declared, budget)?;
  video.mastering_display = contents
    .messages
    .display
    .as_ref()
    // Its finding was given where the message was read.
    .and_then(|display| mastering_display(display, &mut |_| {}));
  video.content_light_level = contents.messages.light.and_then(content_light_level);
  Ok(video)
}

/// Whether the sequence parameter set at `index` is the last of its identifier, which a later one would replace.
fn last_of_identifier(sets: &[H265SequenceParameterSetDetails], index: usize) -> bool {
  let identifier = |set: &H265SequenceParameterSetDetails| set.sequence_parameter_set_identifier();
  let own = sets.get(index).and_then(identifier);
  let mut later = sets.iter().skip(index.saturating_add(1)).map(identifier);
  own.is_none() || later.all(|later| later != own)
}

/// The findings of the record's own fields: reserved runs that are not all ones, the reserved bit of an array that is
/// not 0, `lengthSizeMinusOne` 2, and bytes after the record.
fn record_findings(header: &H265Header, findings: &mut Vec<CodecFinding>) {
  let record: &H265ConfigurationRecordValues = &header.record;
  let reserved = [
    (record.reserved_before_minimum_spatial_segmentation, FOUR_ONES),
    (record.reserved_before_parallelism_type, SIX_ONES),
    (record.reserved_before_chroma_format, SIX_ONES),
    (record.reserved_before_bit_depth_luma, FIVE_ONES),
    (record.reserved_before_bit_depth_chroma, FIVE_ONES),
  ];
  let cleared = |&(value, ones): &(Option<u8>, u8)| value.is_some_and(|value| value != ones);
  if header.reserved_array || reserved.iter().any(cleared) {
    add(findings, RECORD_RESERVED);
  }
  if record.length_size_minus_one == Some(FORBIDDEN_LENGTH_SIZE) {
    add(findings, RECORD_LENGTH_SIZE);
  }
  if header.unread_bytes > 0 {
    add(findings, RECORD_UNREAD_BYTES);
  }
}

/// The details of `header` and what its record holds.
fn details(header: &H265Header, contents: Contents) -> CodecDetails {
  let record = Some(header.record)
    .filter(|record| record.configuration_version.is_some())
    .map(H265ConfigurationRecordDetails::new);
  CodecDetails::H265(H265Details::new(
    contents.values,
    (
      record,
      contents.messages.display.map(H265MasteringDisplayDetails::new),
      contents.messages.light.map(H265ContentLightLevelDetails::new),
    ),
    (contents.arrays, contents.videos, contents.sequences, contents.pictures),
    Vec::new(),
  ))
}

impl BuildDetails for H265Header {
  fn details(&self, bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    Contents::read(self, bytes, &mut Vec::new(), budget).map(|contents| details(self, contents))
  }
}
