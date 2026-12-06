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

//! The entry points of the toy container's and the toy codec's targets (`docs/design/test-kit.md` section 6.3), each
//! of which decodes its target's input encoding and runs a private walker or parser over bytes in memory, under the
//! default limits.

use super::constants::{
  INSUFFICIENT_DATA, NO_STREAM_INVENTORY, PENDING, REPORT, SOURCE_FAILED, UNKNOWN, UNSUPPORTED_FORMAT,
};
use super::encoding::decode_codec;
use super::reached::{Parser, Reached};
use crate::input::{Memory, poll_once};
use crate::toy::{Continuation, Walk, parse, probe};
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
/// packet, of the length that the context states, or of a stream to its end, whose context states 0.
#[must_use]
pub fn toy_codec(input: &[u8]) -> Reached {
  let Some((codec_input, context, payload)) = decode_codec(input) else {
    return Reached::malformed_input();
  };
  let result = parse(codec_input, context, payload, Continuation::default(), true);
  Reached::at(Parser::ToyCodec, result.outcome.name(), Vec::new())
}

#[cfg(test)]
mod tests {
  use cc_media_probe_testkit::fixture::{Fixture, names};
  use cc_media_probe_testkit::syntax::Route;

  use super::{toy, toy_codec};
  use crate::completeness::HeaderState;
  use crate::fuzzing_entry_points::constants::TOY_CODEC_CONTEXT_LENGTH;
  use crate::fuzzing_entry_points::{Parser, Reached};

  /// The two samples of `docs/design/toy-format.md`, each a file of one stream of the toy codec.
  const SAMPLES: [&str; 2] = ["toy/header-across-packets", "toy/setup-and-parameters"];

  /// The targets besides this module's that a whole fixture's route may name, which the seed check of plan Phase 3,
  /// task 20, runs (`docs/design/test-kit.md` section 6.1). Never `probe`: every fixture is already its seed.
  const WHOLE_SEED_CHECK_TARGETS: [&str; 1] = ["detection"];

  /// The targets besides this module's that a region's route may name, which the seed check runs.
  const REGION_SEED_CHECK_TARGETS: [&str; 2] = ["probe", "detection"];

  /// The later targets of `docs/design/test-kit.md` section 6.1, each with the phase that adds it, which no entry
  /// point runs yet. Task 20's seed check takes these lists over.
  const LATER_TARGETS: [(&str, u8); 2] = [("flac", 9), ("flac_codec", 4)];

  /// The toy fixtures whose whole file reaches another outcome in a build without the `zlib` feature than the one
  /// that its route records under every feature of the library, as the expectations are (`docs/design/test-kit.md`
  /// section 4.3), with that outcome: a file whose first element holds compressed declarations keeps its stream
  /// inventory there, which its toy probe's own tests assert by hand (`src/toy/tests/without_zlib.rs`).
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

  /// Whether `route`, a whole fixture's where `whole` says so, names a target that this module does not have and
  /// may pass over: one that the seed check runs in that scope, or a later target. A misspelled target is neither.
  fn passed_over(route: &Route, whole: bool) -> bool {
    let target = route.target.as_str();
    let seed_check: &[&str] = if whole {
      &WHOLE_SEED_CHECK_TARGETS
    } else {
      &REGION_SEED_CHECK_TARGETS
    };
    seed_check.contains(&target) || LATER_TARGETS.iter().any(|(later, _)| *later == target)
  }

  /// Whether the members of `route` are those of its target, for the targets that this module has: none beside
  /// the toy container, and a representation with a context of exactly its five bytes beside the toy codec, so that
  /// no byte of a route's context is taken for the codec's input.
  fn fits_its_target(route: &Route) -> bool {
    match route.target.as_str() {
      "toy" => route.representation.is_none() && route.context.is_empty(),
      "toy_codec" => route.representation.is_some() && route.context.len() == TOY_CODEC_CONTEXT_LENGTH,
      _ => true,
    }
  }

