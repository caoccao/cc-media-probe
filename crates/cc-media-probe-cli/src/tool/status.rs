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

//! `Status`, the exit status that a result or a run requires (plan section 8.9; `docs/design/cli.md` section 6.3).

use cc_media_probe::document::{DocumentEntry, EntryOutcome};

use crate::constants::program::{FAILURE_STATUS, SUCCESS_STATUS, USAGE_STATUS};

/// The exit status that a result or a run requires, ordered by its number, so that the run's is the highest of its
/// results'.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Status(u8);

impl Status {
  /// 0: every result succeeded, or help or the version was written.
  pub(crate) const SUCCESS: Status = Status(SUCCESS_STATUS);
  /// 1: an input failed, a strict run met a partial result, or standard output could not be written.
  pub(crate) const FAILURE: Status = Status(FAILURE_STATUS);
  /// 2: a usage error, also when its document cannot be written.
  pub(crate) const USAGE: Status = Status(USAGE_STATUS);

  /// The status that `entry` requires: 0 for `ok`, 0 for `partial` or 1 under `--strict`, and 1 for `error`. An
  /// entry of the tool's own probe never has an outcome of a newer version; one would require 1.
  pub(crate) fn of(entry: &DocumentEntry, strict: bool) -> Status {
    match entry.outcome() {
      EntryOutcome::Ok => Status::SUCCESS,
      EntryOutcome::Partial if !strict => Status::SUCCESS,
      _ => Status::FAILURE,
    }
  }

  /// The process's exit status.
  pub(crate) fn code(self) -> u8 {
    self.0
  }
}
