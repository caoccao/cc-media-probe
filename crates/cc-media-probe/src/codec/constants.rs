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

//! The serialized names and the library's names of the codecs (`json-output.md` section 6.1).

/// The display of a codec that the file named and this version does not know, without a raw identifier to show.
pub const UNKNOWN_CODEC_TEXT: &str = "an unknown codec";

/// The serialized name of `Codec::H264`.
pub const H264_NAME: &str = "h264";
/// The serialized name of `Codec::H265`.
pub const H265_NAME: &str = "h265";
/// The serialized name of `Codec::H266`.
pub const H266_NAME: &str = "h266";
/// The serialized name of `Codec::Av1`.
pub const AV1_NAME: &str = "av1";
/// The serialized name of `Codec::Vp8`.
pub const VP8_NAME: &str = "vp8";
/// The serialized name of `Codec::Vp9`.
pub const VP9_NAME: &str = "vp9";
/// The serialized name of `Codec::Mpeg1Video`.
pub const MPEG1_VIDEO_NAME: &str = "mpeg1_video";
/// The serialized name of `Codec::Mpeg2Video`.
pub const MPEG2_VIDEO_NAME: &str = "mpeg2_video";
/// The serialized name of `Codec::Mpeg4Visual`.
pub const MPEG4_VISUAL_NAME: &str = "mpeg4_visual";
/// The serialized name of `Codec::H263`.
pub const H263_NAME: &str = "h263";
/// The serialized name of `Codec::Vc1`.
pub const VC1_NAME: &str = "vc1";
/// The serialized name of `Codec::Theora`.
pub const THEORA_NAME: &str = "theora";
/// The serialized name of `Codec::Dirac`.
pub const DIRAC_NAME: &str = "dirac";
/// The serialized name of `Codec::ProRes`.
pub const PRORES_NAME: &str = "prores";
/// The serialized name of `Codec::Dv`.
pub const DV_NAME: &str = "dv";
/// The serialized name of `Codec::Ffv1`.
pub const FFV1_NAME: &str = "ffv1";
/// The serialized name of `Codec::MotionJpeg`.
pub const MOTION_JPEG_NAME: &str = "motion_jpeg";
/// The serialized name of `Codec::WindowsMediaVideo7`.
pub const WINDOWS_MEDIA_VIDEO7_NAME: &str = "windows_media_video7";
/// The serialized name of `Codec::WindowsMediaVideo8`.
pub const WINDOWS_MEDIA_VIDEO8_NAME: &str = "windows_media_video8";
/// The serialized name of `Codec::RealVideo1`.
pub const REAL_VIDEO1_NAME: &str = "realvideo1";
/// The serialized name of `Codec::RealVideoG2`.
pub const REAL_VIDEO_G2_NAME: &str = "realvideo_g2";
/// The serialized name of `Codec::RealVideo8`.
pub const REAL_VIDEO8_NAME: &str = "realvideo8";
/// The serialized name of `Codec::RealVideo9`.
pub const REAL_VIDEO9_NAME: &str = "realvideo9";
/// The serialized name of `Codec::UncompressedVideo`.
pub const UNCOMPRESSED_VIDEO_NAME: &str = "uncompressed_video";
/// The serialized name of `Codec::Aac`.
pub const AAC_NAME: &str = "aac";
/// The serialized name of `Codec::MpegAudio`.
pub const MPEG_AUDIO_NAME: &str = "mpeg_audio";
/// The serialized name of `Codec::Ac3`.
pub const AC3_NAME: &str = "ac3";
/// The serialized name of `Codec::EnhancedAc3`.
pub const ENHANCED_AC3_NAME: &str = "enhanced_ac3";
/// The serialized name of `Codec::Ac4`.
pub const AC4_NAME: &str = "ac4";
/// The serialized name of `Codec::Dts`.
pub const DTS_NAME: &str = "dts";
/// The serialized name of `Codec::DtsUhd`.
pub const DTS_UHD_NAME: &str = "dts_uhd";
/// The serialized name of `Codec::TrueHd`.
pub const TRUEHD_NAME: &str = "truehd";
/// The serialized name of `Codec::MeridianLosslessPacking`.
pub const MERIDIAN_LOSSLESS_PACKING_NAME: &str = "meridian_lossless_packing";
/// The serialized name of `Codec::Flac`.
pub const FLAC_NAME: &str = "flac";
/// The serialized name of `Codec::Opus`.
pub const OPUS_NAME: &str = "opus";
/// The serialized name of `Codec::Vorbis`.
pub const VORBIS_NAME: &str = "vorbis";
/// The serialized name of `Codec::Alac`.
pub const ALAC_NAME: &str = "alac";
/// The serialized name of `Codec::Pcm`.
pub const PCM_NAME: &str = "pcm";
/// The serialized name of `Codec::Amr`.
pub const AMR_NAME: &str = "amr";
/// The serialized name of `Codec::AmrWideband`.
pub const AMR_WIDEBAND_NAME: &str = "amr_wideband";
/// The serialized name of `Codec::Evrc`.
pub const EVRC_NAME: &str = "evrc";
/// The serialized name of `Codec::Qcelp`.
pub const QCELP_NAME: &str = "qcelp";
/// The serialized name of `Codec::Smv`.
pub const SMV_NAME: &str = "smv";
/// The serialized name of `Codec::WavPack`.
pub const WAVPACK_NAME: &str = "wavpack";
/// The serialized name of `Codec::Tta`.
pub const TTA_NAME: &str = "tta";
/// The serialized name of `Codec::Speex`.
pub const SPEEX_NAME: &str = "speex";
/// The serialized name of `Codec::WindowsMediaAudio`.
pub const WINDOWS_MEDIA_AUDIO_NAME: &str = "windows_media_audio";
/// The serialized name of `Codec::WindowsMediaAudioProfessional`.
pub const WINDOWS_MEDIA_AUDIO_PROFESSIONAL_NAME: &str = "windows_media_audio_professional";
/// The serialized name of `Codec::WindowsMediaAudioLossless`.
pub const WINDOWS_MEDIA_AUDIO_LOSSLESS_NAME: &str = "windows_media_audio_lossless";
/// The serialized name of `Codec::WindowsMediaAudioVoice`.
pub const WINDOWS_MEDIA_AUDIO_VOICE_NAME: &str = "windows_media_audio_voice";
/// The serialized name of `Codec::RealAudio1`.
pub const REAL_AUDIO1_NAME: &str = "realaudio1";
/// The serialized name of `Codec::RealAudio2`.
pub const REAL_AUDIO2_NAME: &str = "realaudio2";
/// The serialized name of `Codec::Cook`.
pub const COOK_NAME: &str = "cook";
/// The serialized name of `Codec::Sipro`.
pub const SIPRO_NAME: &str = "sipro";
/// The serialized name of `Codec::Atrac3`.
pub const ATRAC3_NAME: &str = "atrac3";
/// The serialized name of `Codec::RealAudioLossless`.
pub const REAL_AUDIO_LOSSLESS_NAME: &str = "realaudio_lossless";
/// The serialized name of `Codec::WebVtt`.
pub const WEBVTT_NAME: &str = "webvtt";
/// The serialized name of `Codec::PlainText`.
pub const PLAIN_TEXT_NAME: &str = "plain_text";
/// The serialized name of `Codec::SubStationAlpha`.
pub const SUB_STATION_ALPHA_NAME: &str = "substation_alpha";
/// The serialized name of `Codec::AdvancedSubStationAlpha`.
pub const ADVANCED_SUB_STATION_ALPHA_NAME: &str = "advanced_substation_alpha";
/// The serialized name of `Codec::Usf`.
pub const USF_NAME: &str = "usf";
/// The serialized name of `Codec::Kate`.
pub const KATE_NAME: &str = "kate";
/// The serialized name of `Codec::ThreeGppTimedText`.
pub const THREE_GPP_TIMED_TEXT_NAME: &str = "three_gpp_timed_text";
/// The serialized name of `Codec::QuickTimeText`.
pub const QUICKTIME_TEXT_NAME: &str = "quicktime_text";
/// The serialized name of `Codec::Ttml`.
pub const TTML_NAME: &str = "ttml";
/// The serialized name of `Codec::Pgs`.
pub const PGS_NAME: &str = "pgs";
/// The serialized name of `Codec::VobSub`.
pub const VOBSUB_NAME: &str = "vobsub";
/// The serialized name of `Codec::DvbSubtitle`.
pub const DVB_SUBTITLE_NAME: &str = "dvb_subtitle";
/// The serialized name of `Codec::HdmvTextSubtitle`.
pub const HDMV_TEXT_SUBTITLE_NAME: &str = "hdmv_text_subtitle";
/// The serialized name of `Codec::Cea608`.
pub const CEA608_NAME: &str = "cea608";
/// The serialized name of `Codec::Cea708`.
pub const CEA708_NAME: &str = "cea708";
/// The serialized name of `Codec::VobButtons`.
pub const VOB_BUTTONS_NAME: &str = "vob_buttons";
/// The serialized name of `Codec::Toy`, the toy codec of repository builds and fuzzing (plan section 7.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const TOY_NAME: &str = "toy";
/// The serialized name of `Codec::Unknown`.
pub const UNKNOWN_NAME: &str = "unknown";

