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

//! What the reading makes of the command lines of `docs/design/cli.md` sections 2 and 3, the cases of the spike
//! `spikes/cli-arguments/` that the binary's snapshots do not run, which this module took over when task 21 of plan
//! Phase 3 deleted the spike.

use std::ffi::OsString;

use super::{Invocation, Settings, parse};

/// The command line of `list`.
fn arguments(list: &[&str]) -> Vec<OsString> {
  list.iter().map(OsString::from).collect()
}

/// A run of `inputs` without `--detect` and `--strict`.
fn run(json: bool, inputs: &[&str]) -> Invocation {
  Invocation::Run {
    settings: Settings {
      json,
      detect: false,
      strict: false,
    },
    inputs: arguments(inputs),
  }
}

/// A usage error of `message`.
fn usage_error(json: bool, message: &str) -> Invocation {
  Invocation::UsageError {
    json,
    message: message.to_owned(),
  }
}

/// Asserts what each command line of `cases` asks for.
fn check(cases: &[(&[&str], Invocation)]) {
  for (case, expected) in cases {
    assert_eq!(&parse(&arguments(case)), expected, "{case:?}");
  }
}

#[test]
fn standard_input_is_an_input_once_before_and_after_the_separator() {
  check(&[
    (&["-"], run(false, &["-"])),
    (&["--", "-"], run(false, &["-"])),
    (&["-", "-"], usage_error(false, "standard input (-) was named twice")),
    (
      &["-", "--", "-"],
      usage_error(false, "standard input (-) was named twice"),
    ),
  ]);
}

#[test]
fn json_mode_is_the_exact_argument_before_the_separator() {
  check(&[
    (&["--json", "--json", "movie.mkv"], run(true, &["movie.mkv"])),
    (&["movie.mkv", "--json"], run(true, &["movie.mkv"])),
    (&["--", "--json"], run(false, &["--json"])),
    (&["--json", "--", "--bogus"], run(true, &["--bogus"])),
    (&["--json", "--jsno"], usage_error(true, "unknown option: --jsno")),
    (&["--jsno", "movie.mkv"], usage_error(false, "unknown option: --jsno")),
    (&["--JSON", "movie.mkv"], usage_error(false, "unknown option: --JSON")),
    (&["---json", "movie.mkv"], usage_error(false, "unknown option: ---json")),
    (
      &["--json=yes", "movie.mkv"],
      usage_error(false, "--json takes no value"),
    ),
    (&["--json=", "movie.mkv"], usage_error(false, "--json takes no value")),
  ]);
}

#[test]
fn long_options_are_never_abbreviated_and_there_are_no_short_options() {
  check(&[
    (&["--js", "movie.mkv"], usage_error(false, "unknown option: --js")),
    (&["-h"], usage_error(false, "unknown option: -h")),
    (&["-json", "movie.mkv"], usage_error(false, "unknown option: -j")),
    (
      &["--detect=1", "movie.mkv"],
      usage_error(false, "--detect takes no value"),
    ),
  ]);
}

#[test]
fn the_first_unknown_option_from_the_left_is_reported() {
  check(&[(
    &["--strict", "--bogus", "--jsno"],
    usage_error(false, "unknown option: --bogus"),
  )]);
}

#[test]
fn help_wins_over_everything_and_the_version_over_a_missing_input() {
  check(&[
    (&["--bogus", "--help"], Invocation::Help),
    (&["--json", "--help", "-", "-"], Invocation::Help),
    (&["--", "--help"], run(false, &["--help"])),
    (&["--help=1"], usage_error(false, "--help takes no value")),
    (&["--version"], Invocation::Version { json: false }),
    (
      &["--json", "--version", "movie.mkv"],
      Invocation::Version { json: true },
    ),
    (
      &["--version", "-", "-"],
      usage_error(false, "standard input (-) was named twice"),
    ),
    (&["--version", "--bogus"], usage_error(false, "unknown option: --bogus")),
  ]);
}

