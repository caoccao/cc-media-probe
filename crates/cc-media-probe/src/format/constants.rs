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

//! The serialized names and the library's names of the formats (`json-output.md` section 6.1).

/// The serialized name of `Format::Matroska`.
pub const MATROSKA_NAME: &str = "matroska";
/// The serialized name of `Format::WebM`.
pub const WEBM_NAME: &str = "webm";
/// The serialized name of `Format::Mp4`.
pub const MP4_NAME: &str = "mp4";
/// The serialized name of `Format::ThreeGpp`.
pub const THREE_GPP_NAME: &str = "three_gpp";
/// The serialized name of `Format::ThreeGpp2`.
pub const THREE_GPP2_NAME: &str = "three_gpp2";
/// The serialized name of `Format::F4v`.
pub const F4V_NAME: &str = "f4v";
/// The serialized name of `Format::QuickTime`.
pub const QUICKTIME_NAME: &str = "quicktime";
/// The serialized name of `Format::Avi`.
pub const AVI_NAME: &str = "avi";
/// The serialized name of `Format::MicroDvd`.
pub const MICRODVD_NAME: &str = "microdvd";
/// The serialized name of `Format::VobButtons`.
pub const VOB_BUTTONS_NAME: &str = "vob_buttons";
/// The serialized name of `Format::Amr`.
pub const AMR_NAME: &str = "amr";
/// The serialized name of `Format::Ogg`.
pub const OGG_NAME: &str = "ogg";
/// The serialized name of `Format::Flac`.
pub const FLAC_NAME: &str = "flac";
/// The serialized name of `Format::MpegTransportStream`.
pub const MPEG_TRANSPORT_STREAM_NAME: &str = "mpeg_transport_stream";
/// The serialized name of `Format::MpegProgramStream`.
pub const MPEG_PROGRAM_STREAM_NAME: &str = "mpeg_program_stream";
/// The serialized name of `Format::Wave`.
pub const WAVE_NAME: &str = "wave";
/// The serialized name of `Format::Rf64`.
pub const RF64_NAME: &str = "rf64";
/// The serialized name of `Format::Bw64`.
pub const BW64_NAME: &str = "bw64";
/// The serialized name of `Format::Wave64`.
pub const WAVE64_NAME: &str = "wave64";
/// The serialized name of `Format::CoreAudioFormat`.
pub const CORE_AUDIO_FORMAT_NAME: &str = "core_audio_format";
/// The serialized name of `Format::MpegAudio`.
pub const MPEG_AUDIO_NAME: &str = "mpeg_audio";
/// The serialized name of `Format::Adts`.
pub const ADTS_NAME: &str = "adts";
/// The serialized name of `Format::Adif`.
pub const ADIF_NAME: &str = "adif";
/// The serialized name of `Format::Ac3`.
pub const AC3_NAME: &str = "ac3";
/// The serialized name of `Format::EnhancedAc3`.
pub const ENHANCED_AC3_NAME: &str = "enhanced_ac3";
/// The serialized name of `Format::Dts`.
pub const DTS_NAME: &str = "dts";
/// The serialized name of `Format::TrueHd`.
pub const TRUEHD_NAME: &str = "truehd";
/// The serialized name of `Format::Tta`.
pub const TTA_NAME: &str = "tta";
/// The serialized name of `Format::WavPack`.
pub const WAVPACK_NAME: &str = "wavpack";
/// The serialized name of `Format::H264`.
pub const H264_NAME: &str = "h264";
/// The serialized name of `Format::H265`.
pub const H265_NAME: &str = "h265";
/// The serialized name of `Format::H266`.
pub const H266_NAME: &str = "h266";
/// The serialized name of `Format::Av1`.
pub const AV1_NAME: &str = "av1";
/// The serialized name of `Format::MpegVideo`.
pub const MPEG_VIDEO_NAME: &str = "mpeg_video";
/// The serialized name of `Format::Vc1`.
pub const VC1_NAME: &str = "vc1";
/// The serialized name of `Format::Dirac`.
pub const DIRAC_NAME: &str = "dirac";
/// The serialized name of `Format::Dv`.
pub const DV_NAME: &str = "dv";
/// The serialized name of `Format::Ivf`.
pub const IVF_NAME: &str = "ivf";
/// The serialized name of `Format::Flv`.
pub const FLV_NAME: &str = "flv";
/// The serialized name of `Format::RealMedia`.
pub const REALMEDIA_NAME: &str = "realmedia";
/// The serialized name of `Format::RealAudio`.
pub const REALAUDIO_NAME: &str = "realaudio";
/// The serialized name of `Format::Asf`.
pub const ASF_NAME: &str = "asf";
/// The serialized name of `Format::SubRip`.
pub const SUBRIP_NAME: &str = "subrip";
/// The serialized name of `Format::SubStationAlpha`.
pub const SUBSTATION_ALPHA_NAME: &str = "substation_alpha";
/// The serialized name of `Format::WebVtt`.
pub const WEBVTT_NAME: &str = "webvtt";
/// The serialized name of `Format::Usf`.
pub const USF_NAME: &str = "usf";
/// The serialized name of `Format::VobSub`.
pub const VOBSUB_NAME: &str = "vobsub";
/// The serialized name of `Format::Pgs`.
pub const PGS_NAME: &str = "pgs";
/// The serialized name of `Format::HdmvTextSubtitle`.
pub const HDMV_TEXT_SUBTITLE_NAME: &str = "hdmv_text_subtitle";
/// The serialized name of `Format::DvdVideo`.
pub const DVD_VIDEO_NAME: &str = "dvd_video";
/// The serialized name of `Format::IsoBaseMedia`.
pub const ISO_BASE_MEDIA_NAME: &str = "iso_base_media";
/// The serialized name of `Format::Riff`.
pub const RIFF_NAME: &str = "riff";
/// The serialized name of `Format::Toy`, the toy format of repository builds and fuzzing (plan section 7.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const TOY_NAME: &str = "toy";

