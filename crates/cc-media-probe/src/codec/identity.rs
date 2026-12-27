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

//! `Codec`, one variant for each codec of plan section 4.2 that a registry of `0.1.0` names (`api.md` section 6.4).

use std::fmt;

#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::TOY_NAME;
use super::constants::{
  AAC_NAME, AC3_NAME, AC4_NAME, ADVANCED_SUB_STATION_ALPHA_NAME, ALAC_NAME, AMR_NAME, AMR_WIDEBAND_NAME, ATRAC3_NAME,
  AV1_NAME, CEA608_NAME, CEA708_NAME, COOK_NAME, DIRAC_NAME, DTS_NAME, DTS_UHD_NAME, DV_NAME, DVB_SUBTITLE_NAME,
  ENHANCED_AC3_NAME, EVRC_NAME, FFV1_NAME, FLAC_NAME, H263_NAME, H264_NAME, H265_NAME, H266_NAME,
  HDMV_TEXT_SUBTITLE_NAME, KATE_NAME, MERIDIAN_LOSSLESS_PACKING_NAME, MOTION_JPEG_NAME, MPEG_AUDIO_NAME,
  MPEG1_VIDEO_NAME, MPEG2_VIDEO_NAME, MPEG4_VISUAL_NAME, OPUS_NAME, PCM_NAME, PGS_NAME, PLAIN_TEXT_NAME, PRORES_NAME,
  QCELP_NAME, QUICKTIME_TEXT_NAME, REAL_AUDIO_LOSSLESS_NAME, REAL_AUDIO1_NAME, REAL_AUDIO2_NAME, REAL_VIDEO_G2_NAME,
  REAL_VIDEO1_NAME, REAL_VIDEO8_NAME, REAL_VIDEO9_NAME, SIPRO_NAME, SMV_NAME, SPEEX_NAME, SUB_STATION_ALPHA_NAME,
  THEORA_NAME, THREE_GPP_TIMED_TEXT_NAME, TRUEHD_NAME, TTA_NAME, TTML_NAME, UNCOMPRESSED_VIDEO_NAME,
  UNKNOWN_CODEC_TEXT, UNKNOWN_NAME, USF_NAME, VC1_NAME, VOB_BUTTONS_NAME, VOBSUB_NAME, VORBIS_NAME, VP8_NAME, VP9_NAME,
  WAVPACK_NAME, WEBVTT_NAME, WINDOWS_MEDIA_AUDIO_LOSSLESS_NAME, WINDOWS_MEDIA_AUDIO_NAME,
  WINDOWS_MEDIA_AUDIO_PROFESSIONAL_NAME, WINDOWS_MEDIA_AUDIO_VOICE_NAME, WINDOWS_MEDIA_VIDEO7_NAME,
  WINDOWS_MEDIA_VIDEO8_NAME,
};
use crate::string_enumeration::string_enumeration;