#[test]
fn an_input_is_required_and_any_text_is_an_input() {
  let both = Invocation::Run {
    settings: Settings {
      json: false,
      detect: true,
      strict: true,
    },
    inputs: arguments(&["a", "b"]),
  };
  check(&[
    (&[], usage_error(false, "no input was named")),
    (&["--json"], usage_error(true, "no input was named")),
    (&[""], run(false, &[""])),
    (&["--detect", "--strict", "a", "b"], both),
  ]);
}

#[test]
fn an_unknown_option_with_a_value_is_named_as_written() {
  for json in [false, true] {
    let with_mode = |list: &[&'static str]| {
      let mut all = if json { vec!["--json"] } else { Vec::new() };
      all.extend_from_slice(list);
      all
    };
    check(&[
      (
        &with_mode(&["--bogus=value", "movie.mkv"]),
        usage_error(json, "unknown option: --bogus=value"),
      ),
      (
        &with_mode(&["--=x", "movie.mkv"]),
        usage_error(json, "unknown option: --=x"),
      ),
      (
        &with_mode(&["--bogus=", "movie.mkv"]),
        usage_error(json, "unknown option: --bogus="),
      ),
    ]);
  }
}

#[test]
fn a_message_holds_the_argument_decoded_and_unescaped() {
  for json in [false, true] {
    let mut list = if json { vec!["--json"] } else { Vec::new() };
    list.extend_from_slice(&["--bo\ngus", "movie.mkv"]);
    check(&[(&list, usage_error(json, "unknown option: --bo\ngus"))]);
  }
}

/// An input, an option and a group of short letters whose first letter is not valid Unicode, as the platform holds
/// them: the byte 0xff on Unix.
#[cfg(unix)]
fn not_unicode() -> (OsString, OsString, OsString) {
  use std::os::unix::ffi::OsStringExt;
  (
    OsString::from_vec(b"m\xff.mkv".to_vec()),
    OsString::from_vec(b"--\xff".to_vec()),
    OsString::from_vec(b"-\xffa".to_vec()),
  )
}

/// An input, an option and a group of short letters whose first letter is not valid Unicode, as the platform holds
/// them: an unpaired surrogate on Windows.
#[cfg(windows)]
fn not_unicode() -> (OsString, OsString, OsString) {
  use std::os::windows::ffi::OsStringExt;
  (
    OsString::from_wide(&[0x6d, 0xd800, 0x2e, 0x6d, 0x6b, 0x76]),
    OsString::from_wide(&[0x2d, 0x2d, 0xd800]),
    OsString::from_wide(&[0x2d, 0xd800, 0x61]),
  )
}

#[test]
fn a_group_of_short_letters_is_named_by_its_first_letter_once_decoded() {
  // The parser names the rest of a group from its first letter that is not valid Unicode, decoded, and a letter
  // that is valid alone. Both spellings decode to the same argument, so both name its first letter.
  let (_, _, group) = not_unicode();
  for json in [false, true] {
    for spelling in [group.clone(), OsString::from("-\u{fffd}a")] {
      let mut command_line = if json {
        vec![OsString::from("--json")]
      } else {
        Vec::new()
      };
      command_line.extend([spelling, OsString::from("movie.mkv")]);
      assert_eq!(
        parse(&command_line),
        usage_error(json, "unknown option: -\u{fffd}"),
        "{command_line:?}"
      );
    }
  }
}

#[test]
fn an_argument_that_is_not_unicode_is_kept_or_named_lossily() {
  let (input, option, _) = not_unicode();
  let expected = Invocation::Run {
    settings: Settings {
      json: false,
      detect: false,
      strict: false,
    },
    inputs: vec![input.clone()],
  };
  assert_eq!(parse(&[input]), expected);
  assert_eq!(
    parse(&[option, OsString::from("a")]),
    usage_error(false, "unknown option: --\u{fffd}")
  );
}
