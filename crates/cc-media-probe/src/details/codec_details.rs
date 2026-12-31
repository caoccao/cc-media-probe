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

//! `CodecDetails`, the codec header's typed details (`api.md` section 11.1).

use super::enumeration::details_enumeration;

details_enumeration! {
  /// The codec header's typed details, from `Stream::codec_details()`. Each parsed codec adds its variant in its
  /// phase, such as `H264(H264Details)`. Adding a variant to this non-exhaustive enum is a compatible change.
  ///
  /// The kind's stable name, such as `h264`, and the conflicts, the observed lower bounds and the values beyond the
  /// exact range are reached the same way for every codec, through the methods below, without matching on a
  /// variant.
  ///
  /// ```
  /// use cc_media_probe::Stream;
  ///
  /// fn kind(stream: &Stream) -> Option<&str> {
  ///     stream.codec_details().map(|details| details.as_str())
  /// }
  ///
  /// fn kept_values(stream: &Stream) -> usize {
  ///     stream.codec_details().map_or(0, |details| {
  ///         details.conflicts().len() + details.observed_lower_bounds().len() + details.exact_values().len()
  ///     })
  /// }
  /// ```
  CodecDetails {
    /// The details of a FLAC codec header: its streaminfo, and the box or the comment around it (plan Phase 4,
    /// task 1).
    Flac(crate::details::FlacDetails) => crate::codec::FLAC_NAME,
    /// Fields of an AAC configuration or ADTS header.
    Aac(crate::details::AacDetails) => crate::codec::AAC_NAME,
    /// Fields of a layer configuration or MPEG audio frame header.
    MpegAudio(crate::details::MpegAudioDetails) => crate::codec::MPEG_AUDIO_NAME,
    /// Fields of an AC-3 syncframe's header or the AC-3 specific box (plan Phase 4, task 5).
    Ac3(crate::details::Ac3Details) => crate::codec::AC3_NAME,
    /// Fields of an E-AC-3 stream's syncframes or the E-AC-3 specific box (plan Phase 4, task 5).
    EnhancedAc3(crate::details::EnhancedAc3Details) => crate::codec::ENHANCED_AC3_NAME,
    /// Fields of a TrueHD major sync or the MLP specific box (plan Phase 4, task 5).
    TrueHd(crate::details::TrueHdDetails) => crate::codec::TRUEHD_NAME,
    /// Fields of a DTS frame's core frame header and first extension substream, or of the DTS specific box (plan
    /// Phase 4, task 5).
    Dts(crate::details::DtsDetails) => crate::codec::DTS_NAME,
    /// The decoder specific information of the AC-4 specific box (plan Phase 4, task 5).
    Ac4(crate::details::Ac4Details) => crate::codec::AC4_NAME,
    /// Common configuration fields of an unknown MPEG-4 audio object type.
    AudioSpecificConfiguration(crate::details::AudioSpecificConfigurationDetails) => crate::details::constants::AUDIO_SPECIFIC_CONFIGURATION,
    /// Fields of the Opus codec header.
    Opus(crate::details::OpusDetails) => crate::codec::OPUS_NAME,
    /// Fields of the Vorbis codec header.
    Vorbis(crate::details::VorbisDetails) => crate::codec::VORBIS_NAME,
    /// Fields of the ALAC codec header.
    Alac(crate::details::AlacDetails) => crate::codec::ALAC_NAME,
    /// Fields of the PCM codec header.
    Pcm(crate::details::PcmDetails) => crate::codec::PCM_NAME,
    /// Fields of the VP8 codec header: a key frame's uncompressed data chunk, or the VP codec configuration box.
    Vp8(crate::details::Vp8Details) => crate::codec::VP8_NAME,
    /// Fields of the VP9 codec header: a frame's uncompressed header, or the VP codec configuration box.
    Vp9(crate::details::Vp9Details) => crate::codec::VP9_NAME,
    /// Fields of the AV1 codec header: a sequence header OBU, from a temporal unit or after the AV1 codec
    /// configuration record (plan Phase 4, task 6).
    Av1(crate::details::Av1Details) => crate::codec::AV1_NAME,
    /// Fields of a ProRes frame's header (plan Phase 4, task 7).
    ProRes(crate::details::ProResDetails) => crate::codec::PRORES_NAME,
    /// Fields of a Motion JPEG image's frame header (plan Phase 4, task 7).
    MotionJpeg(crate::details::MotionJpegDetails) => crate::codec::MOTION_JPEG_NAME,
    /// Fields of an MPEG-1 or MPEG-2 video sequence header and its extensions (plan Phase 4, task 7).
    MpegVideo(crate::details::MpegVideoDetails) => crate::details::constants::MPEG_VIDEO,
    /// Fields of a DV frame's header block and the auxiliary packs of its first DIF sequence (plan Phase 4, task 7).
    Dv(crate::details::DvDetails) => crate::codec::DV_NAME,
    /// Fields of FFV1's parameters, in a configuration record or a key frame (plan Phase 4, task 7).
    Ffv1(crate::details::Ffv1Details) => crate::codec::FFV1_NAME,
    /// Fields of an H.264 configuration record and of the parameter sets read (plan Phase 4, task 8).
    H264(crate::details::H264Details) => crate::codec::H264_NAME,
    /// An H.265 codec header.
    H265(crate::details::H265Details) => crate::codec::H265_NAME,
    /// An H.266 codec header, read from a start-code byte stream (plan Phase 4, task 9).
    H266(crate::details::H266Details) => crate::codec::H266_NAME,
    /// Fields of a 3GPP timed text sample description, with its font table (plan Phase 4, task 10).
    ThreeGppTimedText(crate::details::ThreeGppTimedTextDetails) => crate::codec::THREE_GPP_TIMED_TEXT_NAME,
    /// The header text of a WebVTT stream that a container carries (plan Phase 4, task 10).
    WebVtt(crate::details::WebVttDetails) => crate::codec::WEBVTT_NAME,
    /// The index text of a VobSub stream in Matroska's private data (plan Phase 4, task 10).
    VobSub(crate::details::VobSubDetails) => crate::codec::VOBSUB_NAME,
    /// Fields of the first presentation composition segment of a PGS stream (plan Phase 4, task 10).
    Pgs(crate::details::PgsDetails) => crate::codec::PGS_NAME,
    /// Fields of the first display definition and page composition segments of a DVB subtitle stream (plan Phase 4,
    /// task 10).
    DvbSubtitle(crate::details::DvbSubtitleDetails) => crate::codec::DVB_SUBTITLE_NAME,
  }
  check = check_exact_fields;
}

