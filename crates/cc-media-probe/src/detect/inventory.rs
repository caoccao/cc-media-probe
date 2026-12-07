/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The detection inventory of `0.1.0` that G3.5 approved on 2026-12-06 (`docs/design/detection.md` sections 3 and
//! 9), in its order, which breaks a tie between candidates: release order, then the order of plan section 4.1's table
//! within a release, as the maintainer chose before the proposal on 2026-12-02. The extensions are those of section
//! 4.1, each naming one entry, the first in this order where two list it. A data table, it counts as a constants
//! module (R33).
//!
//! Plan Phase 3, task 18, writes the rules in four parts, as the maintainer chose at G3.5: the certain signatures
//! first, then the runs of the weak signatures, then the rules of the text formats; VobButtons alone matches nothing
//! but its file name (R22).

use super::constants::common::{FAMILY_COUNT, INVENTORY_LENGTH};
use super::entry::{Entry, Family, FamilyEntry};
use super::rules::text::{first_line, microdvd, subrip};
use super::rules::xml::usf;
use super::rules::{ac3, annex_b, audio_frames, dts, ebml, iso, magic, obu, riff, segments, streams, truehd, video};
use crate::Format;

/// The entries, in their order.
pub(crate) static INVENTORY: [Entry; INVENTORY_LENGTH] = [
  Entry {
    format: Format::Matroska,
    extensions: &["mkv", "mka", "mks", "mk3d"],
    rule: Some(ebml::matroska),
    after_tag: false,
  },
  Entry {
    format: Format::WebM,
    extensions: &["webm", "weba"],
    rule: Some(ebml::webm),
    after_tag: false,
  },
  Entry {
    format: Format::Mp4,
    extensions: &["mp4", "m4v", "m4a"],
    rule: Some(iso::mp4),
    after_tag: false,
  },
  Entry {
    format: Format::ThreeGpp,
    extensions: &["3gp"],
    rule: Some(iso::three_gpp),
    after_tag: false,
  },
  Entry {
    format: Format::ThreeGpp2,
    extensions: &["3g2"],
    rule: Some(iso::three_gpp2),
    after_tag: false,
  },
  Entry {
    format: Format::F4v,
    extensions: &["f4v", "f4a", "f4b"],
    rule: Some(iso::f4v),
    after_tag: false,
  },
  Entry {
    format: Format::QuickTime,
    extensions: &["mov", "qt"],
    rule: Some(iso::quicktime),
    after_tag: false,
  },
  Entry {
    format: Format::Avi,
    extensions: &["avi"],
    rule: Some(riff::avi),
    after_tag: false,
  },
  Entry {
    format: Format::MicroDvd,
    extensions: &[],
    rule: Some(microdvd::microdvd),
    after_tag: false,
  },
  Entry {
    format: Format::VobButtons,
    extensions: &["btn"],
    rule: None,
    after_tag: false,
  },
  Entry {
    format: Format::Amr,
    extensions: &["amr", "awb"],
    rule: Some(magic::amr),
    after_tag: false,
  },
  Entry {
    format: Format::Ogg,
    extensions: &["ogg", "oga", "ogv", "opus", "ogm"],
    rule: Some(magic::ogg),
    after_tag: false,
  },
  Entry {
    format: Format::Flac,
    extensions: &["flac"],
    rule: Some(magic::flac),
    after_tag: true,
  },
  Entry {
    format: Format::MpegTransportStream,
    extensions: &["ts", "m2ts", "mts"],
    rule: Some(streams::transport_stream),
    after_tag: false,
  },
  Entry {
    format: Format::MpegProgramStream,
    extensions: &["mpg", "mpeg", "vob", "evo", "evob"],
    rule: Some(streams::program_stream),
    after_tag: false,
  },
  Entry {
    format: Format::Wave,
    extensions: &["wav"],
    rule: Some(riff::wave),
    after_tag: false,
  },
  Entry {
    format: Format::Rf64,
    extensions: &[],
    rule: Some(riff::rf64),
    after_tag: false,
  },
  Entry {
    format: Format::Bw64,
    extensions: &[],
    rule: Some(riff::bw64),
    after_tag: false,
  },
  Entry {
    format: Format::Wave64,
    extensions: &["w64"],
    rule: Some(riff::wave64),
    after_tag: false,
  },
  Entry {
    format: Format::CoreAudioFormat,
    extensions: &["caf"],
    rule: Some(magic::core_audio_format),
    after_tag: false,
  },
  Entry {
    format: Format::MpegAudio,
    extensions: &["mp2", "mp3"],
    rule: Some(audio_frames::mpeg_audio),
    after_tag: true,
  },
  Entry {
    format: Format::Adts,
    extensions: &["aac"],
    rule: Some(audio_frames::adts),
    after_tag: true,
  },
  Entry {
    format: Format::Adif,
    extensions: &["aac"],
    rule: Some(audio_frames::adif),
    after_tag: true,
  },
  Entry {
    format: Format::Ac3,
    extensions: &["ac3"],
    rule: Some(ac3::ac3),
    after_tag: false,
  },
  Entry {
    format: Format::EnhancedAc3,
    extensions: &["eac3", "ec3", "eb3"],
    rule: Some(ac3::enhanced_ac3),
    after_tag: false,
  },
  Entry {
    format: Format::Dts,
    extensions: &["dts", "dtshd", "dtsma"],
    rule: Some(dts::dts),
    after_tag: false,
  },
  Entry {
    format: Format::TrueHd,
    extensions: &["thd", "mlp", "thd+ac3"],
    rule: Some(truehd::truehd),
    after_tag: false,
  },
  Entry {
    format: Format::Tta,
    extensions: &["tta"],
    rule: Some(magic::tta),
    after_tag: true,
  },
  Entry {
    format: Format::WavPack,
    extensions: &["wv"],
    rule: Some(magic::wavpack),
    after_tag: false,
  },
  Entry {
    format: Format::H264,
    extensions: &["264", "h264", "avc"],
    rule: Some(annex_b::h264),
    after_tag: false,
  },
  Entry {
    format: Format::H265,
    extensions: &["265", "h265", "hevc"],
    rule: Some(annex_b::h265),
    after_tag: false,
  },
  Entry {
    format: Format::H266,
    extensions: &["266", "vvc"],
    rule: Some(annex_b::h266),
    after_tag: false,
  },
  Entry {
    format: Format::Av1,
    extensions: &["obu", "av1"],
    rule: Some(obu::av1),
    after_tag: false,
  },
  Entry {
    format: Format::MpegVideo,
    extensions: &["m1v", "m2v", "mpv"],
    rule: Some(video::mpeg_video),
    after_tag: false,
  },
  Entry {
    format: Format::Vc1,
    extensions: &["vc1"],
    rule: Some(video::vc1),
    after_tag: false,
  },
  Entry {
    format: Format::Dirac,
    extensions: &["drc"],
    rule: Some(video::dirac),
    after_tag: false,
  },
  Entry {
    format: Format::Dv,
    extensions: &["dv"],
    rule: Some(streams::digital_video),
    after_tag: false,
  },
  Entry {
    format: Format::Ivf,
    extensions: &["ivf"],
    rule: Some(magic::ivf),
    after_tag: false,
  },
  Entry {
    format: Format::Flv,
    extensions: &["flv"],
    rule: Some(magic::flv),
    after_tag: false,
  },
  Entry {
    format: Format::RealMedia,
    extensions: &["rm", "rmvb", "rv"],
    rule: Some(magic::real_media),
    after_tag: false,
  },
  Entry {
    format: Format::RealAudio,
    extensions: &["ra"],
    rule: Some(magic::real_audio),
    after_tag: false,
  },
  Entry {
    format: Format::Asf,
    extensions: &["asf", "wmv", "wma"],
    rule: Some(magic::asf),
    after_tag: false,
  },
  Entry {
    format: Format::SubRip,
    extensions: &["srt"],
    rule: Some(subrip::subrip),
    after_tag: false,
  },
  Entry {
    format: Format::SubStationAlpha,
    extensions: &["ssa", "ass"],
    rule: Some(first_line::substation_alpha),
    after_tag: false,
  },
  Entry {
    format: Format::WebVtt,
    extensions: &["vtt"],
    rule: Some(first_line::webvtt),
    after_tag: false,
  },
  Entry {
    format: Format::Usf,
    extensions: &["usf"],
    rule: Some(usf::usf),
    after_tag: false,
  },
  Entry {
    format: Format::VobSub,
    extensions: &["idx", "sub"],
    rule: Some(first_line::vobsub),
    after_tag: false,
  },
  Entry {
    format: Format::Pgs,
    extensions: &["sup"],
    rule: Some(segments::pgs),
    after_tag: false,
  },
  Entry {
    format: Format::HdmvTextSubtitle,
    extensions: &["textst"],
    rule: Some(segments::text_subtitle),
    after_tag: false,
  },
  Entry {
    format: Format::DvdVideo,
    extensions: &["ifo"],
    rule: Some(magic::dvd_video),
    after_tag: false,
  },
];

/// The rules of the two families, in their order, which follows every entry's (section 9): the ISO base media family,
/// whose walker does not depend on the specific type, and the RIFF family, whose walker does (section 7).
pub(crate) static FAMILIES: [FamilyEntry; FAMILY_COUNT] = [
  FamilyEntry {
    family: Family::IsoBaseMedia,
    format: Format::IsoBaseMedia,
    rule: iso::family,
  },
  FamilyEntry {
    family: Family::Riff,
    format: Format::Riff,
    rule: riff::family,
  },
];
