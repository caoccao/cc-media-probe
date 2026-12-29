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

//! The header state and the profile that a track's codec and type give (the Matroska codec mapping; the WebM
//! Container Guidelines, "Video Codec", "Audio Codecs" and "Storing WebVTT data in a WebM Track").

use super::boundaries::warns;
use super::cases::{details, header};
use cc_media_probe::completeness::{HeaderState, HeadersStatus, Identification};
use cc_media_probe::{Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const PROFILE: &str = "matroska.webm_profile";

/// A document with one track, which has a `codec` where there is one, a type `kind` and the `extra` fields.
fn built(document: &str, kind: Option<u64>, codec: Option<&str>, extra: Vec<Element>) -> Vec<u8> {
  let mut fields = vec![Element::unsigned(0xD7, 1), Element::unsigned(0x73C5, 1)];
  fields.extend(kind.map(|kind| Element::unsigned(0x83, kind)));
  fields.extend(codec.map(|codec| Element::new(0x86, codec.as_bytes())));
  fields.extend(extra);
  let tracks = Element::master(0x1654_AE6B, [Element::master(0xAE, fields)]);
  let segment = Element::master(0x1853_8067, [tracks]).build().unwrap();
  [header(document), segment].concat()
}

fn probed(document: &str, kind: Option<u64>, codec: &str, extra: Vec<Element>) -> MediaReport {
  probe_bytes(&built(document, kind, Some(codec), extra)).unwrap()
}

/// A type that no codec of the profile has is outside it, whatever keeps the codec from being known (the review of plan
/// revision 311).
#[test]
fn the_profile_holds_a_track_to_its_type_alone() {
  for kind in 0..=40 {
    let is_outside = !matches!(kind, 1 | 2 | 17 | 33);
    for (document, warned) in [("webm", is_outside), ("matroska", false)] {
      let report = probe_bytes(&built(document, Some(kind), None, Vec::new())).unwrap();
      assert_eq!(warns(&report, PROFILE), warned, "type {kind} in {document}");
      assert!(warns(&report, "matroska.missing_element"));
      details(&report);
    }
  }
  // The storage has no room for a long identifier, which the profile has not either.
  let codec = "V_".repeat(4_000);
  for (kind, is_outside) in [(1, false), (18, true)] {
    let bytes = built("webm", Some(kind), Some(&codec), Vec::new());
    assert!(warns(&probe_bytes(&bytes).unwrap(), PROFILE));
    for limits in [
      Limits::new().with_retained_data(8_000),
      Limits::new().with_working_memory(8_000),
    ] {
      let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
      let track = details(&report).track(0).unwrap();
      assert_eq!((track.track_number(), track.codec_identifier()), (Some(1), None));
      assert_eq!(warns(&report, PROFILE), is_outside, "type {kind}");
    }
  }
}

#[test]
fn a_codec_whose_parser_comes_later_is_identified_for_good() {
  for (kind, codec) in [
    (1, "V_DIRAC"),
    (1, "V_THEORA"),
    (1, "V_VC1"),
    (2, "A_WAVPACK4"),
    (2, "A_TTA1"),
    (2, "A_REAL/COOK"),
    (17, "S_TEXT/USF"),
    (17, "S_HDMV/TEXTST"),
  ] {
    let report = probed("matroska", Some(kind), codec, Vec::new());
    let status = report.streams()[0].header_status();
    assert_eq!(status.state(), &HeaderState::Identified, "{codec}");
    assert_eq!(status.identification(), Some(&Identification::PendingParser));
    assert_eq!(report.completeness().headers(), &HeadersStatus::Complete);
    assert!(report.completeness().is_complete());
    details(&report);
    // Private data that this version does not read yet can hold the header.
    let report = probed("matroska", Some(kind), codec, vec![Element::new(0x63A2, [1])]);
    assert_eq!(report.streams()[0].header_status().state(), &HeaderState::NotAttempted);
    assert_eq!(report.completeness().headers(), &HeadersStatus::Incomplete);
    details(&report);
  }
}

#[test]
fn the_profile_holds_each_codec_to_its_track_type() {
  let types = [
    ("V_VP8", 1),
    ("V_VP9", 1),
    ("A_VORBIS", 2),
    ("A_OPUS", 2),
    ("D_WEBVTT/SUBTITLES", 17),
    ("D_WEBVTT/CAPTIONS", 17),
    ("D_WEBVTT/DESCRIPTIONS", 33),
    ("D_WEBVTT/METADATA", 33),
  ];
  for (codec, own) in types {
    // Types 3 and 32 are data as type 33 is, 99 is in no registry, and no track can have 0 (the review of plan revision
    // 313).
    for kind in [0, 1, 2, 3, 17, 18, 32, 33, 99] {
      let report = probed("webm", Some(kind), codec, Vec::new());
      assert_eq!(warns(&report, PROFILE), kind != own, "{codec} of type {kind}");
      details(&report);
      assert!(!warns(&probed("matroska", Some(kind), codec, Vec::new()), PROFILE));
    }
    // A type that the entry does not state is missing, which has a warning of its own.
    let report = probed("webm", None, codec, Vec::new());
    assert!(!warns(&report, PROFILE));
    assert!(warns(&report, "matroska.missing_element"));
  }
  for (kind, codec) in [
    (17, "S_TEXT/WEBVTT"),
    (17, "D_WEBVTT/CHAPTERS"),
    (1, "V_AV1"),
    (2, "A_FLAC"),
  ] {
    assert!(
      warns(&probed("webm", Some(kind), codec, Vec::new()), PROFILE),
      "{codec}"
    );
  }
}
