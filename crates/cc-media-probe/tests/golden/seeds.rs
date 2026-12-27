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

//! The seed check (plan section 9.5, `docs/design/test-kit.md` section 6.4), which is also the corpus tool: every
//! seed of every fixture, in its target's input encoding, reaches the parser that it was written for and gives the
//! outcome that its fixture records. Each fixture with a target is also a seed of the full public probe, which
//! probes bytes in memory, so its outcome is that of the bytes adapter in the default case's expectation:
//! `expected`, or the `bytes` member of `outcomes` where the default case's adapters keep their own; `report`, or the
//! error record's kind. So a whole fixture never names `probe` as its target, while a region may. The check reads
//! those expectations only after the golden pass has run in the same process, so that with
//! `CC_MEDIA_PROBE_WRITE_EXPECTATIONS` set it reads what that pass wrote. Every seed is within the fuzz run's input
//! length whatever its target, before a target that a fixture names ahead of the library is let through on the list
//! of later targets. Every target has seeds, and every seed's corpus file has a name that a file system holds, in
//! every run, as the review of plan Phase 3, task 20, asked, which found three targets without a seed and a fixture's
//! name that only writing the corpus refused. No seed records `mismatch`, nor reaches it whatever it records, since
//! the fuzz binary fails on it, as the second review of task 20 asked, which read a fixture's `outcome=mismatch`
//! admitted to the corpus. With `CC_MEDIA_PROBE_WRITE_CORPUS` set, the check then writes every seed into
//! `fuzz/corpus/<target>/`, so the corpus holds only seeds that passed it (plan Phase 3, task 20).

use cc_media_probe::fuzzing_entry_points::{MAXIMUM_INPUT_LENGTH, Reached, Target, encode, run};
use cc_media_probe_testkit::fixture::{Fixture, expectation_path, names};
use cc_media_probe_testkit::syntax::parse;
use serde_json::Value;

use crate::common::conditions::{Outcomes, conditions};
use crate::common::corpus::{self, Checked, fuzz_workspace};
use crate::common::expectation::stored;
use crate::expectations::checked_expectations;

/// The targets that a fixture may name before the library has them, each with the phase that adds it
/// (`docs/design/test-kit.md` section 6.1).
const LATER_TARGETS: [(&str, &str); 1] = [("flac", "Phase 9")];

/// The outcome of the full public probe, which probes bytes in memory, that the default case's expectation of
/// `fixture` records: its `expected`, or the `bytes` member of its `outcomes` where its adapters keep their own, as
/// the fifth review of the G3.2 proposal asked, which found a reader stopped by the default read limit beside bytes
/// in memory that completed.
fn probe_outcome(fixture: &Fixture) -> String {
  bytes_outcome(fixture, |part| stored(&expectation_path(&fixture.name, None, part)))
}

/// The outcome of the bytes adapter in the default case of `fixture`, whose expectation `part` `stored` gives.
fn bytes_outcome(fixture: &Fixture, stored: impl Fn(&str) -> Value) -> String {
  let default = conditions(None, &fixture.header.default_conditions)
    .unwrap_or_else(|refused| panic!("{}: {refused}", fixture.name));
  let expected = match default.outcomes {
    Outcomes::Shared => stored("expected"),
    Outcomes::PerAdapter => stored("outcomes")["bytes"].clone(),
  };
  expected
    .get("kind")
    .and_then(Value::as_str)
    .unwrap_or("report")
    .to_owned()
}

/// The outcome of a target whose code and model disagree, which the fuzz binary reports as a crash.
const MISMATCH: &str = "mismatch";

/// What `input` of the seed `name` reaches through `target`'s entry point, which is never a mismatch, whatever
/// outcome the fixture records: the fuzz binary fails on it (`fuzz/src/check.rs`).
fn reached_without_mismatch(target: Target, input: &[u8], name: &str) -> Reached {
  let reached = run(target, input);
  assert!(
    !reached.is_mismatch(),
    "{name}: the target's code and its model disagree, which the fuzz binary reports as a crash, whatever outcome \
     the fixture records"
  );
  reached
}

/// Every seed of every fixture, checked, once the golden pass has compared or written the expectations.
fn checked_seeds() -> Vec<Checked> {
  checked_expectations();
  names()
    .unwrap()
    .iter()
    .flat_map(|name| checked_seeds_of(&Fixture::load(name).unwrap()))
    .collect()
}

