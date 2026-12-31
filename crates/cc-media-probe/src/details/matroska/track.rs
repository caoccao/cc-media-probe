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

//! Track identity, flags and element versions in a `TrackEntry` (RFC 9559 section 5.1.4.1). One that stores a
//! value that it cannot have keeps it here, and the normalized stream has none for it (plan Phase 5, task 1; the review
//! of plan revision 312).

use super::ElementVersionNote;
use crate::constants::{AUDIO_TRACK, BUTTONS_TRACK, DATA_TRACKS, SUBTITLE_TRACK, VIDEO_TRACK};
use crate::details::StoredValue;
use crate::form_record::form_record;
use crate::model::Identifier;
use crate::model::UndecodedText;
use crate::{Codec, StreamKind};

/// The kind of a stream whose track states none, by its codec (`docs/guide/fields.md` section 3).
pub(crate) fn kind_of_codec(codec: Option<&Codec>) -> StreamKind {
  codec.and_then(Codec::kind).unwrap_or(StreamKind::Unknown)
}

form_record! {
  /// Identity, flags and version notes of one `TrackEntry`. An omitted mandatory flag takes its default only in a complete entry.
  /// A forbidden value has a warning and stands here alone.
  ///
  /// ```
  /// use cc_media_probe::details::MatroskaTrackDetails;
  ///
  /// fn codec(track: &MatroskaTrackDetails) -> Option<&str> {
  ///     track.codec_identifier()
  /// }
  ///
  /// fn stored_default(track: &MatroskaTrackDetails) -> Option<u64> {
  ///     track.flag_default().filter(|flag| flag.is_stored()).map(|flag| *flag.value())
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct MatroskaTrackDetails {
    pub(crate) stream_index: usize,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) track_number: Option<Identifier>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) track_unique_identifier: Option<Identifier>,
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_decimal",
        deserialize_with = "crate::form::read_optional_decimal"
      )
    )]
    pub(crate) track_type: Option<u64>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) codec_identifier: Option<String>,
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::form::write_optional_bytes",
        deserialize_with = "crate::form::read_optional_bytes"
      )
    )]
    pub(crate) codec_identifier_data: Option<Vec<u8>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) codec_name: Option<String>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) undecoded_codec_name: Option<Box<UndecodedText>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_enabled: Option<StoredValue<u64>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_default: Option<StoredValue<u64>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_forced: Option<StoredValue<u64>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_hearing_impaired: Option<StoredValue<u64>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_visual_impaired: Option<StoredValue<u64>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_text_descriptions: Option<StoredValue<u64>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_original: Option<StoredValue<u64>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_commentary: Option<StoredValue<u64>>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub(crate) flag_lacing: Option<StoredValue<u64>>,
    pub(crate) version_notes: Vec<ElementVersionNote>,
  }
  check = MatroskaTrackDetails::check_form;
}

impl MatroskaTrackDetails {
  /// Version decisions for elements visited in this entry, in file order. A storage
  /// limit can prevent retention independently of the corresponding diagnostics.
  ///
  /// ```
  /// use cc_media_probe::details::MatroskaTrackDetails;
  ///
  /// fn discarded(track: &MatroskaTrackDetails) -> usize {
  ///     track.version_notes().iter().filter(|note| note.is_discarded()).count()
  /// }
  /// ```
  #[must_use]
  pub fn version_notes(&self) -> &[ElementVersionNote] {
    &self.version_notes
  }

  /// The zero-based stream index of the report.
  #[must_use]
  pub fn stream_index(&self) -> usize {
    self.stream_index
  }

  /// `TrackNumber`, as used in blocks. The stored value 0, which no track can have (RFC 9559 section 5.1.4.1.1), stands
  /// here with a warning, and the stream has no `native_identifier` then.
  ///
  /// ```
  /// use cc_media_probe::details::MatroskaTrackDetails;
  ///
  /// fn number_in_blocks(track: &MatroskaTrackDetails) -> Option<u64> {
  ///     track.track_number().filter(|number| *number > 0)
  /// }
  /// ```
  #[must_use]
  pub fn track_number(&self) -> Option<u64> {
    self.track_number.as_ref()?.as_str().parse().ok()
  }

  /// `TrackUID` in canonical decimal. The stored value 0, which no track can have (RFC 9559 section 5.1.4.1.2), stands
  /// here with a warning, and the stream has no `unique_identifier` then.
  #[must_use]
  pub fn track_unique_identifier(&self) -> Option<&Identifier> {
    self.track_unique_identifier.as_ref()
  }

  /// `TrackType` as stored, which gives the stream its kind (RFC 9559 section 5.1.4.1.3): a type that this version does
  /// not know too, and with a warning the value 0, which no track can have and which gives no kind.
  ///
  /// ```
  /// use cc_media_probe::details::MatroskaTrackDetails;
  ///
  /// /// The `TrackType` of a track of metadata.
  /// const METADATA: u64 = 33;
  ///
  /// fn is_metadata(track: &MatroskaTrackDetails) -> bool {
  ///     track.track_type() == Some(METADATA)
  /// }
  /// ```
  #[must_use]
  pub fn track_type(&self) -> Option<u64> {
    self.track_type
  }

