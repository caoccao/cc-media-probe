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

//! The Matroska `CodecID` table (`ietf-draft-cellar-codec` section 3 and table 4 of its section 8.1; the four
//! WebVTT identifiers of `webm-container-guidelines`, "Storing WebVTT data in a WebM Track", field guide F19): each
//! code of a codec of plan section 4.2, each code that the registry reclaims, and each code whose codec a code of
//! another namespace in the private data names. The nine AAC codes that `A_AAC` supersedes name AAC, identified only,
//! since their tracks carry no `AudioSpecificConfig` ("Initialization: none"); and `V_QUICKTIME` and `A_QUICKTIME`
//! have no entry, since their private data starts after the descriptor that holds the QuickTime code, so nothing in
//! the track names the codec. `A_MLP`, the Meridian Lossless Packing of DVD-Audio, is identified only, since no
//! approved source gives the syntax of its major sync (field guide F27), and `A_AC3/BSID9` and `A_AC3/BSID10` are
//! parsed with the sample rate that the mapping halves and quarters for them, as the maintainer chose at the second
//! review of plan Phase 4, task 2. A code of any other codec is in no entry, and takes the fallback (plan milestone
//! 4D). A data table, it counts as a constants module (R33).

use super::entry::Support::{IdentificationOnly, Parsed, PendingParser};
use super::entry::{Entry, cited};
use crate::Codec;
use crate::model::CodecNamespace;

