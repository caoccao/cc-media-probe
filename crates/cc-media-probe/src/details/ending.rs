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

//! `Ending`, what ended a probe ahead of its stream inventory, as far as its error tells it (`api.md` section 10.1).

use crate::completeness::{LimitRecord, Reason, ReasonKind, SOURCE_FAILED};

/// What an error says of its end beside what it observed.
#[derive(Debug)]
pub(crate) struct Ending<'error> {
  /// The error's own reason.
  pub(crate) reason: Option<&'error Reason>,
  /// Whether the source failed, whatever reason stands beside that.
  pub(crate) has_failed: bool,
  /// Where the probe stopped.
  pub(crate) offset: u64,
  pub(crate) record: &'error LimitRecord,
}

impl Ending<'_> {
  /// The reasons of the end: each stands, whether or not the other does.
  pub(crate) fn causes(&self) -> impl Iterator<Item = &Reason> {
    let failure = self.has_failed.then_some(&SOURCE_FAILED);
    self.reason.into_iter().chain(failure)
  }

  /// Whether one of them is of that `kind`.
  pub(crate) fn has(&self, kind: &ReasonKind) -> bool {
    self.causes().any(|cause| cause.kind() == kind)
  }
}
