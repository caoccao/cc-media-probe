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

//! `Format`, one variant per entry of the detection inventory and one per family (`api.md` section 6.4).

use std::fmt;

use super::SupportLevel;
use super::constants::{
  AC3_NAME, AC3_TITLE, ADIF_NAME, ADIF_TITLE, ADTS_NAME, ADTS_TITLE, AMR_NAME, AMR_TITLE, ASF_NAME, ASF_TITLE,
  AV1_NAME, AV1_TITLE, AVI_NAME, AVI_TITLE, BW64_NAME, BW64_TITLE, CORE_AUDIO_FORMAT_NAME, CORE_AUDIO_FORMAT_TITLE,
  DIRAC_NAME, DIRAC_TITLE, DTS_NAME, DTS_TITLE, DV_NAME, DV_TITLE, DVD_VIDEO_NAME, DVD_VIDEO_TITLE, ENHANCED_AC3_NAME,
  ENHANCED_AC3_TITLE, F4V_NAME, F4V_TITLE, FLAC_NAME, FLAC_TITLE, FLV_NAME, FLV_TITLE, H264_NAME, H264_TITLE,
  H265_NAME, H265_TITLE, H266_NAME, H266_TITLE, HDMV_TEXT_SUBTITLE_NAME, HDMV_TEXT_SUBTITLE_TITLE, ISO_BASE_MEDIA_NAME,
  ISO_BASE_MEDIA_TITLE, IVF_NAME, IVF_TITLE, MATROSKA_NAME, MATROSKA_TITLE, MICRODVD_NAME, MICRODVD_TITLE, MP4_NAME,
  MP4_TITLE, MPEG_AUDIO_NAME, MPEG_AUDIO_TITLE, MPEG_PROGRAM_STREAM_NAME, MPEG_PROGRAM_STREAM_TITLE,
  MPEG_TRANSPORT_STREAM_NAME, MPEG_TRANSPORT_STREAM_TITLE, MPEG_VIDEO_NAME, MPEG_VIDEO_TITLE, OGG_NAME, OGG_TITLE,
  PGS_NAME, PGS_TITLE, QUICKTIME_NAME, QUICKTIME_TITLE, REALAUDIO_NAME, REALAUDIO_TITLE, REALMEDIA_NAME,
  REALMEDIA_TITLE, RF64_NAME, RF64_TITLE, RIFF_NAME, RIFF_TITLE, SUBRIP_NAME, SUBRIP_TITLE, SUBSTATION_ALPHA_NAME,
  SUBSTATION_ALPHA_TITLE, THREE_GPP_NAME, THREE_GPP_TITLE, THREE_GPP2_NAME, THREE_GPP2_TITLE, TRUEHD_NAME,
  TRUEHD_TITLE, TTA_NAME, TTA_TITLE, USF_NAME, USF_TITLE, VC1_NAME, VC1_TITLE, VOB_BUTTONS_NAME, VOB_BUTTONS_TITLE,
  VOBSUB_NAME, VOBSUB_TITLE, WAVE_NAME, WAVE_TITLE, WAVE64_NAME, WAVE64_TITLE, WAVPACK_NAME, WAVPACK_TITLE, WEBM_NAME,
  WEBM_TITLE, WEBVTT_NAME, WEBVTT_TITLE,
};
#[cfg(any(fuzzing, cc_media_probe_repository))]
use super::constants::{TOY_NAME, TOY_TITLE};
use crate::string_enumeration::string_enumeration;

