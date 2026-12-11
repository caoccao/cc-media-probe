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

//! The FLAC codec header's fixtures (plan Phase 4: a hex fixture for each representation), read through the test
//! kit: each seed of `flac_codec` reaches the target with the outcome that its route records, and the parser and the
//! mapping give what the fixture's comments state, as the maintainer chose on 2026-12-10, so that a fixture's route
//! records only its outcome.

use cc_media_probe_testkit::fixture::{Fixture, names};

use super::support::{BOX, PACKETS};
use crate::Rational;
use crate::codecs::audio::flac::{FlacFinding, Input, audio_header, details};
use crate::codecs::{Assembled, AudioHeader, CodecFinding, Outcome};
use crate::details::{CodecDetails, FlacDetails};
use crate::fuzzing_entry_points::{Target, encode, run};
use crate::model::Speaker;

/// The FLAC codec's fixtures, each with the input of its representation.
const FIXTURES: [(&str, Input); 5] = [
  ("flac/six-channels-with-mask", PACKETS),
  ("flac/configuration-box", BOX),
  ("flac/configuration-box-version-1", BOX),
  ("flac/forbidden-values", PACKETS),
  ("flac/decoding-example-1#1", PACKETS),
];

/// The bytes of the seed `name` of a FLAC fixture, a whole fixture or its region `#n`.
fn seed_bytes(name: &str) -> Vec<u8> {
  let (fixture_name, region) = name
    .split_once('#')
    .map_or((name, None), |(name, region)| (name, Some(region)));
  let fixture = Fixture::load(fixture_name).unwrap();
  let region = region.map(|region| region.parse::<usize>().unwrap());
  let seed = fixture.seeds().into_iter().find(|seed| seed.region == region).unwrap();
  assert_eq!(seed.route.target, "flac_codec", "{name}");
  seed.bytes.to_vec()
}

/// The mapping and the details of the whole packet `bytes` of `input`, with the parser's outcome.
fn read(input: Input, bytes: &[u8]) -> (Outcome<(), ()>, AudioHeader, Vec<CodecFinding>, FlacDetails) {
  let result = super::support::whole_packet(input, bytes);
  let (ending, outcome) = match result.outcome {
    Outcome::Parsed(header) => (Assembled::Parsed(header), Outcome::Parsed(())),
    Outcome::UnsupportedVersion => (Assembled::UnsupportedVersion, Outcome::UnsupportedVersion),
    other => panic!("{other:?}"),
  };
  let (audio, findings) = audio_header(&ending, &result.established);
  let CodecDetails::Flac(flac) = details(&result.established) else {
    panic!()
  };
  (outcome, audio, findings, flac)
}

#[test]
fn each_seed_of_the_flac_codec_reaches_its_target_with_its_recorded_outcome() {
  let flac_fixtures: Vec<String> = names()
    .unwrap()
    .into_iter()
    .filter(|name| name.starts_with("flac/"))
    .collect();
  let mut reached = 0;
  for name in flac_fixtures {
    let fixture = Fixture::load(&name).unwrap();
    for seed in fixture.seeds() {
      if seed.route.target != "flac_codec" {
        continue;
      }
      let input = encode(
        Target::FlacCodec,
        seed.route.representation.as_deref(),
        &seed.route.context,
        seed.file_name,
        seed.bytes,
      )
      .unwrap();
      let outcome = run(Target::FlacCodec, &input);
      assert_eq!(outcome.outcome(), seed.route.outcome, "{}", seed.name);
      reached += 1;
    }
  }
  assert_eq!(reached, FIXTURES.len());
}

#[test]
fn the_six_channels_take_the_layout_that_their_mask_states() {
  let (outcome, audio, findings, flac) = read(FIXTURES[0].1, &seed_bytes(FIXTURES[0].0));
  assert_eq!((outcome, findings), (Outcome::Parsed(()), Vec::new()));
  assert_eq!(audio.sample_rate, Rational::new(48_000, 1));
  assert_eq!(
    (audio.channel_count, audio.bit_depth, audio.sample_count),
    (Some(6), Some(24), Some(48_000))
  );
  let speakers: Vec<_> = audio
    .channel_layout
    .unwrap()
    .channels()
    .iter()
    .map(|position| position.speaker().cloned())
    .collect();
  assert_eq!(
    speakers,
    [
      Some(Speaker::FrontLeft),
      Some(Speaker::FrontRight),
      Some(Speaker::FrontCenter),
      Some(Speaker::LowFrequency),
      Some(Speaker::SideLeft),
      Some(Speaker::SideRight)
    ]
  );
  assert_eq!(
    (flac.channel_mask(), flac.minimum_frame_size()),
    (Some(0x060f), Some(0))
  );
  assert_eq!(flac.md5_checksum(), Some(&[0; 16][..]));
}

#[test]
fn the_box_of_version_0_keeps_its_version_and_flags_and_another_version_is_not_read() {
  let (outcome, audio, findings, flac) = read(FIXTURES[1].1, &seed_bytes(FIXTURES[1].0));
  assert_eq!((outcome, findings), (Outcome::Parsed(()), Vec::new()));
  assert_eq!(
    (flac.configuration_version(), flac.configuration_flags()),
    (Some(0), Some(0))
  );
  assert_eq!(
    (audio.channel_count, audio.bit_depth, audio.sample_count),
    (Some(2), Some(16), Some(1))
  );
  assert_eq!(flac.total_interchannel_samples(), Some(1));
  let (outcome, audio, findings, flac) = read(FIXTURES[2].1, &seed_bytes(FIXTURES[2].0));
  assert_eq!(outcome, Outcome::UnsupportedVersion);
  assert_eq!(
    (audio, findings),
    (
      AudioHeader::default(),
      vec![CodecFinding::ConfigurationVersionUnsupported]
    )
  );
  assert_eq!(
    (
      flac.configuration_version(),
      flac.configuration_flags(),
      flac.sample_rate()
    ),
    (Some(1), None, None)
  );
}

#[test]
fn the_forbidden_values_are_kept_in_the_details_and_their_fields_withheld() {
  let (outcome, audio, findings, flac) = read(FIXTURES[3].1, &seed_bytes(FIXTURES[3].0));
  assert_eq!(outcome, Outcome::Parsed(()));
  assert_eq!(
    findings,
    [
      CodecFinding::Flac(FlacFinding::BlockSizeForbidden),
      CodecFinding::Flac(FlacFinding::BitsPerSampleForbidden)
    ]
  );
  assert_eq!(
    (audio.bit_depth, audio.channel_count, audio.sample_count),
    (None, Some(1), None)
  );
  assert_eq!(audio.sample_rate, Rational::new(8_000, 1));
  assert_eq!(
    (flac.minimum_block_size(), flac.bits_per_sample_minus_one()),
    (Some(8), Some(2))
  );
  let (_, audio, _, _) = read(FIXTURES[4].1, &seed_bytes(FIXTURES[4].0));
  assert_eq!(audio.bit_depth, Some(16));
}