  /// The code of a representation that a route names, as the codec's input encoding writes it.
  fn representation_code(name: &str) -> u8 {
    match name {
      "one_byte_lengths" => 0,
      "two_byte_lengths" => 1,
      other => panic!("no representation {other}"),
    }
  }

  /// What the entry point of `route`'s target reaches with `bytes`, for the targets that this module has, whose
  /// members the route must fit.
  fn reached_by(route: &Route, bytes: &[u8]) -> Option<Reached> {
    assert!(fits_its_target(route), "{route:?}");
    match route.target.as_str() {
      "toy" => Some(toy(bytes)),
      "toy_codec" => {
        let representation = representation_code(route.representation.as_deref().unwrap());
        Some(toy_codec(&[&[representation][..], &route.context, bytes].concat()))
      }
      _ => None,
    }
  }

  /// Each route reaches the outcome that it records, or, in a build without the `zlib` feature, the one of
  /// `WITHOUT_ZLIB`, each of which names a toy fixture whose own outcome differs.
  #[test]
  fn each_toy_fixture_reaches_each_of_its_routes_with_its_outcome() {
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
    for name in toy_fixtures {
      let fixture = Fixture::load(&name).unwrap();
      let whole = fixture
        .header
        .route
        .iter()
        .map(|route| (route, &fixture.body.bytes[..], true));
      let regions = fixture
        .body
        .regions
        .iter()
        .map(|region| (&region.route, &fixture.body.bytes[region.start..region.end], false));
      for (route, bytes, whole) in whole.chain(regions) {
        let Some(reached) = reached_by(route, bytes) else {
          assert!(passed_over(route, whole), "{name}: no target {} here", route.target);
          continue;
        };
        let parser = if route.target == "toy" {
          Parser::ToyContainer
        } else {
          Parser::ToyCodec
        };
        assert_eq!(reached.parser(), Some(parser), "{name}");
        assert_eq!(reached.outcome(), expected_outcome(&name, route, whole), "{name}");
      }
    }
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
      let reached = reached_by(route, &fixture.body.bytes).unwrap();
      assert_eq!(reached.outcome(), "report", "{name}");
      assert_eq!(reached.streams(), [HeaderState::Parsed], "{name}");
    }
  }

  #[test]
  fn checks_each_route_in_its_scope_and_by_the_members_of_its_target() {
    let route = |target: &str, representation: Option<&str>, context: &[u8]| Route {
      target: target.to_owned(),
      representation: representation.map(str::to_owned),
      context: context.to_vec(),
      outcome: "parsed".to_owned(),
    };
    let detection = route("detection", None, &[]);
    assert!(passed_over(&detection, true) && passed_over(&detection, false));
    let probe = route("probe", None, &[]);
    assert!(!passed_over(&probe, true) && passed_over(&probe, false));
    for later in ["flac", "flac_codec"] {
      assert!(passed_over(&route(later, None, &[]), true), "{later}");
      assert!(
        passed_over(&route(later, Some("metadata_blocks"), &[]), false),
        "{later}"
      );
    }
    assert!(!passed_over(&route("toy_codex", None, &[]), false));
    let context = [1, 0, 0, 0, 0];
    assert!(fits_its_target(&route("toy_codec", Some("one_byte_lengths"), &context)));
    assert!(!fits_its_target(&route(
      "toy_codec",
      Some("one_byte_lengths"),
      &[1, 0, 0, 0, 0, 0, 0]
    )));
    assert!(!fits_its_target(&route("toy_codec", None, &context)));
    assert!(fits_its_target(&route("toy", None, &[])));
    assert!(!fits_its_target(&route("toy", Some("one_byte_lengths"), &[])));
    assert!(!fits_its_target(&route("toy", None, &[0])));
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
      (Some(Parser::ToyCodec), "needs_more_bytes")
    );
    assert_eq!(stream.streams(), []);
  }
}