#[cfg(feature = "serde")]
impl CodecDetails {
  /// Only the layouts below can exceed the exact range for a field this reader
  /// knows. Each checks its own inputs and value before the stream checks precedence.
  fn check_exact_fields(&self) -> Result<(), &'static str> {
    use super::constants::EXACT_FIELD_MESSAGE;
    use super::ffv1::constants::SUBSAMPLING_FIELDS;
    for exact in self.exact_values() {
      let permitted = match exact.field() {
        super::pcm::constants::RATE_FIELD => {
          matches!(self, Self::Pcm(header) if header.sound_version() == Some(super::pcm::constants::SECOND))
        }
        super::av1::constants::FRAME_RATE_FIELD => matches!(self, Self::Av1(_)),
        field if SUBSAMPLING_FIELDS.contains(&field) => matches!(self, Self::Ffv1(_)),
        _ => !exact.has_known_field(),
      };
      if !permitted {
        return Err(EXACT_FIELD_MESSAGE);
      }
    }
    Ok(())
  }

  /// Whether the details may stand beside `codec`, the codec of their stream: a known kind only beside the codec
  /// whose details it holds, so never beside no codec, while a kind or a codec of a newer version is not checked,
  /// as the format's details are (`json-output.md` section 8). Each phase that adds a kind names its codec here.
  pub(crate) fn fits(&self, codec: Option<&crate::Codec>) -> bool {
    use crate::Codec;
    let newer = matches!(self, CodecDetails::Unrecognized(_)) || matches!(codec, Some(Codec::Unrecognized(_)));
    newer
      || matches!(
        (self, codec),
        (CodecDetails::Flac(_), Some(Codec::Flac))
          | (CodecDetails::Aac(_), Some(Codec::Aac))
          | (CodecDetails::MpegAudio(_), Some(Codec::MpegAudio))
          | (CodecDetails::Ac3(_), Some(Codec::Ac3))
          | (CodecDetails::EnhancedAc3(_), Some(Codec::EnhancedAc3))
          | (CodecDetails::TrueHd(_), Some(Codec::TrueHd))
          | (CodecDetails::Dts(_), Some(Codec::Dts))
          | (CodecDetails::Ac4(_), Some(Codec::Ac4))
          | (CodecDetails::AudioSpecificConfiguration(_), Some(Codec::Unknown))
          | (CodecDetails::Opus(_), Some(Codec::Opus))
          | (CodecDetails::Vorbis(_), Some(Codec::Vorbis))
          | (CodecDetails::Alac(_), Some(Codec::Alac))
          | (CodecDetails::Pcm(_), Some(Codec::Pcm))
          | (CodecDetails::Vp8(_), Some(Codec::Vp8))
          | (CodecDetails::Vp9(_), Some(Codec::Vp9))
          | (CodecDetails::Av1(_), Some(Codec::Av1))
          | (CodecDetails::ProRes(_), Some(Codec::ProRes))
          | (CodecDetails::MotionJpeg(_), Some(Codec::MotionJpeg))
          | (CodecDetails::MpegVideo(_), Some(Codec::Mpeg2Video))
          | (CodecDetails::Dv(_), Some(Codec::Dv))
          | (CodecDetails::Ffv1(_), Some(Codec::Ffv1))
          | (CodecDetails::H264(_), Some(Codec::H264))
          | (CodecDetails::H265(_), Some(Codec::H265))
          | (CodecDetails::H266(_), Some(Codec::H266))
          | (CodecDetails::ThreeGppTimedText(_), Some(Codec::ThreeGppTimedText))
          | (CodecDetails::WebVtt(_), Some(Codec::WebVtt))
          | (CodecDetails::VobSub(_), Some(Codec::VobSub))
          | (CodecDetails::Pgs(_), Some(Codec::Pgs))
          | (CodecDetails::DvbSubtitle(_), Some(Codec::DvbSubtitle))
      )
      || matches!(
        (self, codec),
        (CodecDetails::MpegVideo(details), Some(Codec::Mpeg1Video)) if details.profile_and_level_indication().is_none()
      )
  }

  /// Whether the details may stand beside a header of `status`, as each codec's header gives them, as the second
  /// review of plan Phase 4, task 1, asked, which read FLAC's streaminfo beside an unsupported version; a kind of a
  /// newer version is not checked. Each phase that adds a kind names its rule here.
  pub(crate) fn fits_status(&self, status: &crate::completeness::HeaderStatus) -> bool {
    self.retained_layout().is_none_or(|(_, shape)| shape.fits(status))
  }

  /// A prefix can prove damage even when the writer's status is unfamiliar.
  pub(crate) fn proves_malformed(&self) -> bool {
    matches!(self.retained_layout(), Some((_, super::Shape::Malformed)))
  }

  /// The media kind belongs to the layout, even when the codec name is unfamiliar or the
  /// container classifies the stream differently. Use the same shape for status and evidence.
  pub(super) fn retained_layout(&self) -> Option<(crate::StreamKind, super::Shape)> {
    use crate::StreamKind::{Audio, Subtitle, Video};
    Some(match self {
      Self::Unrecognized(_) => return None,
      Self::Flac(value) => (Audio, value.retained_shape()),
      Self::Aac(value) => (Audio, value.retained_shape()),
      Self::MpegAudio(value) => (Audio, value.retained_shape()),
      Self::Ac3(value) => (Audio, value.retained_shape()),
      Self::EnhancedAc3(value) => (Audio, value.retained_shape()),
      Self::TrueHd(value) => (Audio, value.retained_shape()),
      Self::Dts(value) => (Audio, value.retained_shape()),
      Self::Ac4(value) => (Audio, value.retained_shape()),
      Self::AudioSpecificConfiguration(value) => (Audio, value.retained_shape()),
      Self::Opus(value) => (Audio, value.retained_shape()),
      Self::Vorbis(value) => (Audio, value.retained_shape()),
      Self::Alac(value) => (Audio, value.retained_shape()),
      Self::Pcm(value) => (Audio, value.retained_shape()),
      Self::Vp8(value) => (Video, value.retained_shape()),
      Self::Vp9(value) => (Video, value.retained_shape()),
      Self::Av1(value) => (Video, value.retained_shape()),
      Self::ProRes(value) => (Video, value.retained_shape()),
      Self::MotionJpeg(value) => (Video, value.retained_shape()),
      Self::MpegVideo(value) => (Video, value.retained_shape()),
      Self::Dv(value) => (Video, value.retained_shape()),
      Self::Ffv1(value) => (Video, value.retained_shape()),
      Self::H264(value) => (Video, value.retained_shape()),
      Self::H265(value) => (Video, value.retained_shape()),
      Self::H266(value) => (Video, value.retained_shape()),
      Self::ThreeGppTimedText(value) => (Subtitle, value.retained_shape()),
      Self::WebVtt(value) => (Subtitle, value.retained_shape()),
      Self::VobSub(value) => (Subtitle, value.retained_shape()),
      Self::Pgs(value) => (Subtitle, value.retained_shape()),
      Self::DvbSubtitle(value) => (Subtitle, value.retained_shape()),
    })
  }

  /// Whether a reader of the form takes the details beside a header of `status`: where a header of that status gives
  /// them, and beside any status where they hold no field that this version knows. A later version may read a header of
  /// another form for the codec, as the sub-picture packets of a VobSub stream or the subtitling descriptor of a DVB
  /// one, and keep its fields in members of their own, which this version ignores (`json-output.md` section 9; the
  /// review of revision 276 of the plan, for G8.1). The parsers of this version are held to `fits_status` alone. A
  /// stream whose header the report could not keep has no details of any kind, which `Stream::lost_its_header` tells.
  pub(crate) fn reads_beside(&self, status: &crate::completeness::HeaderStatus) -> bool {
    self.fits_status(status) || self.fits_status(&crate::completeness::HeaderStatus::not_attempted())
  }

  /// Whether the details hold a value beyond the exact range that leaves the stream's chroma format absent, kept
  /// exactly or not: an FFV1 chroma subsampling factor (R24; the review of revision 211 of plan Phase 4, task 7).
  pub(crate) fn withholds_chroma_format(&self) -> bool {
    matches!(self, CodecDetails::Ffv1(details) if details.withholds_chroma_format())
  }
}

