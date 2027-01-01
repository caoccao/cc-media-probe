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

//! Segment information and links (RFC 9559 sections 5.1.2 and 23.2, RFC 8794 section 9).

use super::MatroskaTrackDetails;
#[cfg(feature = "serde")]
use super::constants::{FURTHER_SEGMENTS_MESSAGE, IDENTIFIER_MESSAGE, LINK_MESSAGE, TEXT_MESSAGE};
#[cfg(feature = "serde")]
use super::form::first_fault;
use crate::details::{Conflict, DetailLists, ExactValue, ObservedBound, SharedDetails, StoredValue};
use crate::form_record::form_record;
use crate::model::{Epoch, FloatingPointValue, Identifier, TimeUnit, UndecodedText, UtcTime};
use crate::source::SourceOffset;

form_record! {
  /// A link declared in segment information. The probe never follows it.
  ///
  /// ```
  /// use cc_media_probe::details::LinkedSegment;
  /// fn name(link: &LinkedSegment) -> Option<&str> { link.filename() }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct LinkedSegment {
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) unique_identifier: Option<Identifier>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) filename: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) undecoded_filename: Option<Box<UndecodedText>>,
  }
  check = LinkedSegment::check_form;
}

/// Whether it has the form of an identifier of a segment. One without a bit set is none, and the details keep it as
/// stored (RFC 9559 section 5.1.2.1; plan Phase 5, task 1).
#[cfg(feature = "serde")]
pub(super) fn valid_identifier(identifier: &Identifier) -> bool {
  crate::form::is_bytes(identifier.as_str(), super::constants::IDENTIFIER_BYTES)
}

/// RFC 8794 section 13 ends the value at the first null octet.
#[cfg(feature = "serde")]
pub(super) fn valid_text(decoded: Option<&str>, undecoded: Option<&UndecodedText>) -> bool {
  decoded.is_none_or(|value| !value.as_bytes().contains(&0))
    && undecoded.is_none_or(|text| {
      decoded.is_none() && text.encoding() == &crate::model::TextEncoding::Utf8 && !text.data().contains(&0)
    })
}

impl LinkedSegment {
  /// The identifier of the segment that the link names, unless it is one that none can have.
  pub(crate) fn permitted_identifier(&self) -> Option<&Identifier> {
    self
      .unique_identifier
      .as_ref()
      .filter(|identifier| !identifier.is_zero())
  }

  /// Whether the link names a segment, by which it has an external reference.
  pub(crate) fn names_a_segment(&self) -> bool {
    self.permitted_identifier().is_some() || self.filename.is_some() || self.undecoded_filename.is_some()
  }

  /// Whether it holds any field.
  pub(crate) fn is_stated(&self) -> bool {
    self.unique_identifier.is_some() || self.names_a_segment()
  }

  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    first_fault([
      (self.is_stated(), LINK_MESSAGE),
      (valid_text(self.filename(), self.undecoded_filename()), TEXT_MESSAGE),
      (
        self.unique_identifier.as_ref().is_none_or(valid_identifier),
        IDENTIFIER_MESSAGE,
      ),
    ])
  }

  /// `PrevUUID` or `NextUUID`, in hexadecimal, as stored. One without a bit set names no segment (RFC 9559 section
  /// 5.1.2.1), so it stands here with a warning and the external reference of the link has no identifier.
  #[must_use]
  pub fn unique_identifier(&self) -> Option<&Identifier> {
    self.unique_identifier.as_ref()
  }

  /// `PrevFilename` or `NextFilename` as stored.
  #[must_use]
  pub fn filename(&self) -> Option<&str> {
    self.filename.as_deref()
  }

  /// Original bytes of the filename when it is invalid UTF-8.
  #[must_use]
  pub fn undecoded_filename(&self) -> Option<&UndecodedText> {
    self.undecoded_filename.as_deref()
  }
}

form_record! {
  /// Another segment preceded by its own EBML header.
  ///
  /// ```
  /// use cc_media_probe::details::FurtherSegment;
  /// fn restart(segment: &FurtherSegment) -> u64 { segment.position().offset() }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct FurtherSegment {
    pub(crate) position: SourceOffset,
  }
  check = FurtherSegment::check_form;
}

