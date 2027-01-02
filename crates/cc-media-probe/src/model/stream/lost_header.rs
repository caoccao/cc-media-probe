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

//! What a stream holds of its codec header, and what is left where the report could not keep it (`api.md` section
//! 5.4, "A header that the report cannot keep"). The report keeps the codec details and the normalized fields that a
//! header gives whole or not at all, so a stream whose header it could not keep has no codec details and no field of
//! the provenance `bitstream`, while what its container declares of it stands. The review of revision 244 of plan
//! Phase 4, task 8, read such a stream with its codec details.

use super::Stream;
use super::constants::{
  BITSTREAM_STATE_MESSAGE, EXACT_BESIDE_FIELD_MESSAGE, EXACT_STREAM_MESSAGE, IMMERSIVE_ORDER_MESSAGE,
};
use crate::completeness::{HeaderState, Identification, Reason};
use crate::details::channels::Kinds;
use crate::details::{CodecDetails, ExactValue};
use crate::form::HeaderGiven;
use crate::model::{MasteringDisplay, Provenance, VideoInformation};
use crate::{Codec, Limit};

impl Stream {
  /// Whether the stream holds what only its codec header gives: codec details, or a normalized field of the
  /// provenance `bitstream`, or the embedded alpha flag (field guide section 3.4).
  pub(crate) fn holds_its_header(&self) -> bool {
    self.codec_details().is_some() || self.has_bitstream_fields()
  }

  /// A malformed prefix can keep its details even though none of its normalized fields survived.
  fn has_bitstream_fields(&self) -> bool {
    self.header_given() || self.codec().header_given() || self.has_media_bitstream_fields()
  }

  /// Only the kind-specific records depend on the stream's classification. A damaged
  /// declaration can still identify a codec and preserve its own header fields.
  fn has_media_bitstream_fields(&self) -> bool {
    self.video().is_some_and(video_given)
      || self.audio().is_some_and(HeaderGiven::header_given)
      || self.subtitle().is_some_and(HeaderGiven::header_given)
  }