  /// `CodecID` without trailing padding, with U+FFFD for each byte that is not printable ASCII, which it cannot hold
  /// (RFC 8794 section 7.4). `codec_identifier_data` has the bytes of such a one.
  #[must_use]
  pub fn codec_identifier(&self) -> Option<&str> {
    self.codec_identifier.as_deref()
  }

  /// The bytes of a `CodecID` that holds others than printable ASCII, as stored, ahead of the first null octet, which
  /// ends it. A sound `CodecID` has none, since its text is its bytes.
  ///
  /// ```
  /// use cc_media_probe::details::MatroskaTrackDetails;
  ///
  /// fn stored(track: &MatroskaTrackDetails) -> Option<&[u8]> {
  ///     track
  ///         .codec_identifier_data()
  ///         .or(track.codec_identifier().map(str::as_bytes))
  /// }
  /// ```
  #[must_use]
  pub fn codec_identifier_data(&self) -> Option<&[u8]> {
    self.codec_identifier_data.as_deref()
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

  /// The type of a track that can have it, by which it has a kind.
  pub(crate) fn permitted_type(&self) -> Option<u64> {
    self.track_type.filter(|stored| *stored > 0)
  }

  /// The kind of stream that the type gives (RFC 9559 section 5.1.4.1.3), or none where the entry stores no type that a
  /// track can have. A type that this version does not know leaves the kind unknown.
  pub(crate) fn kind(&self) -> Option<StreamKind> {
    self.permitted_type().map(|stored| match stored {
      VIDEO_TRACK => StreamKind::Video,
      AUDIO_TRACK => StreamKind::Audio,
      SUBTITLE_TRACK => StreamKind::Subtitle,
      BUTTONS_TRACK => StreamKind::Buttons,
      _ if DATA_TRACKS.contains(&stored) => StreamKind::Data,
      _ => StreamKind::Unknown,
    })
  }

  /// Whether `stream` has the identifiers that the entry stores, the native one and the unique one, but for one that no
  /// track can have.
  #[cfg(feature = "serde")]
  pub(crate) fn identifies(&self, stream: &crate::Stream) -> bool {
    let is_own = |stored: Option<&Identifier>, own| stored.filter(|stored| !stored.is_zero()) == own;
    is_own(self.track_number.as_ref(), stream.native_identifier())
      && is_own(self.track_unique_identifier.as_ref(), stream.unique_identifier())
  }

  /// Whether the entry gives no value of an identity, each of which it must have (RFC 9559 section 5.1.4.1).
  #[cfg(feature = "serde")]
  pub(super) fn lacks_an_identity(&self) -> bool {
    self.track_number.is_none()
      || self.track_unique_identifier.is_none()
      || self.track_type.is_none()
      || self.codec_identifier.is_none()
  }

  /// Whether the entry stores each identity that is a number with one that it cannot have: the `TrackNumber`, the
  /// `TrackUID` and the `TrackType`.
  #[cfg(feature = "serde")]
  pub(super) fn forbidden_numbers(&self) -> [bool; super::constants::NUMBERS] {
    let is_zero = |stored: &Option<Identifier>| stored.as_ref().is_some_and(Identifier::is_zero);
    [
      is_zero(&self.track_number),
      is_zero(&self.track_unique_identifier),
      self.track_type == Some(0),
    ]
  }

  /// Whether the entry stores an identity with a value that it cannot have.
  #[cfg(feature = "serde")]
  pub(super) fn has_a_forbidden_identity(&self) -> bool {
    self.codec_identifier_data.is_some() || self.forbidden_numbers().contains(&true)
  }

  /// Whether the text of the `CodecID` is what its bytes give, where it has those, and a sound one where it has none.
  #[cfg(feature = "serde")]
  fn has_its_codec_identifier(&self) -> bool {
    let Some(text) = self.codec_identifier() else {
      return self.codec_identifier_data.is_none();
    };
    let is_damaged = text.contains(char::REPLACEMENT_CHARACTER);
    match self.codec_identifier_data() {
      Some(data) => is_damaged && !data.contains(&0) && crate::registry::matroska_characters(data).eq(text.chars()),
      None => !is_damaged && crate::model::RawCodecIdentifier::valid_matroska(text),
    }
  }

  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    let mut numbers = [&self.track_number, &self.track_unique_identifier]
      .into_iter()
      .flatten();
    (super::segment::valid_text(self.codec_name(), self.undecoded_codec_name())
      && self.has_its_codec_identifier()
      && self.has_valid_defaults()
      && self.notes_end(None).is_some()
      && numbers.all(|number| crate::form::canonical::<u64>(number.as_str()).is_some()))
    .then_some(())
    .ok_or(crate::form::KIND_MESSAGE)
  }
}
