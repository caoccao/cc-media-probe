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

//! The FLAC codec header's mapping to the normalized model (field guide section 5.6) and its details: each field,
//! the channel layout from the mask or the default assignment, each of its positions charged to the retained data, and
//! the values that RFC 9639 forbids.

use super::support::{PACKETS, STREAM, block, comment, given, streaminfo, whole_packet};
use crate::codecs::audio::flac::{Continuation, FlacFinding, parse};
use crate::codecs::{Assembled, AudioHeader, CodecFinding, Context, Outcome};
use crate::completeness::{Identification, Reason, ReasonKind};
use crate::input::{Budget, POSITION_CHARGE};
use crate::model::{ChannelLayout, Speaker};
use crate::{Limit, Limits, Rational};

/// The mapping of the parsed header of `bytes`, a whole packet of metadata blocks.
fn mapped(bytes: &[u8]) -> (AudioHeader, Vec<CodecFinding>) {
  let Outcome::Parsed(header) = whole_packet(PACKETS, bytes).outcome else {
    panic!("{bytes:02x?}")
  };
  let (audio, findings, _) = given(&Assembled::Parsed(header), &header);
  (audio, findings)
}

/// A comment's fields, a block after it where one follows, and the finding that they give.
type Case<'fields> = (&'fields [&'fields [u8]], Option<Vec<u8>>, FlacFinding);

/// The speakers of `layout`, each position's or none.
fn speakers(layout: Option<&ChannelLayout>) -> Vec<Option<Speaker>> {
  let layout = layout.expect("a layout");
  layout
    .channels()
    .iter()
    .map(|position| position.speaker().cloned())
    .collect()
}

/// A streaminfo block whose number of channels minus 1 is `channels_minus_one`, flagged last where `last` says so.
fn channels(channels_minus_one: u8, last: bool) -> Vec<u8> {
  let mut bytes = streaminfo(last);
  bytes[4 + 12] = (bytes[4 + 12] & 0xf1) | (channels_minus_one << 1);
  bytes
}

#[test]
fn maps_the_streaminfo_of_rfc_9639_appendix_d_1_with_the_default_stereo_layout() {
  let (audio, findings) = mapped(&streaminfo(true));
  assert_eq!(audio.sample_rate, Rational::new(44_100, 1));
  assert_eq!(
    (audio.channel_count, audio.bit_depth, audio.sample_count),
    (Some(2), Some(16), Some(1))
  );
  assert_eq!(
    speakers(audio.channel_layout.as_ref()),
    [Some(Speaker::FrontLeft), Some(Speaker::FrontRight)]
  );
  assert_eq!(findings, []);
}

#[test]
fn gives_the_default_assignment_of_each_count_with_mono_centered_and_the_surround_pair_unassigned() {
  let expected: [&[Option<Speaker>]; 8] = [
    &[Some(Speaker::FrontCenter)],
    &[Some(Speaker::FrontLeft), Some(Speaker::FrontRight)],
    &[
      Some(Speaker::FrontLeft),
      Some(Speaker::FrontRight),
      Some(Speaker::FrontCenter),
    ],
    &[
      Some(Speaker::FrontLeft),
      Some(Speaker::FrontRight),
      Some(Speaker::BackLeft),
      Some(Speaker::BackRight),
    ],
    &[
      Some(Speaker::FrontLeft),
      Some(Speaker::FrontRight),
      Some(Speaker::FrontCenter),
      None,
      None,
    ],
    &[
      Some(Speaker::FrontLeft),
      Some(Speaker::FrontRight),
      Some(Speaker::FrontCenter),
      Some(Speaker::LowFrequency),
      None,
      None,
    ],
    &[
      Some(Speaker::FrontLeft),
      Some(Speaker::FrontRight),
      Some(Speaker::FrontCenter),
      Some(Speaker::LowFrequency),
      Some(Speaker::BackCenter),
      Some(Speaker::SideLeft),
      Some(Speaker::SideRight),
    ],
    &[
      Some(Speaker::FrontLeft),
      Some(Speaker::FrontRight),
      Some(Speaker::FrontCenter),
      Some(Speaker::LowFrequency),
      Some(Speaker::BackLeft),
      Some(Speaker::BackRight),
      Some(Speaker::SideLeft),
      Some(Speaker::SideRight),
    ],
  ];
  for (channels_minus_one, expected) in (0_u8..).zip(expected) {
    let (audio, _) = mapped(&channels(channels_minus_one, true));
    assert_eq!(audio.channel_count, Some(u64::from(channels_minus_one) + 1));
    assert_eq!(
      speakers(audio.channel_layout.as_ref()),
      expected,
      "{channels_minus_one}"
    );
    let layout = audio.channel_layout.unwrap();
    let unassigned = layout
      .channels()
      .iter()
      .filter(|position| position.is_unassigned())
      .count();
    assert_eq!(unassigned, expected.iter().filter(|speaker| speaker.is_none()).count());
  }
}

#[test]
fn the_retained_data_keeps_each_position_of_a_layout_or_nothing_of_the_header() {
  // The default assignment of each count, and a mask of one speaker among eight channels.
  let mut masked = channels(7, false);
  masked.extend(comment(true, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x8"]));
  let mut cases: Vec<(Vec<u8>, u64)> = (0..8)
    .map(|minus_one| (channels(minus_one, true), u64::from(minus_one) + 1))
    .collect();
  cases.push((masked, 8));
  for (bytes, positions) in cases {
    let Outcome::Parsed(header) = whole_packet(PACKETS, &bytes).outcome else {
      panic!("{bytes:02x?}")
    };
    let within = |retained: u64| {
      let mut budget = Budget::new(&Limits::new().with_retained_data(retained));
      let mapped = crate::codecs::audio::flac::mapped(&Assembled::Parsed(header), &header, &mut budget);
      (mapped, budget)
    };
    let charge = positions * POSITION_CHARGE;
    let (whole, budget) = within(charge);
    assert_eq!(
      speakers(whole.unwrap().audio.channel_layout.as_ref()).len() as u64,
      positions
    );
    assert_eq!(
      (budget.usage().retained_data(), budget.exhausted()),
      (charge, Vec::new())
    );
    for retained in [0, charge - 1] {
      let (refused, budget) = within(retained);
      assert_eq!(refused.err(), Some(Limit::RetainedData), "{positions} {retained}");
      assert_eq!(
        (budget.usage().retained_data(), budget.exhausted()),
        (0, vec![Limit::RetainedData])
      );
    }
  }
}

#[test]
fn a_mask_overrides_the_default_and_a_comment_that_breaks_a_rule_gives_no_layout() {
  let with = |fields: &[&[u8]], extra: Option<Vec<u8>>| {
    let mut bytes = channels(3, false);
    bytes.extend(comment(extra.is_none(), fields));
    if let Some(extra) = extra {
      bytes.extend(extra);
    }
    mapped(&bytes)
  };
  // A lone LFE among four channels, the rest unassigned (RFC 9639 section 8.6.2).
  let (audio, findings) = with(&[b"waveformatextensible_channel_mask=0X8"], None);
  assert_eq!(
    speakers(audio.channel_layout.as_ref()),
    [Some(Speaker::LowFrequency), None, None, None]
  );
  assert_eq!(findings, []);
  // A comment without a mask field keeps the default.
  let (audio, _) = with(&[b"TITLE=a"], None);
  assert_eq!(speakers(audio.channel_layout.as_ref())[2], Some(Speaker::BackLeft));
  let cases: [Case<'_>; 7] = [
    (
      &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=eight"],
      None,
      FlacFinding::ChannelMaskInvalid,
    ),
    // A field without =, the mask's bare name or another one, as the second review of plan Phase 4, task 1, read.
    (
      &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK"],
      None,
      FlacFinding::VorbisCommentFieldMalformed,
    ),
    (&[b"TITLE=a", b"ARTIST"], None, FlacFinding::VorbisCommentFieldMalformed),
    (
      &[
        b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3",
        b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x33",
      ],
      None,
      FlacFinding::ChannelMaskRepeated,
    ),
    (
      &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x1f"],
      None,
      FlacFinding::ChannelMaskUnusable,
    ),
    (
      &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x40000"],
      None,
      FlacFinding::ChannelMaskUnusable,
    ),
    (
      &[b"TITLE=a"],
      Some(comment(true, &[])),
      FlacFinding::VorbisCommentRepeated,
    ),
  ];
  for (fields, extra, finding) in cases {
    let (audio, findings) = with(fields, extra);
    assert_eq!(audio.channel_layout, None, "{finding:?}");
    assert_eq!(audio.channel_count, Some(4));
    assert_eq!(findings, [CodecFinding::Flac(finding)]);
  }
  let mut damaged = channels(3, false);
  damaged.extend(block(4, true, &[9, 0, 0, 0, 0, 0, 0, 0]));
  let (audio, findings) = mapped(&damaged);
  assert_eq!(audio.channel_layout, None);
  assert_eq!(findings, [CodecFinding::Flac(FlacFinding::VorbisCommentDamaged)]);
}

#[test]
fn a_header_cut_before_its_last_block_gives_no_default_but_keeps_a_mask_read_whole() {
  let mut bytes = channels(1, false);
  let established = parse(STREAM, Context::default(), &bytes, Continuation::default(), true).established;
  let ended = Assembled::Ended {
    reason: Reason::exhausted(Limit::HeaderBytesPerStream),
    fields: true,
    attempted: true,
  };
  let (audio, ..) = given(&ended, &established);
  assert_eq!((audio.channel_count, audio.channel_layout), (Some(2), None));
  bytes.extend(comment(false, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]));
  let established = parse(STREAM, Context::default(), &bytes, Continuation::default(), true).established;
  let (audio, ..) = given(&ended, &established);
  assert_eq!(
    speakers(audio.channel_layout.as_ref()),
    [Some(Speaker::FrontLeft), Some(Speaker::FrontRight)]
  );
  // A second comment that the header ends in counts from its first byte, in either framing: the comment is
  // repeated, so the first one's mask gives no layout.
  let second = comment(true, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]);
  for cut in 1..second.len() {
    let mut cut_short = bytes.clone();
    cut_short.extend(&second[..cut]);
    let unfinished = Context {
      packet_length: Some(cut_short.len() + second.len() - cut),
      last: false,
    };
    for (input, context) in [(STREAM, Context::default()), (PACKETS, unfinished)] {
      let established = parse(input, context, &cut_short, Continuation::default(), false).established;
      assert_eq!(established.comments.blocks, 2, "{cut}");
      let (audio, findings, _) = given(&ended, &established);
      assert_eq!(audio.channel_layout, None, "{cut}");
      assert_eq!(
        findings,
        [CodecFinding::Flac(FlacFinding::VorbisCommentRepeated)],
        "{cut}"
      );
    }
  }
}

#[test]
fn a_forbidden_value_leaves_the_header_parsed_withholds_its_field_and_warns() {
  // A minimum block size of 8, a maximum below the minimum, bits per sample of 3 and a sample rate of 0.
  let mut bytes = streaminfo(true);
  bytes[4..6].copy_from_slice(&[0x00, 0x08]);
  bytes[4 + 12] &= 0xfe;
  bytes[4 + 13] = (bytes[4 + 13] & 0x0f) | 0x20;
  let (audio, findings) = mapped(&bytes);
  assert_eq!((audio.bit_depth, audio.channel_count), (None, Some(2)));
  assert_eq!(
    findings,
    [
      CodecFinding::Flac(FlacFinding::BlockSizeForbidden),
      CodecFinding::Flac(FlacFinding::BitsPerSampleForbidden)
    ]
  );
  let mut reversed = streaminfo(true);
  reversed[6..8].copy_from_slice(&[0x01, 0x00]);
  assert_eq!(
    mapped(&reversed).1,
    [CodecFinding::Flac(FlacFinding::BlockSizeForbidden)]
  );
  // A sample rate of 0 is permitted for data that is not audio: no rate and no sample count, and no finding.
  let mut silent = streaminfo(true);
  silent[4 + 10..4 + 12].copy_from_slice(&[0, 0]);
  silent[4 + 12] &= 0x0f;
  let (audio, findings) = mapped(&silent);
  assert_eq!(
    (audio.sample_rate, audio.sample_count, findings),
    (None, None, Vec::new())
  );
}

#[test]
fn a_malformed_header_gives_no_field_and_another_version_its_finding_while_the_details_keep_what_was_read() {
  let mut bytes = streaminfo(false);
  bytes.extend(block(127, true, &[]));
  let result = whole_packet(PACKETS, &bytes);
  assert_eq!(result.outcome, Outcome::Malformed);
  let (audio, findings, flac) = given(&Assembled::Malformed, &result.established);
  assert_eq!((audio, findings), (AudioHeader::default(), Vec::new()));
  assert_eq!(
    (flac.sample_rate(), flac.maximum_block_size()),
    (Some(44_100), Some(4096))
  );
  let unsupported = whole_packet(super::support::BOX, &[2, 0, 0, 0]);
  let (audio, findings, flac) = given(&Assembled::UnsupportedVersion, &unsupported.established);
  assert_eq!(
    (audio, findings),
    (
      AudioHeader::default(),
      vec![CodecFinding::ConfigurationVersionUnsupported]
    )
  );
  assert_eq!((flac.configuration_version(), flac.sample_rate()), (Some(2), None));
  assert_eq!(
    Assembled::<Continuation, ()>::UnsupportedVersion
      .status()
      .identification(),
    Some(&Identification::UnsupportedVersion)
  );
  let (_, code, _) = CodecFinding::ConfigurationVersionUnsupported.description();
  assert_eq!(code, "codec.configuration_version_unsupported");
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  assert_eq!(truncated.kind(), &ReasonKind::TruncatedInput);
}