impl FurtherSegment {
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let position = self.position();
    (position.source_identifier().value() == 0 && position.logical_offset().is_none() && position.offset() > 0)
      .then_some(())
      .ok_or(FURTHER_SEGMENTS_MESSAGE)
  }

  /// The start of the independent EBML header, in the primary input.
  #[must_use]
  pub fn position(&self) -> &SourceOffset {
    &self.position
  }
}

/// The first segment of a Matroska or WebM input and the identity of its document.
///
/// ```
/// use cc_media_probe::details::{FormatDetails, MatroskaDetails};
/// fn segment(details: &FormatDetails) -> Option<&MatroskaDetails> {
///     match details {
///         FormatDetails::Matroska(segment) | FormatDetails::WebM(segment) => Some(segment),
///         _ => None,
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MatroskaDetails {
  pub(super) lists: DetailLists,
  pub(crate) document_type: Option<String>,
  pub(crate) document_type_version: Option<StoredValue<u64>>,
  pub(crate) document_type_read_version: Option<StoredValue<u64>>,
  pub(crate) segment_unique_identifier: Option<Identifier>,
  pub(crate) previous_segment: Option<LinkedSegment>,
  pub(crate) next_segment: Option<LinkedSegment>,
  pub(crate) segment_families: Option<Vec<Identifier>>,
  pub(crate) timestamp_scale: Option<StoredValue<u64>>,
  pub(crate) stored_duration: Option<FloatingPointValue>,
  pub(crate) date_utc: Option<i64>,
  pub(crate) title: Option<String>,
  pub(crate) undecoded_title: Option<Box<UndecodedText>>,
  pub(crate) muxing_application: Option<String>,
  pub(crate) undecoded_muxing_application: Option<Box<UndecodedText>>,
  pub(crate) writing_application: Option<String>,
  pub(crate) undecoded_writing_application: Option<Box<UndecodedText>>,
  pub(crate) further_segments: Option<Vec<FurtherSegment>>,
  pub(crate) tracks: Option<Vec<MatroskaTrackDetails>>,
}

impl MatroskaDetails {
  /// The segment's quantities that do not fit normalized fields.
  pub(crate) fn retain_exact(&mut self, values: Vec<ExactValue>) {
    self.lists = DetailLists::with_exact_values(values);
  }

  /// Empty slots distinguish a missing list from an empty one while reading JSON.
  pub(super) fn empty(lists: DetailLists) -> Self {
    Self {
      lists,
      document_type: None,
      document_type_version: None,
      document_type_read_version: None,
      segment_unique_identifier: None,
      previous_segment: None,
      next_segment: None,
      segment_families: None,
      timestamp_scale: None,
      stored_duration: None,
      date_utc: None,
      title: None,
      undecoded_title: None,
      muxing_application: None,
      undecoded_muxing_application: None,
      writing_application: None,
      undecoded_writing_application: None,
      further_segments: None,
      tracks: None,
    }
  }

  pub(crate) fn new() -> Self {
    Self {
      segment_families: Some(Vec::new()),
      tracks: Some(Vec::new()),
      further_segments: Some(Vec::new()),
      ..Self::empty(DetailLists::with_exact_values(Vec::new()))
    }
  }

  /// `DocType`, either matroska or webm.
  #[must_use]
  pub fn document_type(&self) -> &str {
    self.document_type.as_deref().unwrap_or_default()
  }

  /// `DocTypeVersion`, including the default for a whole header. A stored 0, which no document can have, stands here
  /// with a warning.
  #[must_use]
  pub fn document_type_version(&self) -> Option<&StoredValue<u64>> {
    self.document_type_version.as_ref()
  }

  /// `DocTypeReadVersion`, the minimum version a reader needs. A stored 0, which no document can have, stands here with
  /// a warning.
  #[must_use]
  pub fn document_type_read_version(&self) -> Option<&StoredValue<u64>> {
    self.document_type_read_version.as_ref()
  }