string_enumeration! {
  /// The identity of a container format: one variant per entry of the detection inventory, which G3.5 freezes,
  /// and one per family. A family, `IsoBaseMedia` or `Riff`, is reported when detection is certain of the family
  /// only (plan section 8.6).
  ///
  /// ```
  /// use cc_media_probe::Format;
  /// use cc_media_probe::model::SupportLevel;
  ///
  /// assert_eq!(Format::Mp4.name(), "MP4");
  /// assert_eq!(Format::Mp4.as_str(), "mp4");
  /// assert_eq!(Format::Mp4.family(), Some(Format::IsoBaseMedia));
  /// assert!(Format::IsoBaseMedia.is_family());
  /// assert_eq!(Format::Avi.support(), Some(SupportLevel::Probed));
  /// assert_eq!(Format::WebM.to_string(), "WebM");
  /// ```
  Format (
    /// The library's name for the format, such as "MP4", or for a format that a newer version wrote, the name it
    /// wrote.
    ///
    /// ```
    /// use cc_media_probe::MediaReport;
    ///
    /// fn container(report: &MediaReport) -> &str {
    ///     report.format().name()
    /// }
    /// ```
    pub fn name
  ) {
    /// Matroska (RFC 9559).
    Matroska => MATROSKA_NAME, MATROSKA_TITLE,
    /// WebM, the Matroska profile of the WebM project.
    WebM => WEBM_NAME, WEBM_TITLE,
    /// MP4 (ISO/IEC 14496-14), of the ISO base media family.
    Mp4 => MP4_NAME, MP4_TITLE,
    /// 3GPP (3GPP TS 26.244), of the ISO base media family.
    ThreeGpp => THREE_GPP_NAME, THREE_GPP_TITLE,
    /// 3GPP2 (3GPP2 C.S0050), of the ISO base media family.
    ThreeGpp2 => THREE_GPP2_NAME, THREE_GPP2_TITLE,
    /// F4V, of the ISO base media family.
    F4v => F4V_NAME, F4V_TITLE,
    /// QuickTime, which the walker of the ISO base media family reads.
    QuickTime => QUICKTIME_NAME, QUICKTIME_TITLE,
    /// AVI, of the RIFF family.
    Avi => AVI_NAME, AVI_TITLE,
    /// MicroDVD, subtitle lines that start with their first and last frame numbers.
    MicroDvd => MICRODVD_NAME, MICRODVD_TITLE,
    /// VobButtons, a file of DVD menu buttons, which only a file-name hint names (R22).
    VobButtons => VOB_BUTTONS_NAME, VOB_BUTTONS_TITLE,
    /// AMR and AMR-WB speech in their storage format (RFC 4867).
    Amr => AMR_NAME, AMR_TITLE,
    /// Ogg (RFC 3533).
    Ogg => OGG_NAME, OGG_TITLE,
    /// Native FLAC (RFC 9639).
    Flac => FLAC_NAME, FLAC_TITLE,
    /// The MPEG-2 transport stream (ITU-T H.222.0), in packets of 188 bytes, source packets of 192 and packets of 204.
    MpegTransportStream => MPEG_TRANSPORT_STREAM_NAME, MPEG_TRANSPORT_STREAM_TITLE,
    /// The MPEG-2 program stream (ITU-T H.222.0) and the MPEG-1 system stream (ISO/IEC 11172-1).
    MpegProgramStream => MPEG_PROGRAM_STREAM_NAME, MPEG_PROGRAM_STREAM_TITLE,
    /// WAVE, of the RIFF family.
    Wave => WAVE_NAME, WAVE_TITLE,
    /// RF64 (EBU Tech 3306).
    Rf64 => RF64_NAME, RF64_TITLE,
    /// BW64 (ITU-R BS.2088).
    Bw64 => BW64_NAME, BW64_TITLE,
    /// Wave64, a relative of WAVE with 64-bit sizes and GUIDs for its chunk identifiers.
    Wave64 => WAVE64_NAME, WAVE64_TITLE,
    /// The Core Audio Format.
    CoreAudioFormat => CORE_AUDIO_FORMAT_NAME, CORE_AUDIO_FORMAT_TITLE,
    /// A stream of MPEG-1 or MPEG-2 audio frames, Layers I to III (ISO/IEC 11172-3 and 13818-3).
    MpegAudio => MPEG_AUDIO_NAME, MPEG_AUDIO_TITLE,
    /// AAC in ADTS frames (ISO/IEC 13818-7).
    Adts => ADTS_NAME, ADTS_TITLE,
    /// AAC after an ADIF header (ISO/IEC 13818-7).
    Adif => ADIF_NAME, ADIF_TITLE,
    /// An AC-3 stream (ETSI TS 102 366).
    Ac3 => AC3_NAME, AC3_TITLE,
    /// An E-AC-3 stream (ETSI TS 102 366, annex E).
    EnhancedAc3 => ENHANCED_AC3_NAME, ENHANCED_AC3_TITLE,
    /// A DTS stream, DTS-HD included (ETSI TS 102 114).
    Dts => DTS_NAME, DTS_TITLE,
    /// A TrueHD stream.
    TrueHd => TRUEHD_NAME, TRUEHD_TITLE,
    /// TTA, the True Audio format.
    Tta => TTA_NAME, TTA_TITLE,
    /// WavPack.
    WavPack => WAVPACK_NAME, WAVPACK_TITLE,
    /// An H.264 byte stream (ITU-T H.264, annex B).
    H264 => H264_NAME, H264_TITLE,
    /// An H.265 byte stream (ITU-T H.265, annex B).
    H265 => H265_NAME, H265_TITLE,
    /// An H.266 byte stream (ITU-T H.266, annex B).
    H266 => H266_NAME, H266_TITLE,
    /// AV1 OBUs in the low overhead bitstream format.
    Av1 => AV1_NAME, AV1_TITLE,
    /// An MPEG-1 or MPEG-2 video stream (ISO/IEC 11172-2; ITU-T H.262).
    MpegVideo => MPEG_VIDEO_NAME, MPEG_VIDEO_TITLE,
    /// A VC-1 stream of the advanced profile (SMPTE ST 421).
    Vc1 => VC1_NAME, VC1_TITLE,
    /// A Dirac stream (SMPTE ST 2042-1).
    Dirac => DIRAC_NAME, DIRAC_TITLE,
    /// A DV stream of DIF sequences (IEC 61834-2).
    Dv => DV_NAME, DV_TITLE,
    /// IVF.
    Ivf => IVF_NAME, IVF_TITLE,
    /// FLV.
    Flv => FLV_NAME, FLV_TITLE,
    /// RealMedia.
    RealMedia => REALMEDIA_NAME, REALMEDIA_TITLE,
    /// RealAudio of the `.ra` header.
    RealAudio => REALAUDIO_NAME, REALAUDIO_TITLE,
    /// ASF, the structure of WMV and WMA files.
    Asf => ASF_NAME, ASF_TITLE,
    /// SubRip subtitles.
    SubRip => SUBRIP_NAME, SUBRIP_TITLE,
    /// SubStation Alpha and Advanced SubStation Alpha subtitles.
    SubStationAlpha => SUBSTATION_ALPHA_NAME, SUBSTATION_ALPHA_TITLE,
    /// WebVTT (W3C).
    WebVtt => WEBVTT_NAME, WEBVTT_TITLE,
    /// The Universal Subtitle Format.
    Usf => USF_NAME, USF_TITLE,
    /// A VobSub index file.
    VobSub => VOBSUB_NAME, VOBSUB_TITLE,
    /// Presentation graphic stream subtitles.
    Pgs => PGS_NAME, PGS_TITLE,
    /// HDMV text subtitles.
    HdmvTextSubtitle => HDMV_TEXT_SUBTITLE_NAME, HDMV_TEXT_SUBTITLE_TITLE,
    /// A DVD-Video information file of the video manager or a title set.
    DvdVideo => DVD_VIDEO_NAME, DVD_VIDEO_TITLE,
    /// The ISO base media family (ISO/IEC 14496-12), when no known brand names its type.
    IsoBaseMedia => ISO_BASE_MEDIA_NAME, ISO_BASE_MEDIA_TITLE,
    /// The RIFF family, when its form type is not one that this version lists.
    Riff => RIFF_NAME, RIFF_TITLE,
    /// The toy format of this project's tests (`docs/design/toy-format.md`), compiled only in repository builds and
    /// for fuzzing, so that no published build has it (plan section 7.2).
    #[doc(hidden)]
    Toy if any(fuzzing, cc_media_probe_repository) => TOY_NAME, TOY_TITLE,
  }
}

