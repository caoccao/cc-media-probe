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

//! The entry points of the targets of detection and of the full public probe (`docs/design/test-kit.md` section
//! 6.3), which run the public API as a caller does, with the prober of a fixture's default case, so that the seed
//! check and a fuzz run give the same bytes the same outcome as the golden tests' default case. Plan Phase 3, task
//! 20, adds them.

use super::constants::REPORT;
use super::encoding::decode_named;
use super::prober::prober;
use super::reached::{Parser, Reached};
use crate::{Error, Prober};

/// Detection's entry point: the input is a file-name hint and the bytes. Its outcome is detection's outcome by its
/// serialized name, such as `identified` or `hint_only`, or the error's kind, such as `source_failed`.
#[must_use]
pub fn detection(input: &[u8]) -> Reached {
  named(input, Parser::Detection, |prober, bytes| {
    prober
      .detect_bytes(bytes)
      .map(|detection| detection.outcome().as_str().to_owned())
  })
}

/// The full public probe's entry point: the input is a file-name hint and the bytes. Its outcome is `report`, or the
/// error's kind, such as `unknown_format`, as the golden tests' default case records the bytes adapter's.
#[must_use]
pub fn probe(input: &[u8]) -> Reached {
  named(input, Parser::PublicProbe, |prober, bytes| {
    prober.probe_bytes(bytes).map(|_| REPORT.to_owned())
  })
}

/// Decodes the hint and the bytes of `input` and gives them to `call` with the prober of the default case: `parser`
/// reached with the outcome that `call` names, or with the error's kind, or none for an input whose hint the
/// encoding rejects.
fn named(input: &[u8], parser: Parser, call: impl FnOnce(&Prober, &[u8]) -> Result<String, Error>) -> Reached {
  let Some((hint, bytes)) = decode_named(input) else {
    return Reached::malformed_input();
  };
  let outcome = call(&prober(hint), bytes).unwrap_or_else(|error| error.kind().as_str().to_owned());
  Reached::named(parser, outcome)
}

#[cfg(test)]
mod tests {
  use super::{detection, probe};
  use crate::fuzzing_entry_points::Parser;

  #[test]
  fn detection_names_its_outcome_and_takes_the_hint() {
    let unknown = detection(b"\x00Hello, world.\n");
    assert_eq!(
      (unknown.parser(), unknown.outcome()),
      (Some(Parser::Detection), "unknown")
    );
    assert_eq!(detection(b"\x09movie.mkvHello, world.\n").outcome(), "hint_only");
    assert_eq!(detection(b"\x00CCToy\0\x01").outcome(), "insufficient_data");
    assert_eq!(detection(b"\x09movie").parser(), None);
  }

  #[test]
  fn the_probe_names_a_report_or_the_errors_kind() {
    let unknown = probe(b"\x00Hello, world.\n");
    assert_eq!(
      (unknown.parser(), unknown.outcome()),
      (Some(Parser::PublicProbe), "unknown_format")
    );
    let toy = probe(b"\x00CCToy\0\x01\0\0\0\0\x0cTITL\0");
    assert_eq!(toy.outcome(), "no_stream_inventory");
    assert_eq!(probe(b"").parser(), None);
  }
}