  /// `SegmentUUID` in hexadecimal, as stored. One without a bit set, which no segment can have, stands here with a
  /// warning.
  #[must_use]
  pub fn segment_unique_identifier(&self) -> Option<&Identifier> {
    self.segment_unique_identifier.as_ref()
  }

  /// The preceding segment named by this segment.
  #[must_use]
  pub fn previous_segment(&self) -> Option<&LinkedSegment> {
    self.previous_segment.as_ref()
  }

  /// The following segment named by this segment.
  #[must_use]
  pub fn next_segment(&self) -> Option<&LinkedSegment> {
    self.next_segment.as_ref()
  }

  /// `SegmentFamily` values in file order.
  #[must_use]
  pub fn segment_families(&self) -> &[Identifier] {
    self.segment_families.as_deref().unwrap_or_default()
  }

  /// `TimestampScale`, the number of nanoseconds in one segment tick. A stored 0, which no segment can have, stands
  /// here with a warning, and the report has no duration then.
  #[must_use]
  pub fn timestamp_scale(&self) -> Option<&StoredValue<u64>> {
    self.timestamp_scale.as_ref()
  }

  /// Duration in segment ticks, with its stored precision. One that is not a number above 0, which no segment can have,
  /// stands here with a warning, and the report has no duration then.
  #[must_use]
  pub fn stored_duration(&self) -> Option<&FloatingPointValue> {
    self.stored_duration.as_ref()
  }

  /// `DateUTC`, nanoseconds since the start of 2001 UTC.
  #[must_use]
  pub fn date_utc(&self) -> Option<i64> {
    self.date_utc
  }

  /// When the segment was created, where `DateUTC` lies in the range of a time.
  pub(crate) fn created(&self) -> Option<UtcTime> {
    let nanoseconds = i128::from(self.date_utc()?);
    UtcTime::after(Epoch::Year2001, nanoseconds, TimeUnit::Nanoseconds)
  }

  /// Title from segment information.
  #[must_use]
  pub fn title(&self) -> Option<&str> {
    self.title.as_deref()
  }

  /// Original bytes of the title when it is invalid UTF-8.
  #[must_use]
  pub fn undecoded_title(&self) -> Option<&UndecodedText> {
    self.undecoded_title.as_deref()
  }

  /// `MuxingApp` from segment information.
  #[must_use]
  pub fn muxing_application(&self) -> Option<&str> {
    self.muxing_application.as_deref()
  }

  /// Original bytes of the muxing application when it is invalid UTF-8.
  #[must_use]
  pub fn undecoded_muxing_application(&self) -> Option<&UndecodedText> {
    self.undecoded_muxing_application.as_deref()
  }

  /// `WritingApp` from segment information.
  #[must_use]
  pub fn writing_application(&self) -> Option<&str> {
    self.writing_application.as_deref()
  }

  /// Original bytes of the writing application when it is invalid UTF-8.
  #[must_use]
  pub fn undecoded_writing_application(&self) -> Option<&UndecodedText> {
    self.undecoded_writing_application.as_deref()
  }

  /// Restart positions of observed subsequent documents. This list may be incomplete.
  #[must_use]
  pub fn further_segments(&self) -> &[FurtherSegment] {
    self.further_segments.as_deref().unwrap_or_default()
  }

  /// Tracks in stream order, including any partial final entry.
  #[must_use]
  pub fn tracks(&self) -> &[MatroskaTrackDetails] {
    self.tracks.as_deref().unwrap_or_default()
  }

  /// The entry for this stream index, when present.
  #[must_use]
  pub fn track(&self, stream_index: usize) -> Option<&MatroskaTrackDetails> {
    self.tracks().iter().find(|track| track.stream_index() == stream_index)
  }
}

impl SharedDetails for MatroskaDetails {
  fn conflicts(&self) -> &[Conflict] {
    self.lists.conflicts()
  }
  fn observed_lower_bounds(&self) -> &[ObservedBound] {
    self.lists.observed_lower_bounds()
  }
  fn exact_values(&self) -> &[ExactValue] {
    self.lists.exact_values()
  }
}