impl Format {
  /// Whether this version probes the format or only detects it, or `None` for a format that a newer version
  /// wrote. Version `0.1.0` probes Matroska, WebM, the ISO base media family and its formats, and AVI; it detects
  /// the others, each of which a later release probes (`docs/design/detection.md` section 3). The family `Riff` is
  /// detect-only: its walker depends on the specific type, so a probe of the family alone ends with the error of
  /// kind `UnsupportedFormat` (`api.md` section 5.1).
  ///
  /// ```
  /// use cc_media_probe::Format;
  /// use cc_media_probe::model::SupportLevel;
  ///
  /// assert_eq!(Format::Riff.support(), Some(SupportLevel::DetectOnly));
  /// assert_eq!(Format::Flac.support(), Some(SupportLevel::DetectOnly));
  /// ```
  #[must_use]
  pub fn support(&self) -> Option<SupportLevel> {
    match self {
      Format::Matroska
      | Format::WebM
      | Format::Mp4
      | Format::ThreeGpp
      | Format::ThreeGpp2
      | Format::F4v
      | Format::QuickTime
      | Format::Avi
      | Format::IsoBaseMedia => Some(SupportLevel::Probed),
      #[cfg(any(fuzzing, cc_media_probe_repository))]
      Format::Toy => Some(SupportLevel::Probed),
      Format::Unrecognized(_) => None,
      _ => Some(SupportLevel::DetectOnly),
    }
  }

