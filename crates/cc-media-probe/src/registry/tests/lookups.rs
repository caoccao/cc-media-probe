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

//! The lookups (plan milestone 4D): a code of each namespace read to what it names, an alias read through, a
//! superseded code of another carriage named by its own entry, a code left to its configuration, a header promised
//! only where a parser reads one, the AVI codes of RFC 2361, the spellings of uncompressed video that files store,
//! WebM's WebVTT in the kind of its track, a `SubFormat` GUID read through its tag, the kind that tells two meanings of a QuickTime code
//! apart and keeps one from pointing on in a stream of another kind, the same value read apart in two namespaces, and
//! invented codes of every namespace, and Matroska's QuickTime codes, taking the fallback with the code kept in the
//! spelling of its namespace.

use crate::registry::entry::Support;
use crate::registry::entry::Support::{IdentificationOnly, Parsed, PendingParser};
use crate::registry::{Code, Found, identify};
use crate::utilities::FourCharacterCode;
use crate::{Codec, StreamKind};

/// What `code` names in a stream of `kind`, as a container's field stores it, with any support, and its raw
/// identifier's value.
pub(super) fn look_up(code: Code<'_>, kind: &StreamKind) -> (Found, String) {
  let identity = identify(&code, kind, Parsed);
  assert_eq!(identity.raw_identifier.namespace(), &code.namespace());
  (identity.found, identity.raw_identifier.value().to_owned())
}

/// A code of four characters.
pub(super) fn four(code: [u8; 4]) -> FourCharacterCode {
  FourCharacterCode::new(code)
}

/// The `SubFormat` GUID of the template of `rfc2361` section 4 whose first field is `first`, as stored.
fn template(first: u32) -> [u8; 16] {
  let mut guid = [
    0, 0, 0, 0, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71,
  ];
  guid[..4].copy_from_slice(&first.to_le_bytes());
  guid
}

