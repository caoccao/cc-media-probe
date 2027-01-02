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

//! The entry points of the toy container's and the toy codec's targets (`docs/design/test-kit.md` section 6.3), each
//! of which decodes its target's input encoding and runs a private walker or parser over bytes in memory, under the
//! default limits.

use super::assembled::assembled_agrees;
use super::constants::{
  INSUFFICIENT_DATA, MISMATCH, NO_STREAM_INVENTORY, PENDING, REPORT, SOURCE_FAILED, UNKNOWN, UNSUPPORTED_FORMAT,
};
use super::encoding::decode_codec;
use super::reached::{Parser, Reached};
use crate::input::{Memory, poll_once};
use crate::toy::{Continuation, ToyCodec, Walk, parse, probe};
use crate::{ErrorKind, Prober};

/// The toy container's entry point: the input is a whole file, which detection must take for a toy file. Its
/// outcome is `report`, with each stream's header state; `no_stream_inventory` for a walk stopped before the
/// inventory; `feature_disabled`, in a build without the `zlib` feature, for a walk whose inventory compressed
/// declarations hold; or the outcome of the detection inventory for an input that is no toy file, which judges it. Bytes in memory never fail, so a source
/// failure has a name of its own only for completeness.
#[must_use]
pub fn toy(input: &[u8]) -> Reached {
  let prober = Prober::new();
  match poll_once(probe(&mut Memory::new(input), &prober, None, &mut Walk::new(&prober))) {
    Some(Ok(report)) => {
      let streams = report
        .streams()
        .iter()
        .map(|stream| stream.header_status().state().clone())
        .collect();
      Reached::at(Parser::ToyContainer, REPORT, streams)
    }
    Some(Err(error)) => match error.kind() {
      ErrorKind::NoStreamInventory => Reached::at(Parser::ToyContainer, NO_STREAM_INVENTORY, Vec::new()),
      #[cfg(not(feature = "zlib"))]
      ErrorKind::FeatureDisabled => Reached::at(Parser::ToyContainer, super::constants::FEATURE_DISABLED, Vec::new()),
      ErrorKind::UnknownFormat => Reached::rejected(UNKNOWN),
      ErrorKind::FormatNotDetermined => Reached::rejected(INSUFFICIENT_DATA),
      ErrorKind::UnsupportedFormat => Reached::rejected(UNSUPPORTED_FORMAT),
      _ => Reached::rejected(SOURCE_FAILED),
    },
    None => Reached::rejected(PENDING),
  }
}

/// The toy codec's entry point: the input is a representation's code, the context, and the bytes of one whole
/// packet, of the length that the context states, or of a stream to its end, whose context states 0. The parser
/// reads them in one call, whose outcome by name is the target's; the same bytes then go to the header assembler one
/// byte a delivery, under limits that no input reaches, and an assembler that ends otherwise than the one call
/// implies, a limit ending included, gives `mismatch` (`assembled.rs`), as the maintainer chose at the review of plan
/// Phase 3, task 20, and at its second review.
#[must_use]
pub fn toy_codec(input: &[u8]) -> Reached {
  let Some((codec_input, context, payload)) = decode_codec(input) else {
    return Reached::malformed_input();
  };
  let result = parse(codec_input, context, payload, Continuation::default(), true);
  let outcome = if assembled_agrees::<ToyCodec>(codec_input, context, payload, &result) {
    result.outcome.name()
  } else {
    MISMATCH
  };
  Reached::at(Parser::ToyCodec, outcome, Vec::new())
}

#[cfg(test)]
mod tests {
  use cc_media_probe_testkit::fixture::{Fixture, names};
  use cc_media_probe_testkit::syntax::Route;

  use super::{toy, toy_codec};
  use crate::completeness::HeaderState;
  use crate::fuzzing_entry_points::{Parser, Reached, Target, encode, run};

  /// The two samples of `docs/design/toy-format.md`, each a file of one stream of the toy codec.
  const SAMPLES: [&str; 2] = ["toy/header-across-packets", "toy/setup-and-parameters"];

  /// The toy fixtures whose whole file reaches another outcome in a build without the `zlib` feature than the one
  /// that its route records under every feature of the library, as the expectations are (`docs/design/test-kit.md`
  /// section 4.3), with that outcome: a file whose first element holds compressed declarations keeps its stream
  /// inventory there, which its toy probe's own tests assert by hand (`src/toy/tests/without_zlib.rs`). The seed
  /// check, in the golden tests' target, runs under every feature alone, so this test holds the other build.
  const WITHOUT_ZLIB: [(&str, &str); 1] = [("toy/compressed-inventory", "feature_disabled")];

