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

//! The entries and the usages of these tests.

use serde_json::{Value, json};

use crate::model::Usage;
use crate::source::SourceEntry;

/// The entry of the companion `identifier` of that outcome.
pub(super) fn entry(identifier: usize, outcome: &str) -> SourceEntry {
  let limited = |limit: &str| {
    (
      "limit_reached",
      Some(json!({ "kind": "companion_limited", "limit": limit })),
    )
  };
  let (written, reason) = match outcome {
    "not_found" => (outcome, Some(json!({ "kind": "companion_not_found" }))),
    "token" => limited("working_memory"),
    "bytes_read" | "future_limit" => limited(outcome),
    _ => (outcome.split('_').next().unwrap(), None),
  };
  let mut entry = json!({
    "identifier": identifier.to_string(),
    "role": "subtitle_index",
    "outcome": written,
    "attempted_identity": { "identifier": "movie", "requested_name": "movie.idx" },
  });
  if let Some(reason) = reason {
    entry["reason"] = reason;
  }
  for (ending, bytes) in [("_empty", 0), ("_full", 1)] {
    if outcome.ends_with(ending) {
      entry["bytes_read"] = json!(bytes);
    }
  }
  serde_json::from_value(entry).unwrap()
}

/// A usage of that many requests, sources opened and bytes.
pub(super) fn usage(requests: usize, opened: usize, bytes: usize) -> Usage {
  let mut usage: Value = serde_json::to_value(Usage::unused()).unwrap();
  usage["companion_requests"] = json!(requests);
  usage["sources_opened"] = json!(opened);
  usage["bytes_read"] = json!(bytes);
  serde_json::from_value(usage).unwrap()
}

/// Every way in which as many flags can stand.
pub(super) fn every(count: usize) -> impl Iterator<Item = Vec<bool>> {
  (0..1_u32 << count).map(move |number| (0..count).map(|place| number >> place & 1 == 1).collect())
}

/// A companion of a table with aliases: its outcome, how many bytes its entry says that it gave, and the place of the
/// one that it was opened as again.
#[derive(Clone, Copy, Debug)]
pub(super) struct Again {
  pub(super) outcome: &'static str,
  pub(super) bytes: Option<u64>,
  pub(super) alias_of: Option<usize>,
}

impl Again {
  pub(super) const fn of(outcome: &'static str, bytes: Option<u64>, alias_of: Option<usize>) -> Again {
    Again {
      outcome,
      bytes,
      alias_of,
    }
  }

  /// Its entry as that of the request `identifier`.
  pub(super) fn entry(self, identifier: usize) -> SourceEntry {
    let mut own = serde_json::to_value(entry(identifier, self.outcome)).unwrap();
    if let Some(bytes) = self.bytes {
      own["bytes_read"] = json!(bytes);
    }
    if let Some(first) = self.alias_of {
      own["alias_of"] = json!(first.saturating_add(1).to_string());
    }
    serde_json::from_value(own).unwrap()
  }

  /// Whether an alias of this version, which was read through the other one alone.
  pub(super) fn is_read_through(self) -> bool {
    self.alias_of.is_some() && self.outcome == "opened"
  }
}
