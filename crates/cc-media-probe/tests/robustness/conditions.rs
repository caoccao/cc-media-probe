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

//! The conditions under which the sweeps probe a fixture: its default case, under the default limits with the
//! fixture's file name as the hint, and each of its cases (`docs/design/test-kit.md` section 2.3). A target reaches
//! only its own folder's modules without `#[path]`, which R31 forbids, so this one reads the words that it needs
//! itself rather than through the golden tests' reader (plan section 7.1):
//! - `limit.<limit>=<decimal>`, a limit by its serialized name;
//! - `pieces=<size>,<size>,…`, the readers' deliveries cut at these sizes from byte 0, the last repeating;
//! - `hint=<name>` in percent-encoded UTF-8, not empty, or `hint=none` for no hint;
//! - `lookup=off`, the only lookup before plan Phase 14, task 1, which adds the others and the companions' answers;
//! - `outcomes=shared|per_adapter`, which says how the golden tests compare adapters, and which the sweeps,
//!   comparing none, pass over.
//!
//! The default case is the probe target's, so the header's `default:` line takes only `outcomes`, which the sweeps
//! check as the golden tests do before they run the case: the review of plan Phase 3, task 19, found a default line
//! with a read limit run under the default limits. Any other word fails the sweep, so a condition that a later task
//! adds is never passed over unseen.

#![cfg(cc_media_probe_repository)]

use cc_media_probe::{Limit, Limits};
use cc_media_probe_testkit::fixture::Fixture;
use cc_media_probe_testkit::readers::Pieces;
use cc_media_probe_testkit::syntax::Condition;
use serde_json::Value;

/// The name that the sweeps give the default case.
const DEFAULT_CASE: &str = "default";
/// The message of a word that the sweeps do not read.
const UNREAD: &str = "the sweeps read no such condition; a later task that adds it reads it here too";
/// The message of a condition of the default case other than its outcomes.
const DEFAULT_OUTCOMES_ONLY: &str =
  "the default case is the probe target's, so its `default:` line takes only `outcomes`";

/// What one case asks of the probes.
pub struct Conditions {
  /// The case's name, `default` for the default case.
  pub case: String,
  /// The limits.
  pub limits: Limits,
  /// The pieces of the readers' deliveries, made once for the case, which its probes' readers share; none for reads
  /// that are not cut.
  pub pieces: Pieces,
  /// The file-name hint, or none.
  pub hint: Option<String>,
}

/// The conditions of `fixture`'s default case and of each of its cases, in the order of its header.
///
/// # Errors
///
/// Returns the word of a case that the sweeps do not read, or whose value does not fit its rule, or a word of the
/// `default:` line other than `outcomes`.
pub fn conditions(fixture: &Fixture) -> Result<Vec<Conditions>, String> {
  if let Some(word) = fixture.header.default_conditions.iter().find(|word| !outcomes(word)) {
    return Err(format!(
      "default: {}={}: {DEFAULT_OUTCOMES_ONLY}",
      word.name, word.value
    ));
  }
  let mut all = vec![Conditions::default_of(fixture)];
  for case in &fixture.header.cases {
    let mut conditions = Conditions {
      case: case.name.clone(),
      ..Conditions::default_of(fixture)
    };
    for word in &case.conditions {
      read(word, &mut conditions)
        .map_err(|message| format!("{}: {}={}: {message}", case.name, word.name, word.value))?;
    }
    all.push(conditions);
  }
  Ok(all)
}

impl Conditions {
  /// The default case's conditions of `fixture`.
  fn default_of(fixture: &Fixture) -> Conditions {
    Conditions {
      case: DEFAULT_CASE.to_owned(),
      limits: Limits::new(),
      pieces: Pieces::default(),
      hint: Some(fixture.file_name().to_owned()),
    }
  }
}

/// Applies `word` to `conditions`.
fn read(word: &Condition, conditions: &mut Conditions) -> Result<(), &'static str> {
  let (name, value) = (word.name.as_str(), word.value.as_str());
  if let Some(limit) = name.strip_prefix("limit.") {
    let value = value.parse::<u64>().map_err(|_| "not a decimal number")?;
    let limit = limit_named(limit).ok_or("no such limit")?;
    conditions.limits = conditions.limits.clone().with(&limit, value);
  } else if name == "pieces" {
    let sizes = value
      .split(',')
      .map(|size| size.parse::<usize>().ok().filter(|size| *size > 0))
      .collect::<Option<Vec<usize>>>()
      .ok_or("not sizes of at least 1")?;
    conditions.pieces = Pieces::new(&sizes);
  } else if name == "hint" {
    conditions.hint = if value == "none" {
      None
    } else {
      Some(
        percent_decoded(value)
          .filter(|hint| !hint.is_empty())
          .ok_or("not percent-encoded UTF-8 of a name")?,
      )
    };
  } else if !(matches!((name, value), ("lookup", "off")) || outcomes(word)) {
    return Err(UNREAD);
  }
  Ok(())
}

/// Whether `word` is the condition of the outcomes, with a value that it takes.
fn outcomes(word: &Condition) -> bool {
  word.name == "outcomes" && matches!(word.value.as_str(), "shared" | "per_adapter")
}

/// The limit of a serialized name, or `None` for a name that this version does not know.
fn limit_named(name: &str) -> Option<Limit> {
  match serde_json::from_value::<Limit>(Value::from(name)).ok()? {
    Limit::Unrecognized(_) => None,
    limit => Some(limit),
  }
}

/// The text of a percent-encoded value, or `None` for a `%` without two hexadecimal digits, or bytes that are not
/// UTF-8.
fn percent_decoded(value: &str) -> Option<String> {
  let mut bytes = Vec::new();
  let mut rest = value.as_bytes();
  while let Some((&byte, after)) = rest.split_first() {
    rest = after;
    if byte == b'%' {
      let (digits, after) = rest.split_at_checked(2)?;
      let digits = std::str::from_utf8(digits)
        .ok()
        .filter(|digits| digits.bytes().all(|digit| digit.is_ascii_hexdigit()))?;
      bytes.push(u8::from_str_radix(digits, 16).ok()?);
      rest = after;
    } else {
      bytes.push(byte);
    }
  }
  String::from_utf8(bytes).ok()
}