  /// The outcome that `route` of the fixture `name`, of its whole file where `whole` says so, reaches in this build:
  /// the route's own, or the one of `WITHOUT_ZLIB` in a build without the `zlib` feature, so that every route is held
  /// to one outcome in each build, as the review of plan Phase 3, task 14, asked, which read the outcome
  /// `feature_disabled` accepted of any fixture without the feature.
  fn expected_outcome<'route>(name: &str, route: &'route Route, whole: bool) -> &'route str {
    let without = WITHOUT_ZLIB
      .iter()
      .find(|(fixture, _)| whole && *fixture == name)
      .map(|(_, outcome)| *outcome);
    match without {
      Some(outcome) if cfg!(not(feature = "zlib")) => outcome,
      _ => route.outcome.as_str(),
    }
  }

  /// Each seed of each toy fixture routed to the toy container or the toy codec, encoded for its target as the seed
  /// check encodes it, reaches the target's parser with the outcome that its route records, or, in a build without
  /// the `zlib` feature, the one of `WITHOUT_ZLIB`, each of which names a toy fixture whose own outcome differs. The
  /// seed check runs every other route.
  #[test]
  fn each_toy_fixture_reaches_each_of_its_toy_routes_with_its_outcome_in_each_build() {
    let toy_fixtures: Vec<String> = names()
      .unwrap()
      .into_iter()
      .filter(|name| name.starts_with("toy/"))
      .collect();
    for sample in SAMPLES {
      assert!(
        toy_fixtures.iter().any(|name| name == sample),
        "{sample}: {toy_fixtures:?}"
      );
    }
    for (name, outcome) in WITHOUT_ZLIB {
      let route = Fixture::load(name).unwrap().header.route.unwrap();
      assert_ne!(route.outcome, outcome, "{name}");
    }
    let mut reached_toy_targets = 0;
    for name in toy_fixtures {
      let fixture = Fixture::load(&name).unwrap();
      for seed in fixture.seeds() {
        let route = seed.route;
        let Some(target) =
          Target::from_name(&route.target).filter(|target| matches!(target, Target::Toy | Target::ToyCodec))
        else {
          continue;
        };
        let input = encode(
          target,
          route.representation.as_deref(),
          &route.context,
          seed.file_name,
          seed.bytes,
        )
        .unwrap();
        let reached = run(target, &input);
        assert!(
          !reached.is_mismatch(),
          "{}: the fuzz binary fails on a mismatch",
          seed.name
        );
        assert_eq!(reached.parser(), Some(target.parser()), "{}", seed.name);
        assert_eq!(
          reached.outcome(),
          expected_outcome(&name, route, seed.region.is_none()),
          "{}",
          seed.name
        );
        reached_toy_targets += 1;
      }
    }
    assert!(reached_toy_targets >= SAMPLES.len());
  }

  #[test]
  fn each_sample_routes_its_whole_file_to_the_walker_and_reaches_one_stream_whose_header_it_parses() {
    for name in SAMPLES {
      let fixture = Fixture::load(name).unwrap();
      let route = fixture.header.route.as_ref().unwrap();
      assert_eq!(
        (route.target.as_str(), route.outcome.as_str()),
        ("toy", "report"),
        "{name}"
      );
      let reached = toy(&fixture.body.bytes);
      assert_eq!(reached.outcome(), "report", "{name}");
      assert_eq!(reached.streams(), [HeaderState::Parsed], "{name}");
    }
  }

  #[test]
  fn an_input_that_is_no_toy_file_is_rejected_and_a_walk_stopped_before_its_inventory_says_so() {
    assert_eq!(toy(b"RIFF\0\0\0\0WAVE"), Reached::rejected("unknown"));
    assert_eq!(toy(b"CCToy\0\x01"), Reached::rejected("insufficient_data"));
    assert_eq!(toy(b"").parser(), None);
    let stopped = toy(b"CCToy\0\x01\0\0\0\0\x0cTITL\0");
    assert_eq!(
      (stopped.parser(), stopped.outcome()),
      (Some(Parser::ToyContainer), "no_stream_inventory")
    );
    assert_eq!(stopped.streams(), []);
  }

  #[test]
  fn the_codec_target_rejects_an_input_that_its_encoding_does_not_define() {
    let rejected = toy_codec(b"\x07\x00\x00\x00\x00\x00");
    assert_eq!((rejected.parser(), rejected.outcome()), (None, "rejected"));
    let stream = toy_codec(b"\x00\x01\x00\x00\x00\x00\x00\x02\x05\x05");
    assert_eq!(
      (stream.parser(), stream.outcome()),
      (Some(Parser::ToyCodec), "no_header_present")
    );
    assert_eq!(stream.streams(), []);
  }
}