/// Every seed of `fixture`, checked: its own, then the whole fixture's of the `probe` target.
fn checked_seeds_of(fixture: &Fixture) -> Vec<Checked> {
  let name = &fixture.name;
  if let Some(route) = &fixture.header.route {
    assert_ne!(
      route.target,
      Target::Probe.name(),
      "{name}: the whole fixture is a seed of `probe` already; route a region to it, or name its format's target"
    );
  }
  let mut checked = Vec::new();
  for seed in fixture.seeds() {
    let route = seed.route;
    assert!(
      seed.bytes.len() <= MAXIMUM_INPUT_LENGTH,
      "{}: {} bytes, beyond the fuzz run's input length of {MAXIMUM_INPUT_LENGTH} for any target",
      seed.name,
      seed.bytes.len()
    );
    assert_ne!(
      route.outcome, MISMATCH,
      "{}: a seed never records a mismatch, on which the fuzz binary fails",
      seed.name
    );
    let Some(target) = Target::from_name(&route.target) else {
      assert!(
        LATER_TARGETS.iter().any(|(later, _)| *later == route.target),
        "{}: no target {}, and it is not on the list of later targets",
        seed.name,
        route.target
      );
      continue;
    };
    let input = encode(
      target,
      route.representation.as_deref(),
      &route.context,
      seed.file_name,
      seed.bytes,
    )
    .unwrap_or_else(|error| panic!("{}: {error:?}", seed.name));
    let reached = reached_without_mismatch(target, &input, &seed.name);
    assert_eq!(
      (reached.parser(), reached.outcome()),
      (Some(target.parser()), route.outcome.as_str()),
      "{}",
      seed.name
    );
    checked.push(Checked {
      target: target.name(),
      name: seed.name,
      input,
    });
  }
  if fixture.header.route.is_some() {
    let input = encode(Target::Probe, None, &[], fixture.file_name(), &fixture.body.bytes)
      .unwrap_or_else(|error| panic!("{name}: {error:?}"));
    let reached = reached_without_mismatch(Target::Probe, &input, name);
    assert_eq!(
      (reached.parser(), reached.outcome()),
      (Some(Target::Probe.parser()), probe_outcome(fixture).as_str()),
      "{name}: the public probe"
    );
    checked.push(Checked {
      target: Target::Probe.name(),
      name: name.clone(),
      input,
    });
  }
  checked
}

/// The fixture `name` of `text`, which no file holds.
fn fixture_of(name: &str, text: &str) -> Fixture {
  let parsed = parse(text).unwrap();
  Fixture {
    name: name.to_owned(),
    header: parsed.header,
    body: parsed.body,
  }
}

/// Every seed reaches its parser with the outcome that its fixture records, each target has seeds, and each seed's
/// corpus file has a name that a file system holds; with `CC_MEDIA_PROBE_WRITE_CORPUS` set, the corpus is then
/// written.
#[test]
fn every_seed_reaches_its_parser_with_the_outcome_that_its_fixture_records() {
  let checked = checked_seeds();
  for target in Target::all() {
    assert!(
      checked.iter().any(|seed| seed.target == target.name()),
      "{}: no fixture seeds it",
      target.name()
    );
  }
  for (target, name) in [
    ("toy", "toy/setup-and-parameters"),
    ("toy", "toy/header-across-packets"),
    ("toy_codec", "toy/setup-and-parameters#1"),
    ("flac_codec", "flac/decoding-example-1#1"),
    ("flac_codec", "flac/configuration-box"),
    ("flac_codec", "flac/configuration-box-version-1"),
    ("probe", "toy/setup-and-parameters"),
    ("probe", "flac/decoding-example-1"),
    ("detection", "matroska/signature"),
    ("detection", "mpeg-audio/after-id3v2-tag"),
    ("readers", "flac/decoding-example-1#2"),
    ("readers", "h264/signature#1"),
    ("readers", "toy/compressed-packets#1"),
    ("readers", "ogg/signature#1"),
    ("readers", "asf/signature#2"),
    ("values", "asf/signature#1"),
    ("values", "mp4/signature#1"),
    ("values", "toy/undecoded-title#1"),
    ("values", "toy/undecoded-title#2"),
    ("id3v2_skip", "mpeg-audio/after-id3v2-tag#1"),
    ("ebml", "matroska/signature#1"),
    ("ebml", "matroska/element-tree#1"),
  ] {
    assert!(
      checked.iter().any(|seed| seed.target == target && seed.name == name),
      "{target}: {name}"
    );
  }
  let corpus = fuzz_workspace().join("corpus");
  assert_eq!(corpus::planned(&corpus, &checked).len(), checked.len());
  if corpus::writing() {
    corpus::write(&corpus, &checked);
  }
}

#[test]
fn the_probe_targets_outcome_is_the_bytes_adapters_in_the_default_case() {
  let text =
    |default: &str| format!("description: a\nsource: b\ntarget: toy\noutcome: report\n{default}---\n## a\n00 # f\n");
  let parts = |part: &str| match part {
    "expected" => serde_json::json!({ "kind": "unknown_format" }),
    "outcomes" => serde_json::json!({ "bytes": { "format": "toy" }, "reader": { "kind": "format_not_determined" } }),
    other => panic!("{other}: no such part"),
  };
  let shared = fixture_of("test/shared", &text(""));
  assert_eq!(bytes_outcome(&shared, parts), "unknown_format");
  let each = fixture_of("test/each", &text("default: outcomes=per_adapter\n"));
  assert_eq!(bytes_outcome(&each, parts), "report");
}