string_enumeration! {
  /// The identity of a codec, one variant per codec, named as commonly written: one for each codec of plan section
  /// 4.2 that a registry of `0.1.0` names, parsed or identified only, as plan Phase 4, task 2, fixed the list. Each
  /// later phase adds its codecs, and a code that names a codec without a variant gives `Unknown`.
  ///
  /// Two variants are special. `Unknown` says that the file named a codec that this version does not know; the
  /// stream's raw identifiers keep what the file wrote. `Unrecognized` keeps a serialized name that a newer version
  /// wrote; the library never produces it itself.
  ///
  /// ```
  /// use cc_media_probe::{Codec, StreamKind};
  ///
  /// assert_eq!(Codec::H264.name(), Some("H.264"));
  /// assert_eq!(Codec::H264.as_str(), "h264");
  /// assert_eq!(Codec::Opus.kind(), Some(StreamKind::Audio));
  /// assert_eq!(Codec::Unknown.name(), None);
  /// assert_eq!(Codec::EnhancedAc3.to_string(), "E-AC-3");
  /// ```
  Codec {
    /// H.264, Advanced Video Coding (ITU-T H.264).
    H264 => H264_NAME,
    /// H.265, High Efficiency Video Coding (ITU-T H.265).
    H265 => H265_NAME,
    /// H.266, Versatile Video Coding (ITU-T H.266).
    H266 => H266_NAME,
    /// AV1.
    Av1 => AV1_NAME,
    /// VP8 (RFC 6386).
    Vp8 => VP8_NAME,
    /// VP9.
    Vp9 => VP9_NAME,
    /// MPEG-1 Video (ISO/IEC 11172-2).
    Mpeg1Video => MPEG1_VIDEO_NAME,
    /// MPEG-2 Video (ITU-T H.262).
    Mpeg2Video => MPEG2_VIDEO_NAME,
    /// MPEG-4 Visual (ISO/IEC 14496-2).
    Mpeg4Visual => MPEG4_VISUAL_NAME,
    /// H.263 (ITU-T H.263).
    H263 => H263_NAME,
    /// VC-1 (SMPTE ST 421).
    Vc1 => VC1_NAME,
    /// Theora.
    Theora => THEORA_NAME,
    /// Dirac and VC-2 (SMPTE ST 2042-1).
    Dirac => DIRAC_NAME,
    /// Apple ProRes (SMPTE RDD 36).
    ProRes => PRORES_NAME,
    /// DV, the digital video of IEC 61834 and SMPTE ST 314.
    Dv => DV_NAME,
    /// FFV1 (RFC 9043).
    Ffv1 => FFV1_NAME,
    /// Motion JPEG, a sequence of JPEG pictures (ITU-T T.81).
    MotionJpeg => MOTION_JPEG_NAME,
    /// Windows Media Video 7.
    WindowsMediaVideo7 => WINDOWS_MEDIA_VIDEO7_NAME,
    /// Windows Media Video 8.
    WindowsMediaVideo8 => WINDOWS_MEDIA_VIDEO8_NAME,
    /// RealVideo 1.0, Matroska's `V_REAL/RV10`.
    RealVideo1 => REAL_VIDEO1_NAME,
    /// RealVideo G2, Matroska's `V_REAL/RV20`.
    RealVideoG2 => REAL_VIDEO_G2_NAME,
    /// RealVideo 8, Matroska's `V_REAL/RV30`.
    RealVideo8 => REAL_VIDEO8_NAME,
    /// RealVideo 9, Matroska's `V_REAL/RV40`.
    RealVideo9 => REAL_VIDEO9_NAME,
    /// Video stored without compression, whose pixel format the container declares.
    UncompressedVideo => UNCOMPRESSED_VIDEO_NAME,
    /// AAC, Advanced Audio Coding.
    Aac => AAC_NAME,
    /// MPEG audio of layers I to III.
    MpegAudio => MPEG_AUDIO_NAME,
    /// AC-3.
    Ac3 => AC3_NAME,
    /// Enhanced AC-3.
    EnhancedAc3 => ENHANCED_AC3_NAME,
    /// AC-4.
    Ac4 => AC4_NAME,
    /// DTS: its core substream and its extension substream (ETSI TS 102 114).
    Dts => DTS_NAME,
    /// DTS-UHD (ETSI TS 103 491).
    DtsUhd => DTS_UHD_NAME,
    /// Dolby TrueHD.
    TrueHd => TRUEHD_NAME,
    /// Meridian Lossless Packing.
    MeridianLosslessPacking => MERIDIAN_LOSSLESS_PACKING_NAME,
    /// FLAC (RFC 9639).
    Flac => FLAC_NAME,
    /// Opus (RFC 6716).
    Opus => OPUS_NAME,
    /// Vorbis.
    Vorbis => VORBIS_NAME,
    /// The Apple Lossless Audio Codec.
    Alac => ALAC_NAME,
    /// Pulse-code modulation: linear samples, integer or floating-point, and the A-law and µ-law samples of ITU-T G.711.
    Pcm => PCM_NAME,
    /// Adaptive Multi-Rate speech, narrowband (3GPP).
    Amr => AMR_NAME,
    /// Adaptive Multi-Rate speech, wideband (3GPP).
    AmrWideband => AMR_WIDEBAND_NAME,
    /// Enhanced Variable Rate Codec speech (3GPP2).
    Evrc => EVRC_NAME,
    /// QCELP speech, 13K (3GPP2).
    Qcelp => QCELP_NAME,
    /// Selectable Mode Vocoder speech (3GPP2).
    Smv => SMV_NAME,
    /// WavPack.
    WavPack => WAVPACK_NAME,
    /// The True Audio codec.
    Tta => TTA_NAME,
    /// Speex, the speech codec of the Xiph.Org Foundation.
    Speex => SPEEX_NAME,
    /// Windows Media Audio, the codec of format tag 0x0161 and of its version 1 (plan section 4.3).
    WindowsMediaAudio => WINDOWS_MEDIA_AUDIO_NAME,
    /// Windows Media Audio Professional.
    WindowsMediaAudioProfessional => WINDOWS_MEDIA_AUDIO_PROFESSIONAL_NAME,
    /// Windows Media Audio Lossless.
    WindowsMediaAudioLossless => WINDOWS_MEDIA_AUDIO_LOSSLESS_NAME,
    /// Windows Media Audio Voice.
    WindowsMediaAudioVoice => WINDOWS_MEDIA_AUDIO_VOICE_NAME,
    /// RealAudio 1, the 14.4 codec, Matroska's `A_REAL/14_4`.
    RealAudio1 => REAL_AUDIO1_NAME,
    /// RealAudio 2, the 28.8 codec, Matroska's `A_REAL/28_8`.
    RealAudio2 => REAL_AUDIO2_NAME,
    /// The Cook codec of RealAudio, Matroska's `A_REAL/COOK`.
    Cook => COOK_NAME,
    /// The Sipro speech codec of RealAudio, Matroska's `A_REAL/SIPR`.
    Sipro => SIPRO_NAME,
    /// ATRAC3, as RealAudio carries it, Matroska's `A_REAL/ATRC`.
    Atrac3 => ATRAC3_NAME,
    /// The lossless codec of RealAudio, Matroska's `A_REAL/RALF`.
    RealAudioLossless => REAL_AUDIO_LOSSLESS_NAME,
    /// WebVTT text.
    WebVtt => WEBVTT_NAME,
    /// Text cues without a header, such as Matroska's `S_TEXT/UTF8` and `S_TEXT/ASCII`.
    PlainText => PLAIN_TEXT_NAME,
    /// SubStation Alpha.
    SubStationAlpha => SUB_STATION_ALPHA_NAME,
    /// Advanced SubStation Alpha.
    AdvancedSubStationAlpha => ADVANCED_SUB_STATION_ALPHA_NAME,
    /// The Universal Subtitle Format.
    Usf => USF_NAME,
    /// Kate, karaoke and text encapsulation.
    Kate => KATE_NAME,
    /// 3GPP timed text (3GPP TS 26.245).
    ThreeGppTimedText => THREE_GPP_TIMED_TEXT_NAME,
    /// The text media of QuickTime.
    QuickTimeText => QUICKTIME_TEXT_NAME,
    /// Timed Text Markup Language.
    Ttml => TTML_NAME,
    /// Presentation Graphic Stream subtitles.
    Pgs => PGS_NAME,
    /// The sub-pictures of DVD-Video in the VobSub form.
    VobSub => VOBSUB_NAME,
    /// DVB subtitles (ETSI EN 300 743).
    DvbSubtitle => DVB_SUBTITLE_NAME,
    /// The text subtitles of HDMV.
    HdmvTextSubtitle => HDMV_TEXT_SUBTITLE_NAME,
    /// CEA-608 captions.
    Cea608 => CEA608_NAME,
    /// CEA-708 captions.
    Cea708 => CEA708_NAME,
    /// The menu buttons of DVD-Video, as Matroska carries them (R22).
    VobButtons => VOB_BUTTONS_NAME,
    /// A codec that the file names and this version does not know. The raw identifiers keep what the file wrote.
    Unknown => UNKNOWN_NAME,
    /// The toy codec of this project's tests (`docs/design/toy-format.md`), compiled only in repository builds and
    /// for fuzzing, as `Format::Toy` is (plan section 7.2).
    #[doc(hidden)]
    Toy if any(fuzzing, cc_media_probe_repository) => TOY_NAME,
  }
}