/// The library's name of `Codec::H264`.
pub const H264_TITLE: &str = "H.264";
/// The library's name of `Codec::H265`.
pub const H265_TITLE: &str = "H.265";
/// The library's name of `Codec::H266`.
pub const H266_TITLE: &str = "H.266";
/// The library's name of `Codec::Av1`.
pub const AV1_TITLE: &str = "AV1";
/// The library's name of `Codec::Vp8`.
pub const VP8_TITLE: &str = "VP8";
/// The library's name of `Codec::Vp9`.
pub const VP9_TITLE: &str = "VP9";
/// The library's name of `Codec::Mpeg1Video`.
pub const MPEG1_VIDEO_TITLE: &str = "MPEG-1 Video";
/// The library's name of `Codec::Mpeg2Video`.
pub const MPEG2_VIDEO_TITLE: &str = "MPEG-2 Video";
/// The library's name of `Codec::Mpeg4Visual`.
pub const MPEG4_VISUAL_TITLE: &str = "MPEG-4 Visual";
/// The library's name of `Codec::H263`.
pub const H263_TITLE: &str = "H.263";
/// The library's name of `Codec::Vc1`.
pub const VC1_TITLE: &str = "VC-1";
/// The library's name of `Codec::Theora`.
pub const THEORA_TITLE: &str = "Theora";
/// The library's name of `Codec::Dirac`.
pub const DIRAC_TITLE: &str = "Dirac";
/// The library's name of `Codec::ProRes`.
pub const PRORES_TITLE: &str = "ProRes";
/// The library's name of `Codec::Dv`.
pub const DV_TITLE: &str = "DV";
/// The library's name of `Codec::Ffv1`.
pub const FFV1_TITLE: &str = "FFV1";
/// The library's name of `Codec::MotionJpeg`.
pub const MOTION_JPEG_TITLE: &str = "Motion JPEG";
/// The library's name of `Codec::WindowsMediaVideo7`.
pub const WINDOWS_MEDIA_VIDEO7_TITLE: &str = "Windows Media Video 7";
/// The library's name of `Codec::WindowsMediaVideo8`.
pub const WINDOWS_MEDIA_VIDEO8_TITLE: &str = "Windows Media Video 8";
/// The library's name of `Codec::RealVideo1`.
pub const REAL_VIDEO1_TITLE: &str = "RealVideo 1.0";
/// The library's name of `Codec::RealVideoG2`.
pub const REAL_VIDEO_G2_TITLE: &str = "RealVideo G2";
/// The library's name of `Codec::RealVideo8`.
pub const REAL_VIDEO8_TITLE: &str = "RealVideo 8";
/// The library's name of `Codec::RealVideo9`.
pub const REAL_VIDEO9_TITLE: &str = "RealVideo 9";
/// The library's name of `Codec::UncompressedVideo`.
pub const UNCOMPRESSED_VIDEO_TITLE: &str = "Uncompressed video";
/// The library's name of `Codec::Aac`.
pub const AAC_TITLE: &str = "AAC";
/// The library's name of `Codec::MpegAudio`.
pub const MPEG_AUDIO_TITLE: &str = "MPEG Audio";
/// The library's name of `Codec::Ac3`.
pub const AC3_TITLE: &str = "AC-3";
/// The library's name of `Codec::EnhancedAc3`.
pub const ENHANCED_AC3_TITLE: &str = "E-AC-3";
/// The library's name of `Codec::Ac4`.
pub const AC4_TITLE: &str = "AC-4";
/// The library's name of `Codec::Dts`.
pub const DTS_TITLE: &str = "DTS";
/// The library's name of `Codec::DtsUhd`.
pub const DTS_UHD_TITLE: &str = "DTS-UHD";
/// The library's name of `Codec::TrueHd`.
pub const TRUEHD_TITLE: &str = "TrueHD";
/// The library's name of `Codec::MeridianLosslessPacking`.
pub const MERIDIAN_LOSSLESS_PACKING_TITLE: &str = "MLP";
/// The library's name of `Codec::Flac`.
pub const FLAC_TITLE: &str = "FLAC";
/// The library's name of `Codec::Opus`.
pub const OPUS_TITLE: &str = "Opus";
/// The library's name of `Codec::Vorbis`.
pub const VORBIS_TITLE: &str = "Vorbis";
/// The library's name of `Codec::Alac`.
pub const ALAC_TITLE: &str = "ALAC";
/// The library's name of `Codec::Pcm`.
pub const PCM_TITLE: &str = "PCM";
/// The library's name of `Codec::Amr`.
pub const AMR_TITLE: &str = "AMR";
/// The library's name of `Codec::AmrWideband`.
pub const AMR_WIDEBAND_TITLE: &str = "AMR-WB";
/// The library's name of `Codec::Evrc`.
pub const EVRC_TITLE: &str = "EVRC";
/// The library's name of `Codec::Qcelp`.
pub const QCELP_TITLE: &str = "QCELP";
/// The library's name of `Codec::Smv`.
pub const SMV_TITLE: &str = "SMV";
/// The library's name of `Codec::WavPack`.
pub const WAVPACK_TITLE: &str = "WavPack";
/// The library's name of `Codec::Tta`.
pub const TTA_TITLE: &str = "TTA";
/// The library's name of `Codec::Speex`.
pub const SPEEX_TITLE: &str = "Speex";
/// The library's name of `Codec::WindowsMediaAudio`.
pub const WINDOWS_MEDIA_AUDIO_TITLE: &str = "Windows Media Audio";
/// The library's name of `Codec::WindowsMediaAudioProfessional`.
pub const WINDOWS_MEDIA_AUDIO_PROFESSIONAL_TITLE: &str = "Windows Media Audio Professional";
/// The library's name of `Codec::WindowsMediaAudioLossless`.
pub const WINDOWS_MEDIA_AUDIO_LOSSLESS_TITLE: &str = "Windows Media Audio Lossless";
/// The library's name of `Codec::WindowsMediaAudioVoice`.
pub const WINDOWS_MEDIA_AUDIO_VOICE_TITLE: &str = "Windows Media Audio Voice";
/// The library's name of `Codec::RealAudio1`.
pub const REAL_AUDIO1_TITLE: &str = "RealAudio 1";
/// The library's name of `Codec::RealAudio2`.
pub const REAL_AUDIO2_TITLE: &str = "RealAudio 2";
/// The library's name of `Codec::Cook`.
pub const COOK_TITLE: &str = "Cook";
/// The library's name of `Codec::Sipro`.
pub const SIPRO_TITLE: &str = "Sipro";
/// The library's name of `Codec::Atrac3`.
pub const ATRAC3_TITLE: &str = "ATRAC3";
/// The library's name of `Codec::RealAudioLossless`.
pub const REAL_AUDIO_LOSSLESS_TITLE: &str = "RealAudio Lossless";
/// The library's name of `Codec::WebVtt`.
pub const WEBVTT_TITLE: &str = "WebVTT";
/// The library's name of `Codec::PlainText`.
pub const PLAIN_TEXT_TITLE: &str = "Plain text";
/// The library's name of `Codec::SubStationAlpha`.
pub const SUB_STATION_ALPHA_TITLE: &str = "SubStation Alpha";
/// The library's name of `Codec::AdvancedSubStationAlpha`.
pub const ADVANCED_SUB_STATION_ALPHA_TITLE: &str = "Advanced SubStation Alpha";
/// The library's name of `Codec::Usf`.
pub const USF_TITLE: &str = "USF";
/// The library's name of `Codec::Kate`.
pub const KATE_TITLE: &str = "Kate";
/// The library's name of `Codec::ThreeGppTimedText`.
pub const THREE_GPP_TIMED_TEXT_TITLE: &str = "3GPP timed text";
/// The library's name of `Codec::QuickTimeText`.
pub const QUICKTIME_TEXT_TITLE: &str = "QuickTime text";
/// The library's name of `Codec::Ttml`.
pub const TTML_TITLE: &str = "TTML";
/// The library's name of `Codec::Pgs`.
pub const PGS_TITLE: &str = "PGS";
/// The library's name of `Codec::VobSub`.
pub const VOBSUB_TITLE: &str = "VobSub";
/// The library's name of `Codec::DvbSubtitle`.
pub const DVB_SUBTITLE_TITLE: &str = "DVB subtitles";
/// The library's name of `Codec::HdmvTextSubtitle`.
pub const HDMV_TEXT_SUBTITLE_TITLE: &str = "HDMV TextST";
/// The library's name of `Codec::Cea608`.
pub const CEA608_TITLE: &str = "CEA-608";
/// The library's name of `Codec::Cea708`.
pub const CEA708_TITLE: &str = "CEA-708";
/// The library's name of `Codec::VobButtons`.
pub const VOB_BUTTONS_TITLE: &str = "VobButtons";
/// The library's name of `Codec::Toy`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const TOY_TITLE: &str = "Toy";