  /// Whether the value names a family rather than a specific format; false for a format that a newer version
  /// wrote.
  ///
  /// ```
  /// use cc_media_probe::Format;
  ///
  /// assert!(Format::Riff.is_family());
  /// assert!(!Format::Avi.is_family());
  /// ```
  #[must_use]
  pub fn is_family(&self) -> bool {
    matches!(self, Format::IsoBaseMedia | Format::Riff)
  }

  /// The family that the format belongs to, such as `IsoBaseMedia` for `Mp4`, or `None` for a family, a format of
  /// no family and a format that a newer version wrote.
  ///
  /// ```
  /// use cc_media_probe::Format;
  ///
  /// assert_eq!(Format::Avi.family(), Some(Format::Riff));
  /// assert_eq!(Format::Wave.family(), Some(Format::Riff));
  /// assert_eq!(Format::Matroska.family(), None);
  /// ```
  #[must_use]
  pub fn family(&self) -> Option<Format> {
    match self {
      Format::Mp4 | Format::ThreeGpp | Format::ThreeGpp2 | Format::F4v | Format::QuickTime => {
        Some(Format::IsoBaseMedia)
      }
      Format::Avi | Format::Wave => Some(Format::Riff),
      _ => None,
    }
  }

  /// Whether the format has sample descriptions, as the ISO base media family has, `IsoBaseMedia` itself included,
  /// and no other format of this version (`api.md` section 6.3); `None` for a format of a newer version, which only
  /// its version knows.
  #[cfg(feature = "serde")]
  pub(crate) fn has_sample_descriptions(&self) -> Option<bool> {
    match self {
      Format::Unrecognized(_) => None,
      _ => Some(*self == Format::IsoBaseMedia || self.family() == Some(Format::IsoBaseMedia)),
    }
  }
}

impl fmt::Display for Format {
  /// Writes the library's name, as `name()` returns it.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.name())
  }
}

#[cfg(test)]
mod tests {
  use super::Format;
  use crate::model::{SupportLevel, UnrecognizedValue};