/// The library's name of `Format::Matroska`.
pub const MATROSKA_TITLE: &str = "Matroska";
/// The library's name of `Format::WebM`.
pub const WEBM_TITLE: &str = "WebM";
/// The library's name of `Format::Mp4`.
pub const MP4_TITLE: &str = "MP4";
/// The library's name of `Format::ThreeGpp`.
pub const THREE_GPP_TITLE: &str = "3GPP";
/// The library's name of `Format::ThreeGpp2`.
pub const THREE_GPP2_TITLE: &str = "3GPP2";
/// The library's name of `Format::F4v`.
pub const F4V_TITLE: &str = "F4V";
/// The library's name of `Format::QuickTime`.
pub const QUICKTIME_TITLE: &str = "QuickTime";
/// The library's name of `Format::Avi`.
pub const AVI_TITLE: &str = "AVI";
/// The library's name of `Format::MicroDvd`.
pub const MICRODVD_TITLE: &str = "MicroDVD";
/// The library's name of `Format::VobButtons`.
pub const VOB_BUTTONS_TITLE: &str = "VobButtons";
/// The library's name of `Format::Amr`.
pub const AMR_TITLE: &str = "AMR";
/// The library's name of `Format::Ogg`.
pub const OGG_TITLE: &str = "Ogg";
/// The library's name of `Format::Flac`.
pub const FLAC_TITLE: &str = "FLAC";
/// The library's name of `Format::MpegTransportStream`.
pub const MPEG_TRANSPORT_STREAM_TITLE: &str = "MPEG Transport Stream";
/// The library's name of `Format::MpegProgramStream`.
pub const MPEG_PROGRAM_STREAM_TITLE: &str = "MPEG Program Stream";
/// The library's name of `Format::Wave`.
pub const WAVE_TITLE: &str = "WAVE";
/// The library's name of `Format::Rf64`.
pub const RF64_TITLE: &str = "RF64";
/// The library's name of `Format::Bw64`.
pub const BW64_TITLE: &str = "BW64";
/// The library's name of `Format::Wave64`.
pub const WAVE64_TITLE: &str = "Wave64";
/// The library's name of `Format::CoreAudioFormat`.
pub const CORE_AUDIO_FORMAT_TITLE: &str = "Core Audio Format";
/// The library's name of `Format::MpegAudio`.
pub const MPEG_AUDIO_TITLE: &str = "MPEG Audio";
/// The library's name of `Format::Adts`.
pub const ADTS_TITLE: &str = "ADTS";
/// The library's name of `Format::Adif`.
pub const ADIF_TITLE: &str = "ADIF";
/// The library's name of `Format::Ac3`.
pub const AC3_TITLE: &str = "AC-3";
/// The library's name of `Format::EnhancedAc3`.
pub const ENHANCED_AC3_TITLE: &str = "E-AC-3";
/// The library's name of `Format::Dts`.
pub const DTS_TITLE: &str = "DTS";
/// The library's name of `Format::TrueHd`.
pub const TRUEHD_TITLE: &str = "TrueHD";
/// The library's name of `Format::Tta`.
pub const TTA_TITLE: &str = "TTA";
/// The library's name of `Format::WavPack`.
pub const WAVPACK_TITLE: &str = "WavPack";
/// The library's name of `Format::H264`.
pub const H264_TITLE: &str = "H.264";
/// The library's name of `Format::H265`.
pub const H265_TITLE: &str = "H.265";
/// The library's name of `Format::H266`.
pub const H266_TITLE: &str = "H.266";
/// The library's name of `Format::Av1`.
pub const AV1_TITLE: &str = "AV1";
/// The library's name of `Format::MpegVideo`.
pub const MPEG_VIDEO_TITLE: &str = "MPEG-1/2 Video";
/// The library's name of `Format::Vc1`.
pub const VC1_TITLE: &str = "VC-1";
/// The library's name of `Format::Dirac`.
pub const DIRAC_TITLE: &str = "Dirac";
/// The library's name of `Format::Dv`.
pub const DV_TITLE: &str = "DV";
/// The library's name of `Format::Ivf`.
pub const IVF_TITLE: &str = "IVF";
/// The library's name of `Format::Flv`.
pub const FLV_TITLE: &str = "FLV";
/// The library's name of `Format::RealMedia`.
pub const REALMEDIA_TITLE: &str = "RealMedia";
/// The library's name of `Format::RealAudio`.
pub const REALAUDIO_TITLE: &str = "RealAudio";
/// The library's name of `Format::Asf`.
pub const ASF_TITLE: &str = "ASF";
/// The library's name of `Format::SubRip`.
pub const SUBRIP_TITLE: &str = "SubRip";
/// The library's name of `Format::SubStationAlpha`.
pub const SUBSTATION_ALPHA_TITLE: &str = "SSA/ASS";
/// The library's name of `Format::WebVtt`.
pub const WEBVTT_TITLE: &str = "WebVTT";
/// The library's name of `Format::Usf`.
pub const USF_TITLE: &str = "USF";
/// The library's name of `Format::VobSub`.
pub const VOBSUB_TITLE: &str = "VobSub";
/// The library's name of `Format::Pgs`.
pub const PGS_TITLE: &str = "PGS";
/// The library's name of `Format::HdmvTextSubtitle`.
pub const HDMV_TEXT_SUBTITLE_TITLE: &str = "HDMV TextST";
/// The library's name of `Format::DvdVideo`.
pub const DVD_VIDEO_TITLE: &str = "DVD-Video";
/// The library's name of `Format::IsoBaseMedia`.
pub const ISO_BASE_MEDIA_TITLE: &str = "ISO base media";
/// The library's name of `Format::Riff`.
pub const RIFF_TITLE: &str = "RIFF";
/// The library's name of `Format::Toy`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const TOY_TITLE: &str = "Toy";

/// The serialized name of `SupportLevel::Probed`, which the CLI's detection block shows (`cli.md` section 8.5).
pub const PROBED_NAME: &str = "probed";
/// The serialized name of `SupportLevel::DetectOnly`.
pub const DETECT_ONLY_NAME: &str = "detect_only";
