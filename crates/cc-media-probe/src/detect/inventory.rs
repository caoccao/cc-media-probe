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

//! The detection inventory of `0.1.0` that G3.5 approved on 2026-12-06 (`docs/design/detection.md` sections 3 and
//! 9), in its order, which breaks a tie between candidates: release order, then the order of plan section 4.1's table
//! within a release, as the maintainer chose before the proposal on 2026-12-02. The extensions are those of section
//! 4.1, each naming one entry, the first in this order where two list it. A data table, it counts as a constants
//! module (R33).
//!
//! Plan Phase 3, task 18, writes the rules in four parts, as the maintainer chose at G3.5: the certain signatures
//! first, then the runs of the weak signatures, then the rules of the text formats; VobButtons alone matches nothing
//! but its file name (R22).
//!
//! Each rule names its sources, those of `docs/design/detection.md` sections 3 and 7, as plan section 5.5 requires of
//! every entry of the signature table, which a test holds against the manifests of `docs/specs/`; a rule without a
//! source does not compile.

use super::constants::common::{FAMILY_COUNT, INVENTORY_LENGTH};
use super::entry::{Entry, Family, FamilyEntry, sourced};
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
    sources: &[("rfc8794", "4, 6.1, 7.4, 8.1, 11.2.6 and 13"), ("rfc9559", "4.3")],
  },
  Entry {
    format: Format::WebM,
    extensions: &["webm", "weba"],
    rule: Some(ebml::webm),
    after_tag: false,
    sources: &[
      ("rfc8794", "4, 6.1, 7.4, 8.1, 11.2.6 and 13"),
      ("webm-container-guidelines", "Demuxer Guidelines"),
      ("rfc9559", "4.3"),
    ],
  },
  Entry {
    format: Format::Mp4,
    extensions: &["mp4", "m4v", "m4a"],
    rule: Some(iso::mp4),
    after_tag: false,
    sources: &[
      ("iso-iec-14496-12.md", "the box header and the ftyp row"),
      ("iso-iec-14496-12-2015", "4.3.1"),
      ("mp4ra-brands", "the brands"),
      ("3gpp-ts-26244", "13.2"),
    ],
  },
  Entry {
    format: Format::ThreeGpp,
    extensions: &["3gp"],
    rule: Some(iso::three_gpp),
    after_tag: false,
    sources: &[("3gpp-ts-26244", "5.3.4 and 5.4"), ("mp4ra-brands", "the brands")],
  },
  Entry {
    format: Format::ThreeGpp2,
    extensions: &["3g2"],
    rule: Some(iso::three_gpp2),
    after_tag: false,
    sources: &[("3gpp2-c-s0050-b", "8.1.1")],
  },
  Entry {
    format: Format::F4v,
    extensions: &["f4v", "f4a", "f4b"],
    rule: Some(iso::f4v),
    after_tag: false,
    sources: &[("adobe-flv-f4v-10-1", "2.1")],
  },
  Entry {
    format: Format::QuickTime,
    extensions: &["mov", "qt"],
    rule: Some(iso::quicktime),
    after_tag: false,
    sources: &[("apple-quicktime-file-format", "the file type compatibility atom")],
  },
  Entry {
    format: Format::Avi,
    extensions: &["avi"],
    rule: Some(riff::avi),
    after_tag: false,
    sources: &[
      ("microsoft-riff-mci-1-0", "chapter 2"),
      ("microsoft-avi-riff-reference", "AVI RIFF Form"),
    ],
  },
  Entry {
    format: Format::MicroDvd,
    extensions: &[],
    rule: Some(microdvd::microdvd),
    after_tag: false,
    sources: &[("multimedia-wiki-microdvd", "Introduction")],
  },
  Entry {
    format: Format::VobButtons,
    extensions: &["btn"],
    rule: None,
    after_tag: false,
    sources: &[],
  },
  Entry {
    format: Format::Amr,
    extensions: &["amr", "awb"],
    rule: Some(magic::amr),
    after_tag: false,
    sources: &[("rfc4867", "5.1 and 5.2")],
  },
  Entry {
    format: Format::Ogg,
    extensions: &["ogg", "oga", "ogv", "opus", "ogm"],
    rule: Some(magic::ogg),
    after_tag: false,
    sources: &[("rfc3533", "6")],
  },
  Entry {
    format: Format::Flac,
    extensions: &["flac"],
    rule: Some(magic::flac),
    after_tag: true,
    sources: &[("rfc9639", "6, 8.1 and 8.2")],
  },
  Entry {
    format: Format::MpegTransportStream,
    extensions: &["ts", "m2ts", "mts"],
    rule: Some(streams::transport_stream),
    after_tag: false,
    sources: &[
      ("itu-t-h-222-0", "2.4.3.2 and 2.4.3.3"),
      ("bda-bd-j-baseline-application", "4.1"),
      ("etsi-en-300421", "4.4.2"),
    ],
  },
  Entry {
    format: Format::MpegProgramStream,
    extensions: &["mpg", "mpeg", "vob", "evo", "evob"],
    rule: Some(streams::program_stream),
    after_tag: false,
    sources: &[("itu-t-h-222-0", "2.5.3.2 to 2.5.3.4"), ("iso-iec-11172-1.md", "2")],
  },
  Entry {
    format: Format::Wave,
    extensions: &["wav"],
    rule: Some(riff::wave),
    after_tag: false,
    sources: &[("microsoft-riff-mci-1-0", "chapter 2")],
  },
  Entry {
    format: Format::Rf64,
    extensions: &[],
    rule: Some(riff::rf64),
    after_tag: false,
    sources: &[("ebu-tech-3306-v1-1", "2 and A.2")],
  },
  Entry {
    format: Format::Bw64,
    extensions: &[],
    rule: Some(riff::bw64),
    after_tag: false,
    sources: &[("itu-r-bs-2088-2", "2, 3.1 and 3.2")],
  },
  Entry {
    format: Format::Wave64,
    extensions: &["w64"],
    rule: Some(riff::wave64),
    after_tag: false,
    sources: &[("multimedia-wiki-wave64", "Introduction")],
  },
  Entry {
    format: Format::CoreAudioFormat,
    extensions: &["caf"],
    rule: Some(magic::core_audio_format),
    after_tag: false,
    sources: &[("apple-caf-specification", "CAF File Header")],
  },
  Entry {
    format: Format::MpegAudio,
    extensions: &["mp2", "mp3"],
    rule: Some(audio_frames::mpeg_audio),
    after_tag: true,
    sources: &[("iso-iec-11172-3.md", "2 to 5"), ("iso-iec-13818-3.md", "2")],
  },
  Entry {
    format: Format::Adts,
    extensions: &["aac"],
    rule: Some(audio_frames::adts),
    after_tag: true,
    sources: &[
      ("iso-iec-13818-7.md", "2"),
      ("multimedia-wiki-adts", "Introduction"),
      ("uspto-us-7039850", "columns 4 and 5"),
    ],
  },
  Entry {
    format: Format::Adif,
    extensions: &["aac"],
    rule: Some(audio_frames::adif),
    after_tag: true,
    sources: &[("iso-iec-13818-7.md", "3"), ("loc-aac-adif", "Self-documentation")],
  },
  Entry {
    format: Format::Ac3,
    extensions: &["ac3"],
    rule: Some(ac3::ac3),
    after_tag: false,
    sources: &[
      ("etsi-ts-102366", "4.4.1 and 4.4.2, table 4.13"),
      ("ietf-draft-cellar-codec", "3.4.12 and 3.4.13"),
    ],
  },
  Entry {
    format: Format::EnhancedAc3,
    extensions: &["eac3", "ec3", "eb3"],
    rule: Some(ac3::enhanced_ac3),
    after_tag: false,
    sources: &[("etsi-ts-102366", "E.1.2 and E.1.3.1")],
  },
  Entry {
    format: Format::Dts,
    extensions: &["dts", "dtshd", "dtsma"],
    rule: Some(dts::dts),
    after_tag: false,
    sources: &[
      ("etsi-ts-102114", "5.4.2 and 7.5.2"),
      ("etsi-ts-102114-v1-2-1", "5.3 and 5.4.1"),
    ],
  },
  Entry {
    format: Format::TrueHd,
    extensions: &["thd", "mlp", "thd+ac3"],
    rule: Some(truehd::truehd),
    after_tag: false,
    sources: &[
      ("dolby-truehd-bitstream", "3.1, 3.3, 4.1, 4.2 and 4.5"),
      ("uspto-us-8086331", "FIG. 7"),
      ("etsi-ts-102366", "4.4.1 and 4.4.2, table 4.13"),
      ("ietf-draft-cellar-codec", "3.4.12 and 3.4.13"),
    ],
  },
  Entry {
    format: Format::Tta,
    extensions: &["tta"],
    rule: Some(magic::tta),
    after_tag: true,
    sources: &[("tausoft-tta", "TTA Header Structure")],
  },
  Entry {
    format: Format::WavPack,
    extensions: &["wv"],
    rule: Some(magic::wavpack),
    after_tag: false,
    sources: &[("wavpack-5-file-format", "2.0")],
  },
  Entry {
    format: Format::H264,
    extensions: &["264", "h264", "avc"],
    rule: Some(annex_b::h264),
    after_tag: false,
    sources: &[("itu-t-h-264", "B.1.1, B.2, 7.3.1, 7.4.1 and 7.4.1.2.3, table 7-1")],
  },
  Entry {
    format: Format::H265,
    extensions: &["265", "h265", "hevc"],
    rule: Some(annex_b::h265),
    after_tag: false,
    sources: &[("itu-t-h-265", "B, 7.3.1.2, 7.4.2.2 and 7.4.2.4.4, table 7-1")],
  },
  Entry {
    format: Format::H266,
    extensions: &["266", "vvc"],
    rule: Some(annex_b::h266),
    after_tag: false,
    sources: &[("itu-t-h-266", "B, 7.3.1.2, 7.4.2.2 and 7.4.2.4.3, table 5")],
  },
  Entry {
    format: Format::Av1,
    extensions: &["obu", "av1"],
    rule: Some(obu::av1),
    after_tag: false,
    sources: &[("aom-av1-specification", "4.10.5, 5.2, 5.3, 6.2.2 and 7.5")],
  },
  Entry {
    format: Format::MpegVideo,
    extensions: &["m1v", "m2v", "mpv"],
    rule: Some(video::mpeg_video),
    after_tag: false,
    sources: &[
      ("itu-t-h-262", "6.2.2.1 and 6.3.3, tables 6-3 and 6-4"),
      ("iso-iec-11172-2.md", "2"),
    ],
  },
  Entry {
    format: Format::Vc1,
    extensions: &["vc1"],
    rule: Some(video::vc1),
    after_tag: false,
    sources: &[("smpte-st-421", "E.5, 6.1.1 to 6.1.3, table 256")],
  },
  Entry {
    format: Format::Dirac,
    extensions: &["drc"],
    rule: Some(video::dirac),
    after_tag: false,
    sources: &[("smpte-st-2042-1", "10.5.1")],
  },
  Entry {
    format: Format::Dv,
    extensions: &["dv"],
    rule: Some(streams::digital_video),
    after_tag: false,
    sources: &[("iec-61834-2.md", "2"), ("smpte-st-314", "the DIF structure")],
  },
  Entry {
    format: Format::Ivf,
    extensions: &["ivf"],
    rule: Some(magic::ivf),
    after_tag: false,
    sources: &[("multimedia-wiki-ivf", "Introduction")],
  },
  Entry {
    format: Format::Flv,
    extensions: &["flv"],
    rule: Some(magic::flv),
    after_tag: false,
    sources: &[("adobe-flv-f4v-10-1", "E.2 and E.3")],
  },
  Entry {
    format: Format::RealMedia,
    extensions: &["rm", "rmvb", "rv"],
    rule: Some(magic::real_media),
    after_tag: false,
    sources: &[
      ("realnetworks-rmff", "RealMedia File Header"),
      ("multimedia-wiki-realmedia", "the byte order"),
    ],
  },
  Entry {
    format: Format::RealAudio,
    extensions: &["ra"],
    rule: Some(magic::real_audio),
    after_tag: false,
    sources: &[("multimedia-wiki-realmedia", "RA Format")],
  },
  Entry {
    format: Format::Asf,
    extensions: &["asf", "wmv", "wma"],
    rule: Some(magic::asf),
    after_tag: false,
    sources: &[("microsoft-asf-specification", "3.1 and 10.1")],
  },
  Entry {
    format: Format::SubRip,
    extensions: &["srt"],
    rule: Some(subrip::subrip),
    after_tag: false,
    sources: &[("loc-subrip", "Description")],
  },
  Entry {
    format: Format::SubStationAlpha,
    extensions: &["ssa", "ass"],
    rule: Some(first_line::substation_alpha),
    after_tag: false,
    sources: &[("kotus-ssa-v4-plus", "4")],
  },
  Entry {
    format: Format::WebVtt,
    extensions: &["vtt"],
    rule: Some(first_line::webvtt),
    after_tag: false,
    sources: &[("w3c-webvtt", "4.1")],
  },
  Entry {
    format: Format::Usf,
    extensions: &["usf"],
    rule: Some(usf::usf),
    after_tag: false,
    sources: &[
      ("titlevision-usf", "3"),
      ("w3c-xml-1-0", "2.2, 2.3, 2.5, 2.6, 2.8, 2.9, 3.1, 4.1, 4.2.2 and 4.3.3"),
    ],
  },
  Entry {
    format: Format::VobSub,
    extensions: &["idx", "sub"],
    rule: Some(first_line::vobsub),
    after_tag: false,
    sources: &[("ietf-draft-cellar-codec", "5.1")],
  },
  Entry {
    format: Format::Pgs,
    extensions: &["sup"],
    rule: Some(segments::pgs),
    after_tag: false,
    sources: &[("thescorpius-pgs", "Presentation Composition Segment")],
  },
  Entry {
    format: Format::HdmvTextSubtitle,
    extensions: &["textst"],
    rule: Some(segments::text_subtitle),
    after_tag: false,
    sources: &[("jpo-jp-5339002", "Figures 11 and 12")],
  },
  Entry {
    format: Format::DvdVideo,
    extensions: &["ifo"],
    rule: Some(magic::dvd_video),
    after_tag: false,
    sources: &[
      ("dvdinfo-ifo", "Video Manager and Video Title Set IFO file headers"),
      ("dvdinfo-ifo-vts", "the title set tables"),
    ],
  },
];

/// The rules of the two families, in their order, which follows every entry's (section 9): the ISO base media family,
/// whose walker does not depend on the specific type, and the RIFF family, whose walker does (section 7).
pub(crate) static FAMILIES: [FamilyEntry; FAMILY_COUNT] = [
  FamilyEntry {
    family: Family::IsoBaseMedia,
    format: Format::IsoBaseMedia,
    rule: iso::family,
    sources: &[
      ("iso-iec-14496-12.md", "the box header and the ftyp row"),
      ("iso-iec-14496-12-2015", "4.3.1"),
      ("w3c-mse-byte-stream-format-isobmff", "3 and 4"),
    ],
  },
  FamilyEntry {
    family: Family::Riff,
    format: Format::Riff,
    rule: riff::family,
    sources: &[("microsoft-riff-mci-1-0", "chapter 2")],
  },
];

/// Every rule names its sources, which the crate does not compile without (plan section 5.5).
const _: () = assert!(sourced(&INVENTORY, &FAMILIES));