  /// Only intact syntax can supply a normalized bitstream value (API section 5.4). With a newer
  /// status, any such claim requires an eligible header for all precedence checks (JSON section 8).
  /// Without a claim, exact evidence alone leaves eligibility open. Each rule has a message of its own (the review of plan
  /// revision 360).
  pub(super) fn check_header_fields(&self) -> Result<(), &'static str> {
    let eligible = self.header_is_eligible();
    if !eligible && self.has_bitstream_fields() {
      return Err(BITSTREAM_STATE_MESSAGE);
    }
    // The order of known immersive kinds belongs to the normalized signal, even if the
    // header version or state is unfamiliar (JSON guide section 7.5).
    if (matches!(self.codec().codec(), Some(Codec::Ac4 | Codec::TrueHd))
      || matches!(
        self.codec_details(),
        Some(CodecDetails::Ac4(_) | CodecDetails::TrueHd(_))
      ))
      && let Some(audio) = self.audio()
      && matches!(audio.immersive_provenance(), Some(Provenance::Bitstream))
      && let Some(claim) = audio.immersive()
      && !Kinds::claimed(claim).agrees(claim)
    {
      return Err(IMMERSIVE_ORDER_MESSAGE);
    }
    self
      .codec_details()
      .map_or(Ok(()), |details| self.check_exact_values(details, eligible))
  }

  /// Whether the header is one that gives normalized values, of a known state or, beside such a value, of a newer one.
  fn header_is_eligible(&self) -> bool {
    match self.header_status().state() {
      HeaderState::Parsed | HeaderState::PartiallyParsedByDesign | HeaderState::PartiallyParsedForLackOfBytes => true,
      _ => self.is_of_a_newer_state() && self.has_bitstream_fields(),
    }
  }

  /// Whether the header state, or what it identifies, is of a newer version.
  fn is_of_a_newer_state(&self) -> bool {
    let status = self.header_status();
    matches!(status.state(), HeaderState::Unrecognized(_))
      || matches!(status.identification(), Some(Identification::Unrecognized(_)))
  }

  /// Checks that this version takes each value of the stream from the source that the stream names: an origin that the
  /// field has here, a codec that gives the exact value, and a retained header that gives the normalized one, whose
  /// fields the parser of this version gives together. The next encodings of its declarations are those of one track. A
  /// later version can read a value from a source that this one does not, and more of a header, so the reader asks none
  /// of it (JSON guide section 9).
  #[cfg(cc_media_probe_repository)]
  pub(crate) fn check_consistency(&self) -> Result<(), &'static str> {
    self.video().map_or(Ok(()), VideoInformation::check_origins)?;
    self
      .audio()
      .map_or(Ok(()), crate::model::AudioInformation::check_origins)?;
    self
      .codec_details()
      .map_or(Ok(()), |details| self.check_details(details))?;
    self
      .protection()
      .map_or(Ok(()), crate::model::Protection::check_consistency)?;
    let may_be_parsed = self.header_status().is_parsed() || self.is_of_a_newer_state();
    if !self.has_media_bitstream_fields() || self.codec_fields_fit(may_be_parsed) {
      Ok(())
    } else {
      Err(crate::consistency::EVIDENCE_MESSAGE)
    }
  }

  /// Checks the retained header by itself and beside the state, the codec and the chroma format of the stream. A prefix
  /// that proves damage gives no value of the bitstream, even beside a state of a newer version, and an oversized FFV1
  /// factor withholds the whole format, including where its exponent alone was kept (consistency check, sections 4 and
  /// 8).
  #[cfg(cc_media_probe_repository)]
  fn check_details(&self, details: &CodecDetails) -> Result<(), &'static str> {
    details.check_alone()?;
    details.check_beside(self.header_status(), self.codec().codec())?;
    let has_chroma = self.video().and_then(VideoInformation::chroma_format).is_some();
    let is_withheld = has_chroma && details.withholds_chroma_format() && self.header_is_eligible();
    if is_withheld || (details.proves_malformed() && self.has_bitstream_fields()) {
      Err(crate::consistency::EVIDENCE_MESSAGE)
    } else {
      Ok(())
    }
  }

  /// Exact codec evidence is always of the stream whose header it comes from, whatever its field, even when another
  /// source wins. The exact value of an oversized FFV1 factor withholds the whole format (JSON guide sections 8 and
  /// 8.10).
  fn check_exact_values(&self, details: &CodecDetails, eligible: bool) -> Result<(), &'static str> {
    let values = details.exact_values();
    if values.iter().any(|exact| exact.stream() != Some(self.index())) {
      return Err(EXACT_STREAM_MESSAGE);
    }
    let excludes_chroma = eligible && self.video().and_then(VideoInformation::chroma_format).is_some();
    let conflicts = |exact: &ExactValue| match exact.field() {
      crate::details::pcm::constants::RATE_FIELD => {
        eligible && self.audio().is_some_and(|audio| audio.sample_rate().is_some())
      }
      crate::details::av1::constants::FRAME_RATE_FIELD => {
        matches!(
          self.video().and_then(VideoInformation::frame_rate_provenance),
          Some(Provenance::Bitstream)
        )
      }
      field if crate::details::ffv1::constants::SUBSAMPLING_FIELDS.contains(&field) => excludes_chroma,
      _ => false,
    };
    if values.iter().any(conflicts) {
      return Err(EXACT_BESIDE_FIELD_MESSAGE);
    }
    Ok(())
  }

  /// Whether the header's own state says that the report could not keep what the header gave: one read as far as this
  /// version reads it, partially parsed for the retained data, which ends no header's search. The working memory can
  /// end a search too, so a state that names it does not tell.
  pub(crate) fn lost_its_header(&self) -> bool {
    let status = self.header_status();
    matches!(status.state(), HeaderState::PartiallyParsedForLackOfBytes)
      && status.reason().and_then(Reason::exhausted_limit) == Some(&Limit::RetainedData)
  }
}

/// Embedded alpha comes only from the header, even when false. Supplemental alpha comes from the container
/// (field guide section 3.4). The other fields carry their origin.
fn video_given(video: &VideoInformation) -> bool {
  video.embedded_alpha().is_some()
    || video.header_given()
    || video.color().is_some_and(HeaderGiven::header_given)
    || video.mastering_display().is_some_and(mastering_given)
    || video.content_light_level().is_some_and(HeaderGiven::header_given)
}

/// Whether a codec header gave a luminance or a coordinate of the mastering display.
fn mastering_given(display: &MasteringDisplay) -> bool {
  let points = [display.red(), display.green(), display.blue(), display.white_point()];
  display.header_given() || points.into_iter().flatten().any(HeaderGiven::header_given)
}