/// A code of each namespace, the kind of its stream, and the codec, the support and the raw value that it gives.
const KNOWN: [(Code<'static>, StreamKind, Codec, Support, &str); 20] = [
  (
    Code::Matroska(b"A_FLAC"),
    StreamKind::Audio,
    Codec::Flac,
    Parsed,
    "A_FLAC",
  ),
  (
    Code::Matroska(b"V_THEORA"),
    StreamKind::Video,
    Codec::Theora,
    PendingParser,
    "V_THEORA",
  ),
  (
    Code::Matroska(b"S_TEXT/UTF8"),
    StreamKind::Subtitle,
    Codec::PlainText,
    IdentificationOnly,
    "S_TEXT/UTF8",
  ),
  (
    Code::Matroska(b"B_VOBBTN"),
    StreamKind::Buttons,
    Codec::VobButtons,
    IdentificationOnly,
    "B_VOBBTN",
  ),
  (
    Code::RiffVideo(FourCharacterCode::new(*b"H264")),
    StreamKind::Video,
    Codec::H264,
    Parsed,
    "48323634",
  ),
  (
    Code::RiffVideo(FourCharacterCode::new([0; 4])),
    StreamKind::Video,
    Codec::UncompressedVideo,
    IdentificationOnly,
    "00000000",
  ),
  (
    Code::WaveFormatTag(0xf1ac),
    StreamKind::Audio,
    Codec::Flac,
    IdentificationOnly,
    "61868",
  ),
  (
    Code::WaveFormatTag(0x0161),
    StreamKind::Audio,
    Codec::WindowsMediaAudio,
    PendingParser,
    "353",
  ),
  (
    Code::WaveFormatTag(0x0160),
    StreamKind::Audio,
    Codec::WindowsMediaAudio,
    PendingParser,
    "352",
  ),
  (
    Code::WaveFormatTag(0xa109),
    StreamKind::Audio,
    Codec::Speex,
    IdentificationOnly,
    "41225",
  ),
  (
    Code::IsoSampleEntry(FourCharacterCode::new(*b"fLaC")),
    StreamKind::Audio,
    Codec::Flac,
    Parsed,
    "664c6143",
  ),
  (
    Code::IsoSampleEntry(FourCharacterCode::new(*b"dvh1")),
    StreamKind::Video,
    Codec::H265,
    Parsed,
    "64766831",
  ),
  (
    Code::IsoSampleEntry(FourCharacterCode::new(*b"svc1")),
    StreamKind::Video,
    Codec::H264,
    IdentificationOnly,
    "73766331",
  ),
  (
    Code::IsoSampleEntry(FourCharacterCode::new(*b"dtsx")),
    StreamKind::Audio,
    Codec::DtsUhd,
    IdentificationOnly,
    "64747378",
  ),
  (
    Code::Mpeg4ObjectType(0x67),
    StreamKind::Audio,
    Codec::Aac,
    Parsed,
    "103",
  ),
  (
    Code::Mpeg4ObjectType(0x6b),
    StreamKind::Audio,
    Codec::MpegAudio,
    Parsed,
    "107",
  ),
  (
    Code::QuickTime(FourCharacterCode::new(*b"apch")),
    StreamKind::Video,
    Codec::ProRes,
    Parsed,
    "61706368",
  ),
  (
    Code::QuickTime(FourCharacterCode::new(*b"DV10")),
    StreamKind::Video,
    Codec::UncompressedVideo,
    IdentificationOnly,
    "44563130",
  ),
  (
    Code::QuickTime(FourCharacterCode::new(*b"alaw")),
    StreamKind::Audio,
    Codec::Pcm,
    Parsed,
    "616c6177",
  ),
  (
    Code::QuickTime(FourCharacterCode::new([0x6d, 0x73, 0x00, 0x55])),
    StreamKind::Audio,
    Codec::MpegAudio,
    IdentificationOnly,
    "6d730055",
  ),
];

#[test]
fn reads_the_codec_of_a_code_of_each_namespace() {
  for (code, kind, codec, support, value) in KNOWN {
    assert_eq!(look_up(code, &kind), (Found::Codec(codec, support), value.to_owned()));
  }
}

#[test]
fn reads_an_alias_through_to_the_entry_that_it_names() {
  let subtitle = StreamKind::Subtitle;
  assert_eq!(
    look_up(Code::Matroska(b"S_SSA"), &subtitle).0,
    Found::Codec(Codec::SubStationAlpha, Parsed)
  );
  assert_eq!(
    look_up(Code::Matroska(b"S_ASS"), &subtitle).0,
    Found::Codec(Codec::AdvancedSubStationAlpha, Parsed)
  );
}

#[test]
fn names_aac_identified_only_for_a_superseded_aac_code_without_a_configuration() {
  let audio = StreamKind::Audio;
  assert_eq!(
    look_up(Code::Matroska(b"A_AAC"), &audio).0,
    Found::Codec(Codec::Aac, Parsed)
  );
  for code in [
    &b"A_AAC/MPEG2/LC"[..],
    b"A_AAC/MPEG2/LC/SBR",
    b"A_AAC/MPEG2/MAIN",
    b"A_AAC/MPEG2/SSR",
    b"A_AAC/MPEG4/LC",
    b"A_AAC/MPEG4/LC/SBR",
    b"A_AAC/MPEG4/LTP",
    b"A_AAC/MPEG4/MAIN",
    b"A_AAC/MPEG4/SSR",
  ] {
    let found = look_up(Code::Matroska(code), &audio).0;
    assert_eq!(found, Found::Codec(Codec::Aac, IdentificationOnly), "{code:?}");
  }
}

#[test]
fn leaves_the_codec_to_the_configuration_of_object_type_0x40_and_of_the_text_entries() {
  let (found, value) = look_up(Code::Mpeg4ObjectType(0x40), &StreamKind::Audio);
  assert_eq!((found, value.as_str()), (Found::Configuration(Parsed), "64"));
  // the namespace of `stpp` and the `mime_format` of `stxt` and `sbtt` name the format of their samples
  for (code, value) in [(*b"stpp", "73747070"), (*b"stxt", "73747874"), (*b"sbtt", "73627474")] {
    let (found, raw) = look_up(Code::IsoSampleEntry(four(code)), &StreamKind::Subtitle);
    assert_eq!((found, raw.as_str()), (Found::Configuration(Parsed), value));
  }
}

#[test]
fn promises_a_parsed_header_only_where_a_parser_reads_one() {
  let audio = StreamKind::Audio;
  // no approved source gives the major sync of DVD-Audio's MLP (field guide F27), while TrueHD's is read
  assert_eq!(
    look_up(Code::Matroska(b"A_MLP"), &audio).0,
    Found::Codec(Codec::MeridianLosslessPacking, IdentificationOnly)
  );
  assert_eq!(
    look_up(Code::Matroska(b"A_TRUEHD"), &audio).0,
    Found::Codec(Codec::TrueHd, Parsed)
  );
  // AC-3 of `bsid` 9 and 10 is read at the halved and quartered sample rate, and Motion-JPEG format B through its
  // header, as the maintainer chose
  for code in [&b"A_AC3/BSID9"[..], b"A_AC3/BSID10"] {
    assert_eq!(
      look_up(Code::Matroska(code), &audio).0,
      Found::Codec(Codec::Ac3, Parsed)
    );
  }
  assert_eq!(
    look_up(Code::QuickTime(four(*b"mjpb")), &StreamKind::Video).0,
    Found::Codec(Codec::MotionJpeg, Parsed)
  );
}

#[test]
fn identifies_the_avi_codes_of_rfc_2361_whose_description_names_a_codec() {
  let video = StreamKind::Video;
  for (code, codec) in [
    (*b"CDVC", Codec::Dv),
    (*b"CPLA", Codec::UncompressedVideo),
    (*b"D263", Codec::H263),
    (*b"FLJP", Codec::MotionJpeg),
    (*b"ILVR", Codec::H263),
    (*b"IRAW", Codec::UncompressedVideo),
    (*b"MPEG", Codec::Mpeg1Video),
    (*b"V422", Codec::UncompressedVideo),
    (*b"VIDS", Codec::UncompressedVideo),
    (*b"VIVO", Codec::H263),
    (*b"vivo", Codec::H263),
    (*b"Y211", Codec::UncompressedVideo),
    (*b"Y411", Codec::UncompressedVideo),
    (*b"Y41B", Codec::UncompressedVideo),
    (*b"Y42B", Codec::UncompressedVideo),
    (*b"YUV9", Codec::UncompressedVideo),
    (*b"YUYV", Codec::UncompressedVideo),
  ] {
    let found = look_up(Code::RiffVideo(four(code)), &video).0;
    assert_eq!(found, Found::Codec(codec, IdentificationOnly), "{code:?}");
  }
  // a vendor's code that names no format names nothing, and the subtypes page's `I420` holds over Intel Indeo 4
  for code in [*b"I263", *b"CYUV", *b"CLJR"] {
    assert_eq!(look_up(Code::RiffVideo(four(code)), &video).0, Found::Unknown);
  }
  assert_eq!(
    look_up(Code::RiffVideo(four(*b"I420")), &video).0,
    Found::Codec(Codec::UncompressedVideo, IdentificationOnly)
  );
}

#[test]
fn names_the_spellings_of_uncompressed_video_that_files_store() {
  // QuickTime's `2vuY` of the file format and `2vuy` of its technical note (`apple-tn2162`, Table 1), video codes
  for code in [*b"2vuY", *b"2vuy"] {
    assert_eq!(
      look_up(Code::QuickTime(four(code)), &StreamKind::Video).0,
      Found::Codec(Codec::UncompressedVideo, IdentificationOnly),
      "{code:?}"
    );
    assert_eq!(
      look_up(Code::QuickTime(four(code)), &StreamKind::Audio).0,
      Found::Unknown
    );
  }
  // `Y410`, which the subtypes page abbreviates to "Y40", from the page of 10-bit and 16-bit YUV formats
  assert_eq!(
    look_up(Code::RiffVideo(four(*b"Y410")), &StreamKind::Video).0,
    Found::Codec(Codec::UncompressedVideo, IdentificationOnly)
  );
  // a code is its bytes as stored, so another case or the abbreviation names nothing
  assert_eq!(
    look_up(Code::QuickTime(four(*b"2VUY")), &StreamKind::Video).0,
    Found::Unknown
  );
  for code in [*b"Y40 ", *b"y410"] {
    assert_eq!(
      look_up(Code::RiffVideo(four(code)), &StreamKind::Video).0,
      Found::Unknown
    );
  }
}

#[test]
fn names_webvtt_for_each_webm_identifier_in_the_kind_of_its_track() {
  // `TrackType` 0x11 for subtitles and captions, 0x21 for descriptions and metadata (`webm-container-guidelines`)
  for (code, kind) in [
    ("D_WEBVTT/SUBTITLES", StreamKind::Subtitle),
    ("D_WEBVTT/CAPTIONS", StreamKind::Subtitle),
    ("D_WEBVTT/DESCRIPTIONS", StreamKind::Data),
    ("D_WEBVTT/METADATA", StreamKind::Data),
  ] {
    let found = look_up(Code::Matroska(code.as_bytes()), &kind).0;
    assert_eq!(found, Found::Codec(Codec::WebVtt, IdentificationOnly), "{code}");
  }
}

#[test]
fn names_nothing_for_a_quicktime_track_of_matroska_and_keeps_its_code() {
  // the private data starts after the descriptor that holds the QuickTime code, so nothing names the codec
  for (code, kind) in [
    ("V_QUICKTIME", StreamKind::Video),
    ("A_QUICKTIME", StreamKind::Audio),
    ("A_QUICKTIME/QDMC", StreamKind::Audio),
    ("A_QUICKTIME/QDM2", StreamKind::Audio),
  ] {
    assert_eq!(
      look_up(Code::Matroska(code.as_bytes()), &kind),
      (Found::Unknown, code.to_owned())
    );
  }
}

#[test]
fn reads_a_subformat_through_the_wave_format_tag_that_its_template_holds() {
  let audio = StreamKind::Audio;
  let pcm = template(0x0001);
  let (found, value) = look_up(Code::WaveSubformat(pcm), &audio);
  assert_eq!(found, Found::Codec(Codec::Pcm, Parsed));
  assert_eq!(value, "0100000000001000800000aa00389b71");
  assert_eq!(
    look_up(Code::WaveSubformat(template(0x0003)), &audio).0,
    Found::Codec(Codec::Pcm, Parsed)
  );
  assert_eq!(
    look_up(Code::WaveSubformat(template(0x0160)), &audio).0,
    Found::Codec(Codec::WindowsMediaAudio, PendingParser)
  );
  assert_eq!(
    look_up(Code::WaveSubformat(template(0xa109)), &audio).0,
    Found::Codec(Codec::Speex, IdentificationOnly)
  );
  // the extensible tag in a SubFormat points on, a four-character code is no tag, and another GUID names nothing
  assert_eq!(look_up(Code::WaveSubformat(template(0xfffe)), &audio).0, Found::Unknown);
  let four_character = template(u32::from_le_bytes(*b"H264"));
  assert_eq!(look_up(Code::WaveSubformat(four_character), &audio).0, Found::Unknown);
  let mut other = pcm;
  other[15] ^= 1;
  assert_eq!(look_up(Code::WaveSubformat(other), &audio).0, Found::Unknown);
  assert_eq!(look_up(Code::WaveSubformat(template(0x2000)), &audio).0, Found::Unknown);
}

#[test]
fn tells_a_quicktime_code_of_two_kinds_apart_by_the_kind_of_its_stream() {
  let raw = || Code::QuickTime(four(*b"raw "));
  assert_eq!(
    look_up(raw(), &StreamKind::Video).0,
    Found::Codec(Codec::UncompressedVideo, IdentificationOnly)
  );
  assert_eq!(look_up(raw(), &StreamKind::Audio).0, Found::Codec(Codec::Pcm, Parsed));
  assert_eq!(look_up(raw(), &StreamKind::Unknown).0, Found::Unknown);
  // a code registered for one kind alone names nothing in a stream of another, nor points on from one
  assert_eq!(
    look_up(Code::QuickTime(four(*b"apch")), &StreamKind::Audio).0,
    Found::Unknown
  );
  assert_eq!(
    look_up(Code::QuickTime(four(*b"mp4v")), &StreamKind::Audio).0,
    Found::Unknown
  );
  assert_eq!(
    look_up(Code::QuickTime(four(*b"mp4a")), &StreamKind::Video).0,
    Found::Unknown
  );
  // the same value in two namespaces is read apart: `raw ` of an ISO sample entry is uncompressed audio
  let iso = look_up(Code::IsoSampleEntry(four(*b"raw ")), &StreamKind::Video).0;
  assert_eq!(iso, Found::Codec(Codec::Pcm, IdentificationOnly));
}

#[test]
fn an_invented_code_of_every_namespace_takes_the_fallback_with_its_code_kept() {
  let kind = StreamKind::Video;
  for (code, value) in [
    (Code::Matroska(b"V_FUTURE"), "V_FUTURE"),
    (Code::RiffVideo(four(*b"fut1")), "66757431"),
    (Code::WaveFormatTag(0x1234), "4660"),
    (Code::WaveSubformat([0x5a; 16]), "5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a"),
    (Code::IsoSampleEntry(four(*b"fut1")), "66757431"),
    (Code::Mpeg4ObjectType(0xc0), "192"),
    (Code::QuickTime(four(*b"fut1")), "66757431"),
    // a code of a codec outside plan section 4.2, and a withdrawn one, have no entry either
    (Code::Matroska(b"V_JPEG2000"), "V_JPEG2000"),
    (Code::IsoSampleEntry(four(*b"ec+3")), "65632b33"),
    (Code::Mpeg4ObjectType(0xa5), "165"),
    (Code::Mpeg4ObjectType(0), "0"),
  ] {
    assert_eq!(look_up(code, &kind), (Found::Unknown, value.to_owned()));
  }
}

#[test]
fn spells_a_matroska_code_up_to_its_first_null_octet_and_keeps_a_damaged_one() {
  let audio = StreamKind::Audio;
  let (found, value) = look_up(Code::Matroska(b"A_OPUS\0\x01trailing"), &audio);
  assert_eq!((found, value.as_str()), (Found::Codec(Codec::Opus, Parsed), "A_OPUS"));
  let (found, value) = look_up(Code::Matroska(b"A_OP\x01US\x80"), &audio);
  assert_eq!((found, value.as_str()), (Found::Unknown, "A_OP\u{fffd}US\u{fffd}"));
  assert_eq!(look_up(Code::Matroska(b""), &audio), (Found::Unknown, String::new()));
  // codes are compared as stored, so another case names nothing
  assert_eq!(look_up(Code::Matroska(b"a_flac"), &audio).0, Found::Unknown);
  assert_eq!(
    look_up(Code::RiffVideo(four(*b"h264")), &StreamKind::Video).0,
    Found::Unknown
  );
}
