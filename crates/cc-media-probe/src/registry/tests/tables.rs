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

//! The tables themselves (plan Phase 4, "Tests", registry): no code with two meanings inside one namespace and kind of
//! stream, every alias naming an entry of a codec, each code that points elsewhere pointing to a namespace that its
//! container stores beside it, with a kind where its namespace registers one and a limit of support only for `m4ae`, a
//! code left to its configuration only
//! where a parser reads one that names the codec, each entry of a codec of the kind that its code is registered for,
//! every codec that this version names reachable from a code, and the codecs with a parser held against those whose
//! header a code promises, in both directions.

use std::collections::BTreeSet;

use crate::model::CodecNamespace;
use crate::registry::LONGEST_MATROSKA_CODE;
use crate::registry::entry::{Entry, Meaning, Support};
use crate::registry::iso_sample_entry::ISO_SAMPLE_ENTRIES;
use crate::registry::matroska::MATROSKA_CODEC_IDENTIFIERS;
use crate::registry::mpeg4_object_type::MPEG4_OBJECT_TYPES;
use crate::registry::quicktime::QUICKTIME_CODES;
use crate::registry::riff_video::RIFF_FOUR_CHARACTER_CODES;
use crate::registry::wave_format::WAVE_FORMAT_TAGS;
use crate::{Codec, StreamKind};

/// Each pair of entries of `entries` with the same code, where `by_kind` tells two codecs of different kinds apart, as
/// a QuickTime code's entries are.
fn two_meanings<Code: PartialEq + std::fmt::Debug>(entries: &[Entry<Code>], by_kind: bool) -> Vec<String> {
  let kind = |entry: &Entry<Code>| match &entry.meaning {
    Meaning::Codec(codec, _) => codec.kind(),
    Meaning::Elsewhere(_, kind, _) => kind.clone(),
    _ => None,
  };
  let mut found = Vec::new();
  for (position, entry) in entries.iter().enumerate() {
    for other in entries.iter().take(position) {
      let apart = by_kind && kind(entry).is_some() && kind(other).is_some() && kind(entry) != kind(other);
      if entry.code == other.code && !apart {
        found.push(format!("{:?}", entry.code));
      }
    }
  }
  found
}

/// The namespaces that the entries of `entries` point to.
fn pointed<Code>(entries: &[Entry<Code>]) -> BTreeSet<String> {
  let namespaces = entries.iter().filter_map(|entry| match &entry.meaning {
    Meaning::Elsewhere(namespace, _, _) => Some(namespace.as_str().to_owned()),
    _ => None,
  });
  namespaces.collect()
}

/// The kinds registered for the entries of `entries` that point elsewhere, each `None` where the namespace registers
/// none.
fn registered<Code>(entries: &[Entry<Code>]) -> Vec<Option<StreamKind>> {
  let kinds = entries.iter().filter_map(|entry| match &entry.meaning {
    Meaning::Elsewhere(_, kind, _) => Some(kind.clone()),
    _ => None,
  });
  kinds.collect()
}

/// The codes of `entries` that point elsewhere with a limit of the support of the codec named there.
fn limited<Code: Clone>(entries: &[Entry<Code>]) -> Vec<Code> {
  let codes = entries
    .iter()
    .filter(|entry| matches!(entry.meaning, Meaning::Elsewhere(_, _, most) if most != Support::Parsed));
  codes.map(|entry| entry.code.clone()).collect()
}

/// The codes of `entries` whose codec their configuration names.
fn configured<Code: Clone>(entries: &[Entry<Code>]) -> Vec<Code> {
  let codes = entries
    .iter()
    .filter(|entry| matches!(entry.meaning, Meaning::Configuration))
    .map(|entry| entry.code.clone());
  codes.collect()
}

/// The codecs that the entries of `entries` name, with the support of each.
fn named<Code>(entries: &[Entry<Code>]) -> Vec<(Codec, Support)> {
  let codecs = entries.iter().filter_map(|entry| match &entry.meaning {
    Meaning::Codec(codec, support) => Some((codec.clone(), *support)),
    _ => None,
  });
  codecs.collect()
}

/// The codecs that every table names, with the support of each.
fn every_named() -> Vec<(Codec, Support)> {
  let mut codecs = named(MATROSKA_CODEC_IDENTIFIERS);
  codecs.extend(named(RIFF_FOUR_CHARACTER_CODES));
  codecs.extend(named(WAVE_FORMAT_TAGS));
  codecs.extend(named(ISO_SAMPLE_ENTRIES));
  codecs.extend(named(MPEG4_OBJECT_TYPES));
  codecs.extend(named(QUICKTIME_CODES));
  codecs
}

