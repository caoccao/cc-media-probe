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

//! The table of ISO sample entry codes, the format of a sample entry in a track's sample description box
//! (`mp4ra-sample-entries`, the MP4 registration authority's sample entries, whose description of each code names
//! its codec): each code of a codec of plan section 4.2, each code of a stream that extends one or holds a part of it,
//! which gives the codec it extends, as the maintainer chose at plan Phase 4, task 2, the MPEG-4 entries `mp4a`,
//! `mp4v` and `mp4s` and the audio enhancement layer `m4ae`, whose object type names the codec, the protected,
//! restricted and incomplete entries, whose original format names it (`iso-iec-14496-12-2015` sections 8.12, 8.15 and
//! 8.17), the XML subtitle entry `stpp`, which TTML shares with other XML subtitle formats, so that its namespace field
//! names the codec (`iso-iec-14496-30.md` section 3), and the simple text and text subtitle entries `stxt` and
//! `sbtt`, whose `mime_format` names the format of their samples (`iso-iec-14496-12-2015` sections 12.5.3 and
//! 12.6.3). The codec of `m4ae` is identified alone, whatever its object type names, since no pair parses an
//! enhancement layer (plan section 4.3), as the maintainer chose at the third review of the task. The incomplete
//! entries of hint, metadata, haptics and volumetric tracks, like their protected ones, and a withdrawn code, such as
//! `ec+3`, have no entry. A data table, it counts as a constants module (R33).

use super::entry::Support::{IdentificationOnly, Parsed, PendingParser};
use super::entry::{Citation, Entry, cited};
use crate::Codec;
use crate::model::CodecNamespace;

/// The registration authority's sample entries.
const SAMPLE_ENTRIES: Citation = ("mp4ra-sample-entries", "Sample entries");

/// The entries, by code.
pub(crate) static ISO_SAMPLE_ENTRIES: &[Entry<[u8; 4]>] = &[
  Entry::codec(*b"a3d1", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"a3d2", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"a3d3", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"a3d4", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"ac-3", Codec::Ac3, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"ac-4", Codec::Ac4, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"alac", Codec::Alac, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"alaw", Codec::Pcm, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"av01", Codec::Av1, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"avc1", Codec::H264, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"avc2", Codec::H264, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"avc3", Codec::H264, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"avc4", Codec::H264, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"avcp", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"dav1", Codec::Av1, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"drac", Codec::Dirac, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"dts+", Codec::Dts, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"dts-", Codec::Dts, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"dtsc", Codec::Dts, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"dtse", Codec::Dts, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"dtsh", Codec::Dts, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"dtsl", Codec::Dts, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"dtsx", Codec::DtsUhd, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"dtsy", Codec::DtsUhd, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"dva1", Codec::H264, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"dvav", Codec::H264, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"dvh1", Codec::H265, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"dvhe", Codec::H265, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"ec-3", Codec::EnhancedAc3, Parsed, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"enca", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"encs", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"enct", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"encu", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"encv", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::codec(*b"FFV1", Codec::Ffv1, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"fLaC", Codec::Flac, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"hev1", Codec::H265, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"hev2", Codec::H265, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"hev3", Codec::H265, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"hvc1", Codec::H265, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"hvc2", Codec::H265, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"hvc3", Codec::H265, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"hvt1", Codec::H265, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"hvt2", Codec::H265, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"hvt3", Codec::H265, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"icpa", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"icps", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"icpt", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"icpv", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::codec(*b"ipcm", Codec::Pcm, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"fpcm", Codec::Pcm, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"lhe1", Codec::H265, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"lht1", Codec::H265, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"lhv1", Codec::H265, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::elsewhere_identified(*b"m4ae", CodecNamespace::Mpeg4ObjectType, SAMPLE_ENTRIES),
  Entry::codec(*b"mjpg", Codec::MotionJpeg, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"mlpa", Codec::TrueHd, Parsed, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"mp4a", CodecNamespace::Mpeg4ObjectType, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"mp4s", CodecNamespace::Mpeg4ObjectType, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"mp4v", CodecNamespace::Mpeg4ObjectType, SAMPLE_ENTRIES),
  Entry::codec(*b"mvc1", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"mvc2", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"mvc3", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"mvc4", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"mvd1", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"mvd2", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"mvd3", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"mvd4", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"Opus", Codec::Opus, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"raw ", Codec::Pcm, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"resa", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::elsewhere(*b"resv", CodecNamespace::IsoSampleEntry, SAMPLE_ENTRIES),
  Entry::codec(*b"s263", Codec::H263, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"samr", Codec::Amr, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"sawb", Codec::AmrWideband, Parsed, SAMPLE_ENTRIES),
  Entry::configuration(*b"sbtt", ("iso-iec-14496-12-2015", "12.6.3")),
  Entry::codec(*b"sevc", Codec::Evrc, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"sqcp", Codec::Qcelp, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"ssmv", Codec::Smv, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::configuration(*b"stpp", ("iso-iec-14496-30.md", "3")),
  Entry::configuration(*b"stxt", ("iso-iec-14496-12-2015", "12.5.3")),
  Entry::codec(*b"svc1", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"svc2", Codec::H264, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"twos", Codec::Pcm, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"tx3g", Codec::ThreeGppTimedText, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"ulaw", Codec::Pcm, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"uncv", Codec::UncompressedVideo, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"vc-1", Codec::Vc1, PendingParser, SAMPLE_ENTRIES),
  Entry::codec(*b"vp08", Codec::Vp8, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"vp09", Codec::Vp9, Parsed, SAMPLE_ENTRIES),
  Entry::codec(*b"vvc1", Codec::H266, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"vvcN", Codec::H266, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"vvi1", Codec::H266, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"vvs1", Codec::H266, IdentificationOnly, SAMPLE_ENTRIES),
  Entry::codec(*b"wvtt", Codec::WebVtt, Parsed, SAMPLE_ENTRIES),
];

const _: () = assert!(cited(ISO_SAMPLE_ENTRIES));