impl Codec {
  /// What a display writes for the codec itself: the library's name, or the serialized name that a newer version
  /// wrote (`api.md` section 6.4, twelfth review).
  pub(crate) fn display_name(&self) -> Option<&str> {
    match self {
      Codec::Unrecognized(value) => Some(value.as_str()),
      known => known.name(),
    }
  }
}

impl fmt::Display for Codec {
  /// Writes the library's name, the serialized name of a codec that a newer version wrote, or "an unknown codec".
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.display_name().unwrap_or(UNKNOWN_CODEC_TEXT))
  }
}

#[cfg(test)]
mod tests {
  use super::Codec;
  use crate::StreamKind;
  use crate::model::UnrecognizedValue;

  impl Codec {
    /// Every codec that this version names, with its serialized name, the library's name and the kind of stream that
    /// it implies, which the tests of the codec registry reach from a code each.
    pub(crate) const EVERY_NAMED: [(Codec, &'static str, &'static str, StreamKind); 72] = [
      (Codec::H264, "h264", "H.264", StreamKind::Video),
      (Codec::H265, "h265", "H.265", StreamKind::Video),
      (Codec::H266, "h266", "H.266", StreamKind::Video),
      (Codec::Av1, "av1", "AV1", StreamKind::Video),
      (Codec::Vp8, "vp8", "VP8", StreamKind::Video),
      (Codec::Vp9, "vp9", "VP9", StreamKind::Video),
      (Codec::Mpeg1Video, "mpeg1_video", "MPEG-1 Video", StreamKind::Video),
      (Codec::Mpeg2Video, "mpeg2_video", "MPEG-2 Video", StreamKind::Video),
      (Codec::Mpeg4Visual, "mpeg4_visual", "MPEG-4 Visual", StreamKind::Video),
      (Codec::H263, "h263", "H.263", StreamKind::Video),
      (Codec::Vc1, "vc1", "VC-1", StreamKind::Video),
      (Codec::Theora, "theora", "Theora", StreamKind::Video),
      (Codec::Dirac, "dirac", "Dirac", StreamKind::Video),
      (Codec::ProRes, "prores", "ProRes", StreamKind::Video),
      (Codec::Dv, "dv", "DV", StreamKind::Video),
      (Codec::Ffv1, "ffv1", "FFV1", StreamKind::Video),
      (Codec::MotionJpeg, "motion_jpeg", "Motion JPEG", StreamKind::Video),
      (
        Codec::WindowsMediaVideo7,
        "windows_media_video7",
        "Windows Media Video 7",
        StreamKind::Video,
      ),
      (
        Codec::WindowsMediaVideo8,
        "windows_media_video8",
        "Windows Media Video 8",
        StreamKind::Video,
      ),
      (Codec::RealVideo1, "realvideo1", "RealVideo 1.0", StreamKind::Video),
      (Codec::RealVideoG2, "realvideo_g2", "RealVideo G2", StreamKind::Video),
      (Codec::RealVideo8, "realvideo8", "RealVideo 8", StreamKind::Video),
      (Codec::RealVideo9, "realvideo9", "RealVideo 9", StreamKind::Video),
      (
        Codec::UncompressedVideo,
        "uncompressed_video",
        "Uncompressed video",
        StreamKind::Video,
      ),
      (Codec::Aac, "aac", "AAC", StreamKind::Audio),
      (Codec::MpegAudio, "mpeg_audio", "MPEG Audio", StreamKind::Audio),
      (Codec::Ac3, "ac3", "AC-3", StreamKind::Audio),
      (Codec::EnhancedAc3, "enhanced_ac3", "E-AC-3", StreamKind::Audio),
      (Codec::Ac4, "ac4", "AC-4", StreamKind::Audio),
      (Codec::Dts, "dts", "DTS", StreamKind::Audio),
      (Codec::DtsUhd, "dts_uhd", "DTS-UHD", StreamKind::Audio),
      (Codec::TrueHd, "truehd", "TrueHD", StreamKind::Audio),
      (
        Codec::MeridianLosslessPacking,
        "meridian_lossless_packing",
        "MLP",
        StreamKind::Audio,
      ),
      (Codec::Flac, "flac", "FLAC", StreamKind::Audio),
      (Codec::Opus, "opus", "Opus", StreamKind::Audio),
      (Codec::Vorbis, "vorbis", "Vorbis", StreamKind::Audio),
      (Codec::Alac, "alac", "ALAC", StreamKind::Audio),
      (Codec::Pcm, "pcm", "PCM", StreamKind::Audio),
      (Codec::Amr, "amr", "AMR", StreamKind::Audio),
      (Codec::AmrWideband, "amr_wideband", "AMR-WB", StreamKind::Audio),
      (Codec::Evrc, "evrc", "EVRC", StreamKind::Audio),
      (Codec::Qcelp, "qcelp", "QCELP", StreamKind::Audio),
      (Codec::Smv, "smv", "SMV", StreamKind::Audio),
      (Codec::WavPack, "wavpack", "WavPack", StreamKind::Audio),
      (Codec::Tta, "tta", "TTA", StreamKind::Audio),
      (Codec::Speex, "speex", "Speex", StreamKind::Audio),
      (
        Codec::WindowsMediaAudio,
        "windows_media_audio",
        "Windows Media Audio",
        StreamKind::Audio,
      ),
      (
        Codec::WindowsMediaAudioProfessional,
        "windows_media_audio_professional",
        "Windows Media Audio Professional",
        StreamKind::Audio,
      ),
      (
        Codec::WindowsMediaAudioLossless,
        "windows_media_audio_lossless",
        "Windows Media Audio Lossless",
        StreamKind::Audio,
      ),
      (
        Codec::WindowsMediaAudioVoice,
        "windows_media_audio_voice",
        "Windows Media Audio Voice",
        StreamKind::Audio,
      ),
      (Codec::RealAudio1, "realaudio1", "RealAudio 1", StreamKind::Audio),
      (Codec::RealAudio2, "realaudio2", "RealAudio 2", StreamKind::Audio),
      (Codec::Cook, "cook", "Cook", StreamKind::Audio),
      (Codec::Sipro, "sipro", "Sipro", StreamKind::Audio),
      (Codec::Atrac3, "atrac3", "ATRAC3", StreamKind::Audio),
      (
        Codec::RealAudioLossless,
        "realaudio_lossless",
        "RealAudio Lossless",
        StreamKind::Audio,
      ),
      (Codec::WebVtt, "webvtt", "WebVTT", StreamKind::Subtitle),
      (Codec::PlainText, "plain_text", "Plain text", StreamKind::Subtitle),
      (
        Codec::SubStationAlpha,
        "substation_alpha",
        "SubStation Alpha",
        StreamKind::Subtitle,
      ),
      (
        Codec::AdvancedSubStationAlpha,
        "advanced_substation_alpha",
        "Advanced SubStation Alpha",
        StreamKind::Subtitle,
      ),
      (Codec::Usf, "usf", "USF", StreamKind::Subtitle),
      (Codec::Kate, "kate", "Kate", StreamKind::Subtitle),
      (
        Codec::ThreeGppTimedText,
        "three_gpp_timed_text",
        "3GPP timed text",
        StreamKind::Subtitle,
      ),
      (
        Codec::QuickTimeText,
        "quicktime_text",
        "QuickTime text",
        StreamKind::Subtitle,
      ),
      (Codec::Ttml, "ttml", "TTML", StreamKind::Subtitle),
      (Codec::Pgs, "pgs", "PGS", StreamKind::Subtitle),
      (Codec::VobSub, "vobsub", "VobSub", StreamKind::Subtitle),
      (
        Codec::DvbSubtitle,
        "dvb_subtitle",
        "DVB subtitles",
        StreamKind::Subtitle,
      ),
      (
        Codec::HdmvTextSubtitle,
        "hdmv_text_subtitle",
        "HDMV TextST",
        StreamKind::Subtitle,
      ),
      (Codec::Cea608, "cea608", "CEA-608", StreamKind::Subtitle),
      (Codec::Cea708, "cea708", "CEA-708", StreamKind::Subtitle),
      (Codec::VobButtons, "vob_buttons", "VobButtons", StreamKind::Buttons),
    ];
  }

  #[test]
  fn names_each_codec() {
    let codecs = Codec::EVERY_NAMED;
    for (codec, serialized, name, kind) in codecs {
      assert_eq!(codec.as_str(), serialized);
      assert_eq!(codec.name(), Some(name));
      assert_eq!(codec.to_string(), name);
      assert_eq!(codec.kind(), Some(kind));
    }
  }

  #[test]
  fn has_no_name_for_an_unknown_or_newer_codec() {
    assert_eq!(Codec::Unknown.as_str(), "unknown");
    assert_eq!(Codec::Unknown.name(), None);
    assert_eq!(Codec::Unknown.kind(), None);
    assert_eq!(Codec::Unknown.to_string(), "an unknown codec");
    let newer = Codec::Unrecognized(UnrecognizedValue::sample("future_codec"));
    assert_eq!(newer.as_str(), "future_codec");
    assert_eq!(newer.name(), None);
    assert_eq!(newer.kind(), None);
    assert_eq!(newer.to_string(), "future_codec");
  }
}