  #[test]
  fn names_each_format() {
    let formats = [
      (Format::Matroska, "matroska", "Matroska", None),
      (Format::WebM, "webm", "WebM", None),
      (Format::Mp4, "mp4", "MP4", Some(Format::IsoBaseMedia)),
      (Format::ThreeGpp, "three_gpp", "3GPP", Some(Format::IsoBaseMedia)),
      (Format::ThreeGpp2, "three_gpp2", "3GPP2", Some(Format::IsoBaseMedia)),
      (Format::F4v, "f4v", "F4V", Some(Format::IsoBaseMedia)),
      (Format::QuickTime, "quicktime", "QuickTime", Some(Format::IsoBaseMedia)),
      (Format::Avi, "avi", "AVI", Some(Format::Riff)),
      (Format::MicroDvd, "microdvd", "MicroDVD", None),
      (Format::VobButtons, "vob_buttons", "VobButtons", None),
      (Format::Amr, "amr", "AMR", None),
      (Format::Ogg, "ogg", "Ogg", None),
      (Format::Flac, "flac", "FLAC", None),
      (
        Format::MpegTransportStream,
        "mpeg_transport_stream",
        "MPEG Transport Stream",
        None,
      ),
      (
        Format::MpegProgramStream,
        "mpeg_program_stream",
        "MPEG Program Stream",
        None,
      ),
      (Format::Wave, "wave", "WAVE", Some(Format::Riff)),
      (Format::Rf64, "rf64", "RF64", None),
      (Format::Bw64, "bw64", "BW64", None),
      (Format::Wave64, "wave64", "Wave64", None),
      (Format::CoreAudioFormat, "core_audio_format", "Core Audio Format", None),
      (Format::MpegAudio, "mpeg_audio", "MPEG Audio", None),
      (Format::Adts, "adts", "ADTS", None),
      (Format::Adif, "adif", "ADIF", None),
      (Format::Ac3, "ac3", "AC-3", None),
      (Format::EnhancedAc3, "enhanced_ac3", "E-AC-3", None),
      (Format::Dts, "dts", "DTS", None),
      (Format::TrueHd, "truehd", "TrueHD", None),
      (Format::Tta, "tta", "TTA", None),
      (Format::WavPack, "wavpack", "WavPack", None),
      (Format::H264, "h264", "H.264", None),
      (Format::H265, "h265", "H.265", None),
      (Format::H266, "h266", "H.266", None),
      (Format::Av1, "av1", "AV1", None),
      (Format::MpegVideo, "mpeg_video", "MPEG-1/2 Video", None),
      (Format::Vc1, "vc1", "VC-1", None),
      (Format::Dirac, "dirac", "Dirac", None),
      (Format::Dv, "dv", "DV", None),
      (Format::Ivf, "ivf", "IVF", None),
      (Format::Flv, "flv", "FLV", None),
      (Format::RealMedia, "realmedia", "RealMedia", None),
      (Format::RealAudio, "realaudio", "RealAudio", None),
      (Format::Asf, "asf", "ASF", None),
      (Format::SubRip, "subrip", "SubRip", None),
      (Format::SubStationAlpha, "substation_alpha", "SSA/ASS", None),
      (Format::WebVtt, "webvtt", "WebVTT", None),
      (Format::Usf, "usf", "USF", None),
      (Format::VobSub, "vobsub", "VobSub", None),
      (Format::Pgs, "pgs", "PGS", None),
      (Format::HdmvTextSubtitle, "hdmv_text_subtitle", "HDMV TextST", None),
      (Format::DvdVideo, "dvd_video", "DVD-Video", None),
      (Format::IsoBaseMedia, "iso_base_media", "ISO base media", None),
      (Format::Riff, "riff", "RIFF", None),
    ];
    for (format, serialized, name, family) in formats {
      assert_eq!(format.as_str(), serialized);
      assert_eq!(format.name(), name);
      assert_eq!(format.to_string(), name);
      assert_eq!(format.family(), family);
      assert_eq!(
        format.is_family(),
        matches!(format, Format::IsoBaseMedia | Format::Riff)
      );
    }
  }

  #[test]
  fn tells_probed_formats_from_detected_ones() {
    let probed = [
      Format::Matroska,
      Format::WebM,
      Format::Mp4,
      Format::ThreeGpp,
      Format::ThreeGpp2,
      Format::F4v,
      Format::QuickTime,
      Format::Avi,
      Format::IsoBaseMedia,
    ];
    for format in probed {
      assert_eq!(format.support(), Some(SupportLevel::Probed), "{format}");
    }
    for format in [
      Format::Riff,
      Format::MicroDvd,
      Format::Flac,
      Format::Wave,
      Format::DvdVideo,
    ] {
      assert_eq!(format.support(), Some(SupportLevel::DetectOnly), "{format}");
    }
  }

  #[test]
  fn keeps_a_format_of_a_newer_version() {
    let newer = Format::Unrecognized(UnrecognizedValue::sample("holographic"));
    assert_eq!(newer.as_str(), "holographic");
    assert_eq!(newer.name(), "holographic");
    assert_eq!(newer.support(), None);
    assert!(!newer.is_family());
    assert_eq!(newer.family(), None);
  }
}
