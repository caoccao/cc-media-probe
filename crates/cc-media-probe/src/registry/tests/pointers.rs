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

//! The codes that point elsewhere (plan milestone 4D): the namespace whose code names the codec, with the most support
//! that the codec named there may have, and that limit held through every later lookup of the chain, so that the
//! MPEG-4 audio enhancement layer `m4ae` stays identified alone whatever its object type names, as the maintainer
//! chose at the third review of plan Phase 4, task 2.

use super::lookups::{four, look_up};
use crate::model::CodecNamespace;
use crate::registry::Support::{IdentificationOnly, Parsed, PendingParser};
use crate::registry::{Code, Found, identify};
use crate::{Codec, StreamKind};

/// What the last code of `chain` names, each code looked up with the limit of the one before it, as a container's
/// walker follows them, and the first with any support.
fn follow(chain: &[Code<'_>], kind: &StreamKind) -> Found {
  let mut most = Parsed;
  let mut found = Found::Unknown;
  for code in chain {
    found = identify(code, kind, most).found;
    if let Found::Elsewhere(_, limit) = &found {
      most = *limit;
    }
  }
  found
}

#[test]
fn points_to_the_namespace_whose_code_names_the_codec() {
  for (code, kind, namespace, most) in [
    (
      Code::Matroska(b"V_MS/VFW/FOURCC"),
      StreamKind::Unknown,
      CodecNamespace::RiffFourCharacterCode,
      Parsed,
    ),
    (
      Code::Matroska(b"A_MS/ACM"),
      StreamKind::Unknown,
      CodecNamespace::WaveFormatTag,
      Parsed,
    ),
    (
      Code::IsoSampleEntry(four(*b"mp4a")),
      StreamKind::Unknown,
      CodecNamespace::Mpeg4ObjectType,
      Parsed,
    ),
    (
      Code::IsoSampleEntry(four(*b"encv")),
      StreamKind::Unknown,
      CodecNamespace::IsoSampleEntry,
      Parsed,
    ),
    (
      Code::IsoSampleEntry(four(*b"icpv")),
      StreamKind::Unknown,
      CodecNamespace::IsoSampleEntry,
      Parsed,
    ),
    // no pair parses an enhancement layer (plan section 4.3)
    (
      Code::IsoSampleEntry(four(*b"m4ae")),
      StreamKind::Unknown,
      CodecNamespace::Mpeg4ObjectType,
      IdentificationOnly,
    ),
    (
      Code::WaveFormatTag(0xfffe),
      StreamKind::Unknown,
      CodecNamespace::WaveSubformat,
      Parsed,
    ),
    (
      Code::QuickTime(four(*b"mp4v")),
      StreamKind::Video,
      CodecNamespace::Mpeg4ObjectType,
      Parsed,
    ),
    (
      Code::QuickTime(four(*b"mp4a")),
      StreamKind::Audio,
      CodecNamespace::Mpeg4ObjectType,
      Parsed,
    ),
  ] {
    assert_eq!(look_up(code, &kind).0, Found::Elsewhere(namespace, most));
  }
}

#[test]
fn holds_what_an_enhancement_layer_points_to_to_identification_alone() {
  let audio = StreamKind::Audio;
  let m4ae = Code::IsoSampleEntry(four(*b"m4ae"));
  let mp4a = Code::IsoSampleEntry(four(*b"mp4a"));
  // MPEG-1 audio, parsed beneath `mp4a` and identified alone beneath `m4ae`
  let layer = Code::Mpeg4ObjectType(0x6b);
  assert_eq!(follow(&[mp4a, layer], &audio), Found::Codec(Codec::MpegAudio, Parsed));
  assert_eq!(
    follow(&[m4ae, layer], &audio),
    Found::Codec(Codec::MpegAudio, IdentificationOnly)
  );
  // MPEG-4 audio, whose configuration names the codec, with the same limit
  let configured = Code::Mpeg4ObjectType(0x40);
  assert_eq!(follow(&[mp4a, configured], &audio), Found::Configuration(Parsed));
  assert_eq!(
    follow(&[m4ae, configured], &audio),
    Found::Configuration(IdentificationOnly)
  );
  // an encrypted enhancement layer keeps the limit of its original format, an encrypted `mp4a` none
  let encrypted = Code::IsoSampleEntry(four(*b"enca"));
  assert_eq!(
    follow(&[encrypted, m4ae, configured], &audio),
    Found::Configuration(IdentificationOnly)
  );
  assert_eq!(
    follow(&[encrypted, mp4a, Code::Mpeg4ObjectType(0x66)], &audio),
    Found::Codec(Codec::Aac, Parsed)
  );
  // QuickTime's `mp4a` sets none, and an object type of no entry names nothing whatever the limit
  let quicktime = Code::QuickTime(four(*b"mp4a"));
  assert_eq!(follow(&[quicktime, configured], &audio), Found::Configuration(Parsed));
  assert_eq!(follow(&[m4ae, Code::Mpeg4ObjectType(0xff)], &audio), Found::Unknown);
}

#[test]
fn lowers_support_to_a_limit_and_never_raises_it() {
  let supports = [Parsed, PendingParser, IdentificationOnly];
  for (position, support) in supports.iter().enumerate() {
    for (limit_position, limit) in supports.iter().enumerate() {
      let least = supports[position.max(limit_position)];
      assert_eq!(support.within(*limit), least, "{support:?} {limit:?}");
    }
  }
  // Theora in Matroska, whose parser a later release adds, under each limit
  let theora = Code::Matroska(b"V_THEORA");
  for (limit, expected) in [
    (Parsed, PendingParser),
    (PendingParser, PendingParser),
    (IdentificationOnly, IdentificationOnly),
  ] {
    let found = identify(&theora, &StreamKind::Video, limit).found;
    assert_eq!(found, Found::Codec(Codec::Theora, expected), "{limit:?}");
  }
}
