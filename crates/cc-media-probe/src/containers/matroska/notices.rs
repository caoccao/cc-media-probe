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

//! Structural warnings (RFC 8794 sections 11 and 12, RFC 9559 sections 6.3 and 7).

use super::Walk;
use super::constants::{
  ALTERNATIVES_CODE, ALTERNATIVES_MESSAGE, BETWEEN_CANDIDATES, BETWEEN_FIELDS, CHECKSUM_NOTICE, DAMAGE_NOTICE,
  DISAGREEMENT_NOTICE, EXACT_NOTICE, MISSING_NOTICE, OVERSIZED_NOTICE, PROFILE_NOTICE, RECOVERED_NOTICE,
  REPEATED_NOTICE, TRAILING_NOTICE, UNDECODED_MESSAGE, VALUE_NOTICE, VERSION_NOTICE,
};
use crate::Limit;
use crate::completeness::{Part, Reason};
use crate::diagnostics::{Described, Finding, Severity};
use crate::error::{CandidateCheck, CheckState};
use crate::input::{Budget, NoOptionalMemory, Room};

#[derive(Debug)]
pub(super) enum Notice {
  Alternatives(String),
  Exact,
  Damage,
  Missing,
  /// Of the element of that name.
  Checksum(&'static str),
  Oversized,
  Version,
  Value,
  Undecoded,
  Profile,
  Repeated,
  Trailing,
  Disagreement,
  Recovered,
}

impl Described for Notice {
  fn description(&self) -> (Severity, &'static str, &str) {
    let (code, message) = match self {
      Self::Alternatives(message) => return (Severity::Information, ALTERNATIVES_CODE, message),
      Self::Exact => EXACT_NOTICE,
      Self::Damage => DAMAGE_NOTICE,
      Self::Missing => MISSING_NOTICE,
      Self::Checksum(_) => CHECKSUM_NOTICE,
      Self::Oversized => OVERSIZED_NOTICE,
      Self::Version => VERSION_NOTICE,
      Self::Value => VALUE_NOTICE,
      Self::Undecoded => (crate::utilities::NOT_DECODED_CODE, UNDECODED_MESSAGE),
      Self::Profile => PROFILE_NOTICE,
      Self::Repeated => REPEATED_NOTICE,
      Self::Trailing => TRAILING_NOTICE,
      Self::Disagreement => DISAGREEMENT_NOTICE,
      Self::Recovered => RECOVERED_NOTICE,
    };
    (Severity::Warning, code, message)
  }

  fn subject(&self) -> Option<&'static str> {
    let Self::Checksum(name) = self else { return None };
    Some(name)
  }
}

impl Walk {
  /// Only the entries in the fixed detection inventory can contribute to this message.
  pub(crate) fn alternatives(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    candidates: &[CandidateCheck],
  ) -> Result<(), Limit> {
    let mut message = String::new();
    for candidate in candidates {
      if candidate.state() == &CheckState::Validated {
        continue;
      }
      message.push_str(if message.is_empty() {
        ALTERNATIVES_MESSAGE
      } else {
        BETWEEN_CANDIDATES
      });
      message.push_str(candidate.format().as_str());
      message.push_str(BETWEEN_FIELDS);
      message.push_str(candidate.state().as_str());
      if let Some(reason) = candidate.reason() {
        message.push_str(BETWEEN_FIELDS);
        message.push_str(reason.kind().as_str());
        if let Some(limit) = reason.limit() {
          message.push_str(BETWEEN_FIELDS);
          message.push_str(limit.as_str());
        }
      }
    }
    if !message.is_empty() {
      let finding = Finding {
        offset: None,
        stream: None,
        kind: Notice::Alternatives(message),
      };
      self.findings.record(budget, room, finding)?;
    }
    Ok(())
  }

  pub(super) fn warn(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    position: u64,
    kind: Notice,
  ) -> Result<(), Limit> {
    let finding = Finding {
      offset: Some(position),
      stream: None,
      kind,
    };
    self.findings.record(budget, room, finding)
  }

  /// The input walk has ended. A storage refusal now affects the part being assembled.
  pub(super) fn final_warning(&mut self, budget: &mut Budget, part: Part, position: u64, kind: Notice) {
    if let Err(limit) = self.warn(budget, &mut NoOptionalMemory, position, kind) {
      self.short(budget, &[part], &Reason::exhausted(limit));
    }
  }
}