#[cfg(test)]
mod tests {
  use super::CodecDetails;
  use crate::details::UnrecognizedDetails;

  #[cfg(feature = "serde")]
  impl CodecDetails {
    /// The details of every kind that this version knows, with no member read, which the tests of the codec registry
    /// take the codecs with a parser from.
    pub(crate) fn of_every_kind() -> Vec<CodecDetails> {
      <CodecDetails as crate::form::KindRead>::KINDS
        .iter()
        .map(|kind| CodecDetails::unread(kind))
        .collect()
    }
  }

  #[cfg(feature = "serde")]
  #[test]
  fn details_without_a_known_field_read_beside_every_header_state() {
    use crate::completeness::{HeaderState, HeaderStatus, Identification};

    let states = [
      HeaderState::Parsed,
      HeaderState::PartiallyParsedByDesign,
      HeaderState::Protected,
      HeaderState::NotFoundWithinBudget,
      HeaderState::PartiallyParsedForLackOfBytes,
      HeaderState::Malformed,
      HeaderState::CompressionUnavailable,
      HeaderState::NotAttempted,
    ];
    let mut statuses: Vec<HeaderStatus> = states.map(|state| HeaderStatus::sample(state, None)).into();
    for identification in [
      Identification::IdentificationOnly,
      Identification::PendingParser,
      Identification::UnsupportedCompression,
      Identification::UnsupportedVersion,
      Identification::ExternalMedia,
    ] {
      statuses.push(HeaderStatus::identified(identification));
    }
    for details in CodecDetails::of_every_kind() {
      let kind = details.as_str();
      for status in &statuses {
        assert!(details.reads_beside(status), "{kind} {status}");
      }
      // The parsers of this version give a field with a parsed header, but for WebVTT's, which may lack every part.
      let parsed = details.fits_status(&HeaderStatus::parsed());
      assert_eq!(parsed, kind == crate::codec::WEBVTT_NAME, "{kind}");
    }
  }

  #[test]
  fn a_newer_kind_lists_no_values() {
    let details = CodecDetails::Unrecognized(UnrecognizedDetails::sample("future_codec"));
    assert_eq!(details.as_str(), "future_codec");
    assert_eq!(details.conflicts(), []);
    assert_eq!(details.observed_lower_bounds(), []);
    assert_eq!(details.exact_values(), []);
  }
}
