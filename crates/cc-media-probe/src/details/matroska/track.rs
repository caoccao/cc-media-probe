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

//! Track identity in a `TrackEntry` (RFC 9559 section 5.1.4.1).

use crate::form_record::form_record;
use crate::model::Identifier;
use crate::model::UndecodedText;

form_record! {
  /// Identity fields of one `TrackEntry`, in file order. Any field may be missing in a partial entry.
  ///
  /// ```
  /// use cc_media_probe::details::MatroskaTrackDetails;
  ///
  /// fn codec(track: &MatroskaTrackDetails) -> Option<&str> {
  ///     track.codec_identifier()
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct MatroskaTrackDetails {
    pub(crate) stream_index: usize,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) track_number: Option<Identifier>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) track_unique_identifier: Option<Identifier>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) codec_identifier: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) codec_name: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) undecoded_codec_name: Option<Box<UndecodedText>>,
  }
  check = MatroskaTrackDetails::check_form;
}

impl MatroskaTrackDetails {
  /// The zero-based stream index of the report.
  #[must_use]
  pub fn stream_index(&self) -> usize {
    self.stream_index
  }

  /// `TrackNumber`, as used in blocks.
  #[must_use]
  pub fn track_number(&self) -> Option<u64> {
    self.track_number.as_ref()?.as_str().parse().ok()
  }

  /// `TrackUID` in canonical decimal.
  #[must_use]
  pub fn track_unique_identifier(&self) -> Option<&Identifier> {
    self.track_unique_identifier.as_ref()
  }

  /// `CodecID` without trailing padding.
  #[must_use]
  pub fn codec_identifier(&self) -> Option<&str> {
    self.codec_identifier.as_deref()
  }

  /// `CodecName`, where stated.
  #[must_use]
  pub fn codec_name(&self) -> Option<&str> {
    self.codec_name.as_deref()
  }

  /// Original bytes of the codec name when it is invalid UTF-8.
  #[must_use]
  pub fn undecoded_codec_name(&self) -> Option<&UndecodedText> {
    self.undecoded_codec_name.as_deref()
  }

  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    if !super::segment::valid_text(self.codec_name(), self.undecoded_codec_name())
      || !self
        .codec_identifier()
        .is_none_or(crate::model::RawCodecIdentifier::valid_matroska)
    {
      return Err(crate::form::KIND_MESSAGE);
    }
    for number in [&self.track_number, &self.track_unique_identifier]
      .into_iter()
      .flatten()
    {
      if !matches!(crate::form::canonical::<u64>(number.as_str()), Some(1..)) {
        return Err(crate::form::KIND_MESSAGE);
      }
    }
    Ok(())
  }
}
