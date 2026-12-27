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

//! What `Codec` tells of each codec: the library's name for it and the kind of stream that it implies (`api.md`
//! section 6.4).

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::TOY_TITLE;
use super::constants::{
  AAC_TITLE, AC3_TITLE, AC4_TITLE, ADVANCED_SUB_STATION_ALPHA_TITLE, ALAC_TITLE, AMR_TITLE, AMR_WIDEBAND_TITLE,
  ATRAC3_TITLE, AV1_TITLE, CEA608_TITLE, CEA708_TITLE, COOK_TITLE, DIRAC_TITLE, DTS_TITLE, DTS_UHD_TITLE, DV_TITLE,
  DVB_SUBTITLE_TITLE, ENHANCED_AC3_TITLE, EVRC_TITLE, FFV1_TITLE, FLAC_TITLE, H263_TITLE, H264_TITLE, H265_TITLE,
  H266_TITLE, HDMV_TEXT_SUBTITLE_TITLE, KATE_TITLE, MERIDIAN_LOSSLESS_PACKING_TITLE, MOTION_JPEG_TITLE,
  MPEG_AUDIO_TITLE, MPEG1_VIDEO_TITLE, MPEG2_VIDEO_TITLE, MPEG4_VISUAL_TITLE, OPUS_TITLE, PCM_TITLE, PGS_TITLE,
  PLAIN_TEXT_TITLE, PRORES_TITLE, QCELP_TITLE, QUICKTIME_TEXT_TITLE, REAL_AUDIO_LOSSLESS_TITLE, REAL_AUDIO1_TITLE,
  REAL_AUDIO2_TITLE, REAL_VIDEO_G2_TITLE, REAL_VIDEO1_TITLE, REAL_VIDEO8_TITLE, REAL_VIDEO9_TITLE, SIPRO_TITLE,
  SMV_TITLE, SPEEX_TITLE, SUB_STATION_ALPHA_TITLE, THEORA_TITLE, THREE_GPP_TIMED_TEXT_TITLE, TRUEHD_TITLE, TTA_TITLE,
  TTML_TITLE, UNCOMPRESSED_VIDEO_TITLE, USF_TITLE, VC1_TITLE, VOB_BUTTONS_TITLE, VOBSUB_TITLE, VORBIS_TITLE, VP8_TITLE,
  VP9_TITLE, WAVPACK_TITLE, WEBVTT_TITLE, WINDOWS_MEDIA_AUDIO_LOSSLESS_TITLE, WINDOWS_MEDIA_AUDIO_PROFESSIONAL_TITLE,
  WINDOWS_MEDIA_AUDIO_TITLE, WINDOWS_MEDIA_AUDIO_VOICE_TITLE, WINDOWS_MEDIA_VIDEO7_TITLE, WINDOWS_MEDIA_VIDEO8_TITLE,
};
use super::identity::Codec;
use crate::StreamKind;