/// The entries, in the order of the draft's sections.
pub(crate) static MATROSKA_CODEC_IDENTIFIERS: &[Entry<&str>] = &[
  Entry::codec("V_AV1", Codec::Av1, Parsed, ("ietf-draft-cellar-codec", "3.3.1")),
  Entry::codec(
    "V_DIRAC",
    Codec::Dirac,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.3.5"),
  ),
  Entry::codec("V_FFV1", Codec::Ffv1, Parsed, ("ietf-draft-cellar-codec", "3.3.6")),
  Entry::codec(
    "V_MJPEG",
    Codec::MotionJpeg,
    Parsed,
    ("ietf-draft-cellar-codec", "3.3.8"),
  ),
  Entry::codec(
    "V_MPEGH/ISO/HEVC",
    Codec::H265,
    Parsed,
    ("ietf-draft-cellar-codec", "3.3.9"),
  ),
  Entry::codec(
    "V_MPEGI/ISO/VVC",
    Codec::H266,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.10"),
  ),
  Entry::codec(
    "V_MPEG1",
    Codec::Mpeg1Video,
    Parsed,
    ("ietf-draft-cellar-codec", "3.3.11"),
  ),
  Entry::codec(
    "V_MPEG2",
    Codec::Mpeg2Video,
    Parsed,
    ("ietf-draft-cellar-codec", "3.3.12"),
  ),
  Entry::codec(
    "V_MPEG4/ISO/AVC",
    Codec::H264,
    Parsed,
    ("ietf-draft-cellar-codec", "3.3.13"),
  ),
  Entry::codec(
    "V_MPEG4/ISO/AP",
    Codec::Mpeg4Visual,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.14"),
  ),
  Entry::codec(
    "V_MPEG4/ISO/ASP",
    Codec::Mpeg4Visual,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.15"),
  ),
  Entry::codec(
    "V_MPEG4/ISO/SP",
    Codec::Mpeg4Visual,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.16"),
  ),
  Entry::elsewhere(
    "V_MS/VFW/FOURCC",
    CodecNamespace::RiffFourCharacterCode,
    ("ietf-draft-cellar-codec", "3.3.18"),
  ),
  Entry::codec("V_PRORES", Codec::ProRes, Parsed, ("ietf-draft-cellar-codec", "3.3.20")),
  Entry::codec(
    "V_REAL/RV10",
    Codec::RealVideo1,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.21"),
  ),
  Entry::codec(
    "V_REAL/RV20",
    Codec::RealVideoG2,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.22"),
  ),
  Entry::codec(
    "V_REAL/RV30",
    Codec::RealVideo8,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.23"),
  ),
  Entry::codec(
    "V_REAL/RV40",
    Codec::RealVideo9,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.24"),
  ),
  Entry::codec(
    "V_THEORA",
    Codec::Theora,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.3.25"),
  ),
  Entry::codec(
    "V_UNCOMPRESSED",
    Codec::UncompressedVideo,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.3.26"),
  ),
  Entry::codec(
    "V_VC1",
    Codec::Vc1,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.3.27"),
  ),
  Entry::codec("V_VP8", Codec::Vp8, Parsed, ("ietf-draft-cellar-codec", "3.3.28")),
  Entry::codec("V_VP9", Codec::Vp9, Parsed, ("ietf-draft-cellar-codec", "3.3.29")),
  Entry::codec("A_AAC", Codec::Aac, Parsed, ("ietf-draft-cellar-codec", "3.4.1")),
  Entry::codec(
    "A_AAC/MPEG2/LC",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.2"),
  ),
  Entry::codec(
    "A_AAC/MPEG2/LC/SBR",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.3"),
  ),
  Entry::codec(
    "A_AAC/MPEG2/MAIN",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.4"),
  ),
  Entry::codec(
    "A_AAC/MPEG2/SSR",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.5"),
  ),
  Entry::codec(
    "A_AAC/MPEG4/LC",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.6"),
  ),
  Entry::codec(
    "A_AAC/MPEG4/LC/SBR",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.7"),
  ),
  Entry::codec(
    "A_AAC/MPEG4/LTP",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.8"),
  ),
  Entry::codec(
    "A_AAC/MPEG4/MAIN",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.9"),
  ),
  Entry::codec(
    "A_AAC/MPEG4/SSR",
    Codec::Aac,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.10"),
  ),
  Entry::codec("A_AC3", Codec::Ac3, Parsed, ("ietf-draft-cellar-codec", "3.4.11")),
  Entry::codec("A_AC3/BSID9", Codec::Ac3, Parsed, ("ietf-draft-cellar-codec", "3.4.12")),
  Entry::codec(
    "A_AC3/BSID10",
    Codec::Ac3,
    Parsed,
    ("ietf-draft-cellar-codec", "3.4.13"),
  ),
  Entry::codec("A_ALAC", Codec::Alac, Parsed, ("ietf-draft-cellar-codec", "3.4.14")),
  Entry::codec("A_DTS", Codec::Dts, Parsed, ("ietf-draft-cellar-codec", "3.4.16")),
  Entry::codec(
    "A_DTS/EXPRESS",
    Codec::Dts,
    Parsed,
    ("ietf-draft-cellar-codec", "3.4.17"),
  ),
  Entry::codec(
    "A_DTS/LOSSLESS",
    Codec::Dts,
    Parsed,
    ("ietf-draft-cellar-codec", "3.4.18"),
  ),
  Entry::codec(
    "A_EAC3",
    Codec::EnhancedAc3,
    Parsed,
    ("ietf-draft-cellar-codec", "3.4.19"),
  ),
  Entry::codec("A_FLAC", Codec::Flac, Parsed, ("ietf-draft-cellar-codec", "3.4.20")),
  Entry::codec(
    "A_MLP",
    Codec::MeridianLosslessPacking,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.21"),
  ),
  Entry::codec(
    "A_MPEG/L1",
    Codec::MpegAudio,
    Parsed,
    ("ietf-draft-cellar-codec", "3.4.22"),
  ),
  Entry::codec(
    "A_MPEG/L2",
    Codec::MpegAudio,
    Parsed,
    ("ietf-draft-cellar-codec", "3.4.23"),
  ),
  Entry::codec(
    "A_MPEG/L3",
    Codec::MpegAudio,
    Parsed,
    ("ietf-draft-cellar-codec", "3.4.24"),
  ),
  Entry::elsewhere(
    "A_MS/ACM",
    CodecNamespace::WaveFormatTag,
    ("ietf-draft-cellar-codec", "3.4.25"),
  ),
  Entry::codec(
    "A_REAL/14_4",
    Codec::RealAudio1,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.4.26"),
  ),
  Entry::codec(
    "A_REAL/28_8",
    Codec::RealAudio2,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.4.27"),
  ),
  Entry::codec(
    "A_REAL/ATRC",
    Codec::Atrac3,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.4.28"),
  ),
  Entry::codec(
    "A_REAL/COOK",
    Codec::Cook,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.4.29"),
  ),
  Entry::codec(
    "A_REAL/RALF",
    Codec::RealAudioLossless,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.4.30"),
  ),
  Entry::codec(
    "A_REAL/SIPR",
    Codec::Sipro,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.4.31"),
  ),
  Entry::codec("A_OPUS", Codec::Opus, Parsed, ("ietf-draft-cellar-codec", "3.4.32")),
  Entry::codec(
    "A_PCM/FLOAT/IEEE",
    Codec::Pcm,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.33"),
  ),
  Entry::codec(
    "A_PCM/INT/BIG",
    Codec::Pcm,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.34"),
  ),
  Entry::codec(
    "A_PCM/INT/LIT",
    Codec::Pcm,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.4.35"),
  ),
  Entry::codec("A_TRUEHD", Codec::TrueHd, Parsed, ("ietf-draft-cellar-codec", "3.4.39")),
  Entry::codec(
    "A_TTA1",
    Codec::Tta,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.4.40"),
  ),
  Entry::codec("A_VORBIS", Codec::Vorbis, Parsed, ("ietf-draft-cellar-codec", "3.4.41")),
  Entry::codec(
    "A_WAVPACK4",
    Codec::WavPack,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.4.42"),
  ),
  Entry::codec(
    "S_DVBSUB",
    Codec::DvbSubtitle,
    Parsed,
    ("ietf-draft-cellar-codec", "3.5.2"),
  ),
  Entry::codec("S_HDMV/PGS", Codec::Pgs, Parsed, ("ietf-draft-cellar-codec", "3.5.3")),
  Entry::codec(
    "S_HDMV/TEXTST",
    Codec::HdmvTextSubtitle,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.5.4"),
  ),
  Entry::codec(
    "S_KATE",
    Codec::Kate,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.5.5"),
  ),
  Entry::codec(
    "S_TEXT/ASS",
    Codec::AdvancedSubStationAlpha,
    Parsed,
    ("ietf-draft-cellar-codec", "3.5.7"),
  ),
  Entry::codec(
    "S_TEXT/ASCII",
    Codec::PlainText,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.5.8"),
  ),
  Entry::codec(
    "S_TEXT/SSA",
    Codec::SubStationAlpha,
    Parsed,
    ("ietf-draft-cellar-codec", "3.5.9"),
  ),
  Entry::codec(
    "S_TEXT/USF",
    Codec::Usf,
    PendingParser,
    ("ietf-draft-cellar-codec", "3.5.10"),
  ),
  Entry::codec(
    "S_TEXT/UTF8",
    Codec::PlainText,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.5.11"),
  ),
  Entry::codec(
    "S_TEXT/WEBVTT",
    Codec::WebVtt,
    Parsed,
    ("ietf-draft-cellar-codec", "3.5.12"),
  ),
  Entry::codec("S_VOBSUB", Codec::VobSub, Parsed, ("ietf-draft-cellar-codec", "3.5.13")),
  Entry::alias("S_ASS", "S_TEXT/ASS", ("ietf-draft-cellar-codec", "8.1, table 4")),
  Entry::alias("S_SSA", "S_TEXT/SSA", ("ietf-draft-cellar-codec", "8.1, table 4")),
  Entry::codec(
    "B_VOBBTN",
    Codec::VobButtons,
    IdentificationOnly,
    ("ietf-draft-cellar-codec", "3.6.1"),
  ),
  Entry::codec(
    "D_WEBVTT/SUBTITLES",
    Codec::WebVtt,
    IdentificationOnly,
    ("webm-container-guidelines", "Storing WebVTT data in a WebM Track"),
  ),
  Entry::codec(
    "D_WEBVTT/CAPTIONS",
    Codec::WebVtt,
    IdentificationOnly,
    ("webm-container-guidelines", "Storing WebVTT data in a WebM Track"),
  ),
  Entry::codec(
    "D_WEBVTT/DESCRIPTIONS",
    Codec::WebVtt,
    IdentificationOnly,
    ("webm-container-guidelines", "Storing WebVTT data in a WebM Track"),
  ),
  Entry::codec(
    "D_WEBVTT/METADATA",
    Codec::WebVtt,
    IdentificationOnly,
    ("webm-container-guidelines", "Storing WebVTT data in a WebM Track"),
  ),
];

const _: () = assert!(cited(MATROSKA_CODEC_IDENTIFIERS));
