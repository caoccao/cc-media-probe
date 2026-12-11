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

//! `Assembled`, how the search for one stream's header ended (plan section 7.4, "Outcome" and "End of input,
//! limits"), and the header status that it gives the stream (`api.md` section 5.4).

use crate::completeness::{HeaderState, HeaderStatus, Identification, Reason, ReasonKind};

/// How the search for a stream's header ended, with the fields of a parsed header, `Header`, and of one partially
/// parsed by design, `Partial`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Assembled<Header, Partial> {
  /// The parser read every field.
  Parsed(Header),
  /// The parser read some fields, and the rest lie behind decoding.
  PartiallyParsedByDesign(Partial),
  /// The bytes contradict the syntax.
  Malformed,
  /// The configuration has a version that this version does not read.
  UnsupportedVersion,
  /// The search ended before the parser reached a final outcome, for `reason`: the end of the input, a limit by
  /// name, or a source that failed. `fields` says whether the parser had read a field by then, and `attempted`
  /// whether any of the stream's bytes had reached it.
  Ended {
    /// Why the search ended.
    reason: Reason,
    /// Whether a header field was read.
    fields: bool,
    /// Whether the stream's turn had come: a byte offered, or the parser called.
    attempted: bool,
  },
}

impl<Header, Partial> Assembled<Header, Partial> {
  /// The stream's header status (`api.md` section 5.4): a search that ended is partially parsed for lack of bytes
  /// where a field was read, not attempted where a source failed before the stream's turn, and not found within the
  /// budget otherwise, each with its reason; a malformed header has the reason `DamagedStructure`; and a configuration
  /// of a version that this version does not read is identified, `UnsupportedVersion`.
  pub(crate) fn status(&self) -> HeaderStatus {
    let (state, reason) = match self {
      Assembled::UnsupportedVersion => return HeaderStatus::identified(Identification::UnsupportedVersion),
      Assembled::Parsed(_) => (HeaderState::Parsed, None),
      Assembled::PartiallyParsedByDesign(_) => (HeaderState::PartiallyParsedByDesign, None),
      Assembled::Malformed => (
        HeaderState::Malformed,
        Some(Reason::of_kind(ReasonKind::DamagedStructure)),
      ),
      Assembled::Ended {
        reason,
        fields,
        attempted,
      } => {
        let state = if *fields {
          HeaderState::PartiallyParsedForLackOfBytes
        } else if !attempted && *reason.kind() == ReasonKind::SourceFailed {
          HeaderState::NotAttempted
        } else {
          HeaderState::NotFoundWithinBudget
        };
        (state, Some(reason.clone()))
      }
    };
    HeaderStatus::assembled(state, reason)
  }
}