#[test]
fn a_region_may_route_to_the_probe_target_with_its_own_outcome() {
  let fixture = fixture_of(
    "test/region-probe",
    "description: a\nsource: b\ntarget: none\n---\n## a\n\"ab\" # f\n@seed target=probe outcome=format_not_determined\n00 # f\n@end\n",
  );
  let checked = checked_seeds_of(&fixture);
  assert_eq!(checked.len(), 1);
  assert_eq!(
    (checked[0].target, checked[0].name.as_str()),
    ("probe", "test/region-probe#1")
  );
  assert_eq!(checked[0].input, b"\x0cregion-probe\x00");
}

#[test]
#[should_panic(expected = "beyond the fuzz run's input length")]
fn a_seed_beyond_the_input_length_fails_before_its_target_is_deferred() {
  let fixture = fixture_of(
    "test/large-region",
    "description: a\nsource: b\ntarget: none\n---\n## a\n@seed target=flac outcome=report\n00 * 1048577 # f\n@end\n",
  );
  let _checked = checked_seeds_of(&fixture);
}

#[test]
#[should_panic(expected = "the whole fixture is a seed of `probe` already")]
fn a_whole_fixture_routed_to_the_probe_target_is_refused() {
  let fixture = fixture_of(
    "test/whole-probe",
    "description: a\nsource: b\ntarget: probe\noutcome: unknown_format\n---\n## a\n00 # f\n",
  );
  let _checked = checked_seeds_of(&fixture);
}

#[test]
#[should_panic(expected = "no target toy_codex, and it is not on the list of later targets")]
fn a_misspelled_target_fails_the_check() {
  let fixture = fixture_of(
    "test/misspelled",
    "description: a\nsource: b\ntarget: none\n---\n## a\n@seed target=toy_codex outcome=parsed\n00 # f\n@end\n",
  );
  let _checked = checked_seeds_of(&fixture);
}

#[test]
#[should_panic(expected = "test/elsewhere#1")]
fn a_seed_that_reaches_another_outcome_fails_the_check() {
  let fixture = fixture_of(
    "test/elsewhere",
    "description: a\nsource: b\ntarget: none\n---\n## a\n@seed target=detection outcome=identified\n\"Hello\" # f\n@end\n",
  );
  let _checked = checked_seeds_of(&fixture);
}

#[test]
#[should_panic(expected = "test/recorded-mismatch#1: a seed never records a mismatch")]
fn a_seed_that_records_a_mismatch_fails_the_check() {
  let fixture = fixture_of(
    "test/recorded-mismatch",
    "description: a\nsource: b\ntarget: none\n---\n## a\n@seed target=values representation=four_character_code outcome=mismatch\n\"isom\" # f\n@end\n",
  );
  let _checked = checked_seeds_of(&fixture);
}

#[test]
#[should_panic(expected = "test/empty-script#1: IncompleteScript(0)")]
fn a_reader_seed_without_a_read_fails_the_check() {
  let fixture = fixture_of(
    "test/empty-script",
    "description: a\nsource: b\ntarget: none\n---\n## a\n@seed target=readers representation=bytes outcome=read\n\"ab\" # f\n@end\n",
  );
  let _checked = checked_seeds_of(&fixture);
}

#[test]
#[should_panic(expected = "test/take-nothing#1: NothingRead")]
fn a_reader_seed_whose_reads_take_no_byte_fails_the_check() {
  let fixture = fixture_of(
    "test/take-nothing",
    "description: a\nsource: b\ntarget: none\n---\n## a\n@seed target=readers representation=bytes context=1400 outcome=read\n\"ab\" # f\n@end\n",
  );
  let _checked = checked_seeds_of(&fixture);
}

#[test]
#[should_panic(expected = "test/fake-code#1: UnacceptedContext([70, 65, 75, 69])")]
fn a_value_seed_whose_context_holds_the_value_fails_the_check() {
  let fixture = fixture_of(
    "test/fake-code",
    "description: a\nsource: b\ntarget: none\n---\n## a\n@seed target=values representation=four_character_code context=46414b45 outcome=converted\n\"x\" # f\n@end\n",
  );
  let _checked = checked_seeds_of(&fixture);
}

#[test]
fn a_seed_of_a_later_target_is_passed_over() {
  let fixture = fixture_of(
    "test/later",
    "description: a\nsource: b\ntarget: none\n---\n## a\n@seed target=flac outcome=report\n00 # f\n@end\n",
  );
  assert!(checked_seeds_of(&fixture).is_empty());
}

#[test]
fn each_target_has_a_binary_in_the_fuzz_workspace() {
  let workspace = fuzz_workspace();
  let manifest = std::fs::read_to_string(workspace.join("Cargo.toml")).unwrap();
  let lines: Vec<&str> = manifest.lines().map(str::trim).collect();
  let binaries = lines.iter().filter(|line| **line == "[[bin]]").count();
  assert_eq!(binaries, Target::all().len());
  for target in Target::all() {
    let name = target.name();
    let named = format!("name = \"{name}\"");
    let path = format!("path = \"targets/{name}/main.rs\"");
    let at = lines
      .iter()
      .position(|line| *line == named)
      .unwrap_or_else(|| panic!("{name}"));
    assert_eq!(lines.get(at + 1), Some(&path.as_str()), "{name}");
    assert!(workspace.join("targets").join(name).join("main.rs").is_file(), "{name}");
  }
}