#[test]
fn no_code_has_two_meanings_inside_one_namespace_and_kind() {
  assert_eq!(two_meanings(MATROSKA_CODEC_IDENTIFIERS, false), Vec::<String>::new());
  assert_eq!(two_meanings(RIFF_FOUR_CHARACTER_CODES, false), Vec::<String>::new());
  assert_eq!(two_meanings(WAVE_FORMAT_TAGS, false), Vec::<String>::new());
  assert_eq!(two_meanings(ISO_SAMPLE_ENTRIES, false), Vec::<String>::new());
  assert_eq!(two_meanings(MPEG4_OBJECT_TYPES, false), Vec::<String>::new());
  assert_eq!(two_meanings(QUICKTIME_CODES, true), Vec::<String>::new());
  // QuickTime registers `raw ` for video and for sound, which the kind of the stream tells apart
  let raw: Vec<Option<StreamKind>> = QUICKTIME_CODES
    .iter()
    .filter(|entry| entry.code == *b"raw ")
    .map(|entry| match &entry.meaning {
      Meaning::Codec(codec, _) => codec.kind(),
      _ => None,
    })
    .collect();
  assert_eq!(raw, [Some(StreamKind::Video), Some(StreamKind::Audio)]);
}

#[test]
fn no_matroska_code_is_longer_than_the_lookup_takes() {
  let mut lengths = MATROSKA_CODEC_IDENTIFIERS.iter().map(|entry| entry.code.len());
  assert!(lengths.all(|length| length <= LONGEST_MATROSKA_CODE));
}

#[test]
fn every_alias_names_an_entry_that_is_no_alias() {
  let aliases: Vec<(&str, &str)> = MATROSKA_CODEC_IDENTIFIERS
    .iter()
    .filter_map(|entry| match entry.meaning {
      Meaning::Alias(target) => Some((entry.code, target)),
      _ => None,
    })
    .collect();
  // the two reclaimed codes, which name what their targets name in the same carriage; the nine superseded AAC codes,
  // whose tracks carry no `AudioSpecificConfig`, are entries of their own
  assert_eq!(aliases, [("S_ASS", "S_TEXT/ASS"), ("S_SSA", "S_TEXT/SSA")]);
  for (code, target) in aliases {
    let entry = MATROSKA_CODEC_IDENTIFIERS.iter().find(|entry| entry.code == target);
    let meaning = entry.map(|entry| &entry.meaning);
    assert!(matches!(meaning, Some(Meaning::Codec(..))), "{code} names {target}");
  }
}