impl Codec {
  /// The library's name for the codec, such as "H.264", or `None` for `Unknown` and `Unrecognized`.
  ///
  /// ```
  /// use cc_media_probe::Codec;
  ///
  /// fn label(codec: &Codec) -> &str {
  ///     codec.name().unwrap_or("another codec")
  /// }
  /// ```
  #[must_use]
  pub fn name(&self) -> Option<&'static str> {
    match self {
      Codec::H264 => Some(H264_TITLE),
      Codec::H265 => Some(H265_TITLE),
      Codec::H266 => Some(H266_TITLE),
      Codec::Av1 => Some(AV1_TITLE),
      Codec::Vp8 => Some(VP8_TITLE),
      Codec::Vp9 => Some(VP9_TITLE),
      Codec::Mpeg1Video => Some(MPEG1_VIDEO_TITLE),
      Codec::Mpeg2Video => Some(MPEG2_VIDEO_TITLE),
      Codec::Mpeg4Visual => Some(MPEG4_VISUAL_TITLE),
      Codec::H263 => Some(H263_TITLE),
      Codec::Vc1 => Some(VC1_TITLE),
      Codec::Theora => Some(THEORA_TITLE),
      Codec::Dirac => Some(DIRAC_TITLE),
      Codec::ProRes => Some(PRORES_TITLE),
      Codec::Dv => Some(DV_TITLE),
      Codec::Ffv1 => Some(FFV1_TITLE),
      Codec::MotionJpeg => Some(MOTION_JPEG_TITLE),
      Codec::WindowsMediaVideo7 => Some(WINDOWS_MEDIA_VIDEO7_TITLE),
      Codec::WindowsMediaVideo8 => Some(WINDOWS_MEDIA_VIDEO8_TITLE),
      Codec::RealVideo1 => Some(REAL_VIDEO1_TITLE),
      Codec::RealVideoG2 => Some(REAL_VIDEO_G2_TITLE),
      Codec::RealVideo8 => Some(REAL_VIDEO8_TITLE),
      Codec::RealVideo9 => Some(REAL_VIDEO9_TITLE),
      Codec::UncompressedVideo => Some(UNCOMPRESSED_VIDEO_TITLE),
      Codec::Aac => Some(AAC_TITLE),
      Codec::MpegAudio => Some(MPEG_AUDIO_TITLE),
      Codec::Ac3 => Some(AC3_TITLE),
      Codec::EnhancedAc3 => Some(ENHANCED_AC3_TITLE),
      Codec::Ac4 => Some(AC4_TITLE),
      Codec::Dts => Some(DTS_TITLE),
      Codec::DtsUhd => Some(DTS_UHD_TITLE),
      Codec::TrueHd => Some(TRUEHD_TITLE),
      Codec::MeridianLosslessPacking => Some(MERIDIAN_LOSSLESS_PACKING_TITLE),
      Codec::Flac => Some(FLAC_TITLE),
      Codec::Opus => Some(OPUS_TITLE),
      Codec::Vorbis => Some(VORBIS_TITLE),
      Codec::Alac => Some(ALAC_TITLE),
      Codec::Pcm => Some(PCM_TITLE),
      Codec::Amr => Some(AMR_TITLE),
      Codec::AmrWideband => Some(AMR_WIDEBAND_TITLE),
      Codec::Evrc => Some(EVRC_TITLE),
      Codec::Qcelp => Some(QCELP_TITLE),
      Codec::Smv => Some(SMV_TITLE),
      Codec::WavPack => Some(WAVPACK_TITLE),
      Codec::Tta => Some(TTA_TITLE),
      Codec::Speex => Some(SPEEX_TITLE),
      Codec::WindowsMediaAudio => Some(WINDOWS_MEDIA_AUDIO_TITLE),
      Codec::WindowsMediaAudioProfessional => Some(WINDOWS_MEDIA_AUDIO_PROFESSIONAL_TITLE),
      Codec::WindowsMediaAudioLossless => Some(WINDOWS_MEDIA_AUDIO_LOSSLESS_TITLE),
      Codec::WindowsMediaAudioVoice => Some(WINDOWS_MEDIA_AUDIO_VOICE_TITLE),
      Codec::RealAudio1 => Some(REAL_AUDIO1_TITLE),
      Codec::RealAudio2 => Some(REAL_AUDIO2_TITLE),
      Codec::Cook => Some(COOK_TITLE),
      Codec::Sipro => Some(SIPRO_TITLE),
      Codec::Atrac3 => Some(ATRAC3_TITLE),
      Codec::RealAudioLossless => Some(REAL_AUDIO_LOSSLESS_TITLE),
      Codec::WebVtt => Some(WEBVTT_TITLE),
      Codec::PlainText => Some(PLAIN_TEXT_TITLE),
      Codec::SubStationAlpha => Some(SUB_STATION_ALPHA_TITLE),
      Codec::AdvancedSubStationAlpha => Some(ADVANCED_SUB_STATION_ALPHA_TITLE),
      Codec::Usf => Some(USF_TITLE),
      Codec::Kate => Some(KATE_TITLE),
      Codec::ThreeGppTimedText => Some(THREE_GPP_TIMED_TEXT_TITLE),
      Codec::QuickTimeText => Some(QUICKTIME_TEXT_TITLE),
      Codec::Ttml => Some(TTML_TITLE),
      Codec::Pgs => Some(PGS_TITLE),
      Codec::VobSub => Some(VOBSUB_TITLE),
      Codec::DvbSubtitle => Some(DVB_SUBTITLE_TITLE),
      Codec::HdmvTextSubtitle => Some(HDMV_TEXT_SUBTITLE_TITLE),
      Codec::Cea608 => Some(CEA608_TITLE),
      Codec::Cea708 => Some(CEA708_TITLE),
      Codec::VobButtons => Some(VOB_BUTTONS_TITLE),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Codec::Toy => Some(TOY_TITLE),
      Codec::Unknown | Codec::Unrecognized(_) => None,
    }
  }

  /// The kind of stream that the codec implies when the container states none, or `None` for `Unknown` and
  /// `Unrecognized`.
  ///
  /// ```
  /// use cc_media_probe::{Codec, StreamKind};
  ///
  /// fn is_video_codec(codec: &Codec) -> bool {
  ///     codec.kind() == Some(StreamKind::Video)
  /// }
  /// ```
  #[must_use]
  pub fn kind(&self) -> Option<StreamKind> {
    match self {
      Codec::H264
      | Codec::H265
      | Codec::H266
      | Codec::Av1
      | Codec::Vp8
      | Codec::Vp9
      | Codec::Mpeg1Video
      | Codec::Mpeg2Video
      | Codec::Mpeg4Visual
      | Codec::H263
      | Codec::Vc1
      | Codec::Theora
      | Codec::Dirac
      | Codec::ProRes
      | Codec::Dv
      | Codec::Ffv1
      | Codec::MotionJpeg
      | Codec::WindowsMediaVideo7
      | Codec::WindowsMediaVideo8
      | Codec::RealVideo1
      | Codec::RealVideoG2
      | Codec::RealVideo8
      | Codec::RealVideo9
      | Codec::UncompressedVideo => Some(StreamKind::Video),
      Codec::Aac
      | Codec::MpegAudio
      | Codec::Ac3
      | Codec::EnhancedAc3
      | Codec::Ac4
      | Codec::Dts
      | Codec::DtsUhd
      | Codec::TrueHd
      | Codec::MeridianLosslessPacking
      | Codec::Flac
      | Codec::Opus
      | Codec::Vorbis
      | Codec::Alac
      | Codec::Pcm
      | Codec::Amr
      | Codec::AmrWideband
      | Codec::Evrc
      | Codec::Qcelp
      | Codec::Smv
      | Codec::WavPack
      | Codec::Tta
      | Codec::Speex
      | Codec::WindowsMediaAudio
      | Codec::WindowsMediaAudioProfessional
      | Codec::WindowsMediaAudioLossless
      | Codec::WindowsMediaAudioVoice
      | Codec::RealAudio1
      | Codec::RealAudio2
      | Codec::Cook
      | Codec::Sipro
      | Codec::Atrac3
      | Codec::RealAudioLossless => Some(StreamKind::Audio),
      Codec::WebVtt
      | Codec::PlainText
      | Codec::SubStationAlpha
      | Codec::AdvancedSubStationAlpha
      | Codec::Usf
      | Codec::Kate
      | Codec::ThreeGppTimedText
      | Codec::QuickTimeText
      | Codec::Ttml
      | Codec::Pgs
      | Codec::VobSub
      | Codec::DvbSubtitle
      | Codec::HdmvTextSubtitle
      | Codec::Cea608
      | Codec::Cea708 => Some(StreamKind::Subtitle),
      Codec::VobButtons => Some(StreamKind::Buttons),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Codec::Toy => Some(StreamKind::Video),
      Codec::Unknown | Codec::Unrecognized(_) => None,
    }
  }
}