#[test]
fn a_code_points_only_to_a_namespace_that_its_container_stores_beside_it() {
  let names = |namespaces: &[CodecNamespace]| -> BTreeSet<String> {
    namespaces
      .iter()
      .map(|namespace| namespace.as_str().to_owned())
      .collect()
  };
  assert_eq!(
    pointed(MATROSKA_CODEC_IDENTIFIERS),
    names(&[CodecNamespace::RiffFourCharacterCode, CodecNamespace::WaveFormatTag])
  );
  assert_eq!(
    pointed(ISO_SAMPLE_ENTRIES),
    names(&[CodecNamespace::IsoSampleEntry, CodecNamespace::Mpeg4ObjectType])
  );
  // the protected, restricted and incomplete entries of audio, systems, text, subtitles and video, whose original
  // format is a sample entry (`iso-iec-14496-12-2015` sections 8.12, 8.15 and 8.17), and the MPEG-4 entries
  let original: Vec<[u8; 4]> = ISO_SAMPLE_ENTRIES
    .iter()
    .filter(|entry| matches!(entry.meaning, Meaning::Elsewhere(CodecNamespace::IsoSampleEntry, ..)))
    .map(|entry| entry.code)
    .collect();
  let expected = [
    b"enca", b"encs", b"enct", b"encu", b"encv", b"icpa", b"icps", b"icpt", b"icpv", b"resa", b"resv",
  ];
  assert_eq!(original, expected.map(|code| *code));
  let object_type: Vec<[u8; 4]> = ISO_SAMPLE_ENTRIES
    .iter()
    .filter(|entry| matches!(entry.meaning, Meaning::Elsewhere(CodecNamespace::Mpeg4ObjectType, ..)))
    .map(|entry| entry.code)
    .collect();
  assert_eq!(object_type, [*b"m4ae", *b"mp4a", *b"mp4s", *b"mp4v"]);
  // `m4ae` alone limits what it points to, to identification, since no pair parses an enhancement layer (plan section
  // 4.3)
  assert_eq!(limited(ISO_SAMPLE_ENTRIES), [*b"m4ae"]);
  assert_eq!(limited(MATROSKA_CODEC_IDENTIFIERS), Vec::<&str>::new());
  assert_eq!(limited(WAVE_FORMAT_TAGS), Vec::<u16>::new());
  assert_eq!(limited(QUICKTIME_CODES), Vec::<[u8; 4]>::new());
  assert_eq!(pointed(WAVE_FORMAT_TAGS), names(&[CodecNamespace::WaveSubformat]));
  assert_eq!(pointed(QUICKTIME_CODES), names(&[CodecNamespace::Mpeg4ObjectType]));
  assert_eq!(pointed(RIFF_FOUR_CHARACTER_CODES), BTreeSet::new());
  assert_eq!(pointed(MPEG4_OBJECT_TYPES), BTreeSet::new());
  // QuickTime registers `mp4v` for video and `mp4a` for sound; the other namespaces register a code for every kind
  assert_eq!(
    registered(QUICKTIME_CODES),
    [Some(StreamKind::Video), Some(StreamKind::Audio)]
  );
  for kinds in [
    registered(MATROSKA_CODEC_IDENTIFIERS),
    registered(ISO_SAMPLE_ENTRIES),
    registered(WAVE_FORMAT_TAGS),
  ] {
    assert!(kinds.iter().all(Option::is_none));
  }
}

#[test]
fn leaves_a_codec_to_its_configuration_only_where_a_parser_reads_one_that_names_it() {
  // object type 0x40, whose `AudioSpecificConfig` names the codec by its audio object type, `stpp`, whose namespace
  // field tells TTML from another XML subtitle format, and `stxt` and `sbtt`, whose `mime_format` names their format
  assert_eq!(configured(MPEG4_OBJECT_TYPES), [0x40]);
  assert_eq!(configured(ISO_SAMPLE_ENTRIES), [*b"sbtt", *b"stpp", *b"stxt"]);
  assert_eq!(configured(MATROSKA_CODEC_IDENTIFIERS), Vec::<&str>::new());
  assert_eq!(configured(RIFF_FOUR_CHARACTER_CODES), Vec::<[u8; 4]>::new());
  assert_eq!(configured(WAVE_FORMAT_TAGS), Vec::<u16>::new());
  assert_eq!(configured(QUICKTIME_CODES), Vec::<[u8; 4]>::new());
}

#[test]
fn each_code_names_a_codec_of_the_kind_that_it_is_registered_for() {
  // A Matroska code's prefix is its track type's (`ietf-draft-cellar-codec` section 3.1.1). A WebM WebVTT track's
  // `D_` is WebVTT whatever its track type: 0x11 for subtitles and captions, 0x21, data, for descriptions and
  // metadata (`webm-container-guidelines`, "Storing WebVTT data in a WebM Track"; field guide F19), so the codec's own
  // kind and its track's differ there
  for entry in MATROSKA_CODEC_IDENTIFIERS {
    let kind = match entry.code.split_once('_').map(|(prefix, _)| prefix) {
      Some("V") => StreamKind::Video,
      Some("A") => StreamKind::Audio,
      Some("D") if entry.code.ends_with("/DESCRIPTIONS") || entry.code.ends_with("/METADATA") => StreamKind::Data,
      Some("S" | "D") => StreamKind::Subtitle,
      Some("B") => StreamKind::Buttons,
      _ => panic!("{} has no prefix", entry.code),
    };
    match &entry.meaning {
      Meaning::Codec(codec, _) if entry.code.starts_with("D_") => {
        assert_eq!(codec, &Codec::WebVtt, "{}", entry.code);
        assert_eq!(kind == StreamKind::Data, codec.kind() != Some(kind), "{}", entry.code);
      }
      Meaning::Codec(codec, _) => assert_eq!(codec.kind(), Some(kind), "{}", entry.code),
      _ => {}
    }
    let syntax = entry
      .code
      .bytes()
      .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || b"_/".contains(&byte));
    assert!(syntax, "{}", entry.code);
  }
  // A QuickTime code's entry names a codec of a kind, whose stream alone it names its codec in, or points elsewhere
  // from a stream of the kind registered
  for entry in QUICKTIME_CODES {
    assert!(!matches!(entry.meaning, Meaning::Alias(_)), "{:?}", entry.code);
  }
  for entry in RIFF_FOUR_CHARACTER_CODES {
    assert!(matches!(&entry.meaning, Meaning::Codec(codec, _) if codec.kind() == Some(StreamKind::Video)));
  }
  for entry in WAVE_FORMAT_TAGS {
    if let Meaning::Codec(codec, _) = &entry.meaning {
      assert_eq!(codec.kind(), Some(StreamKind::Audio), "{:#06x}", entry.code);
    }
  }
}

#[test]
fn every_codec_that_this_version_names_is_reachable_from_a_code() {
  let reached = every_named();
  // TTML alone is reached through a configuration, the namespace field of the sample entry `stpp`
  let configured = [Codec::Ttml];
  for (codec, _, _, _) in Codec::EVERY_NAMED {
    let entry = reached.iter().any(|(named, _)| *named == codec);
    assert!(entry != configured.contains(&codec), "{codec:?}");
  }
  // every codec that a code names has a variant of its own, never the fallback
  assert!(reached.iter().all(|(codec, _)| codec.name().is_some()));
}

/// The codecs that have a parser: those whose typed details this version holds, since each parser gives the details of
/// its codec. So a kind of details that a later task adds brings its codec here, as the review of plan revision 284
/// asked, which found the list of this test left at FLAC.
#[cfg(feature = "serde")]
fn with_a_parser() -> Vec<Codec> {
  let details = crate::details::CodecDetails::of_every_kind();
  let codecs = Codec::EVERY_NAMED.into_iter().map(|(codec, _, _, _)| codec);
  codecs
    .filter(|codec| details.iter().any(|details| details.fits(Some(codec))))
    .collect()
}

#[cfg(feature = "serde")]
#[test]
fn every_codec_with_a_parser_is_reachable_from_a_code_whose_pair_parses_it() {
  let parsers = with_a_parser();
  // The codecs of plan Phase 4's rows of section 4.3, each with its own parser or, for MPEG-1 and MPEG-2 video, one
  // that reads both.
  let of_phase_4 = [
    Codec::H264,
    Codec::H265,
    Codec::H266,
    Codec::Av1,
    Codec::Vp8,
    Codec::Vp9,
    Codec::Mpeg1Video,
    Codec::Mpeg2Video,
    Codec::ProRes,
    Codec::Dv,
    Codec::Ffv1,
    Codec::MotionJpeg,
    Codec::Aac,
    Codec::MpegAudio,
    Codec::Ac3,
    Codec::EnhancedAc3,
    Codec::Ac4,
    Codec::Dts,
    Codec::TrueHd,
    Codec::Flac,
    Codec::Opus,
    Codec::Vorbis,
    Codec::Alac,
    Codec::Pcm,
    Codec::WebVtt,
    Codec::ThreeGppTimedText,
    Codec::VobSub,
    Codec::Pgs,
    Codec::DvbSubtitle,
  ];
  for codec in &of_phase_4 {
    assert!(parsers.contains(codec), "{codec:?} has no parser");
  }
  // H.266 alone waits for a container: its parser reads the start-code byte stream, which transport streams (Phase 10)
  // and raw files (Phase 12) carry, while no approved source gives the configuration record of Matroska and MP4
  let waiting_for_a_carriage = [Codec::H266];
  // The codecs that a code promises for the parser of a later phase of `0.1.0`, which takes its codecs off this list:
  // SSA and ASS (Phase 5), and H.263, AMR, AMR-WB and QuickTime text (Phase 6)
  let waiting_for_a_parser = [
    Codec::SubStationAlpha,
    Codec::AdvancedSubStationAlpha,
    Codec::H263,
    Codec::Amr,
    Codec::AmrWideband,
    Codec::QuickTimeText,
  ];
  let named = every_named();
  for (codec, _, _, _) in Codec::EVERY_NAMED {
    let promised = named
      .iter()
      .any(|(named, support)| *named == codec && *support == Support::Parsed);
    let expected = if parsers.contains(&codec) {
      !waiting_for_a_carriage.contains(&codec)
    } else {
      waiting_for_a_parser.contains(&codec)
    };
    assert_eq!(promised, expected, "{codec:?}");
  }
}
