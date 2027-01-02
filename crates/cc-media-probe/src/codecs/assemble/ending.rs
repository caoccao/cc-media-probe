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

//! `Assembled`, how the search for one stream's header ended (plan section 7.4, "Outcome" and "End of input,
//! limits"), and the header status that it gives the stream (`api.md` section 5.4); and `SearchEnd`, what a walk's end
//! says to every stream that still waits.

use crate::Limit;
use crate::completeness::{HeaderState, HeaderStatus, Identification, Reason, ReasonKind};

/// What a walk's end says to each stream whose header still waits (plan section 7.4, "A stream without a header"; the
/// maintainer's choice at the gate review of revision 370 of the plan).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SearchEnd {
  /// The input ended, and the walk examined every place that could hold a packet.
  Examined,
  /// The input ended behind a place that damage kept from the walk, or from the stream, which could hold the header.
  Damaged,
  /// The input's cut, a limit by name, a range that was unavailable or a source that failed kept the rest from the
  /// walk.
  Stopped(Reason),
}

impl SearchEnd {
  /// What the walk's end says to one stream, of which `lost` says that damage kept one of its packets, or a part of
  /// one that could hold the header, from its search: that damage, unless the walk missed a place that could hold a
  /// packet of any stream, which counts before it.
  pub(crate) fn for_stream(&self, lost: bool) -> &SearchEnd {
    match self {
      SearchEnd::Examined if lost => &SearchEnd::Damaged,
      SearchEnd::Examined | SearchEnd::Damaged | SearchEnd::Stopped(_) => self,
    }
  }
}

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
  /// Every place that could hold one of the stream's packets was examined, and none holds a header.
  Absent {
    /// Whether the stream has a packet, an empty one among them.
    packets: bool,
  },
  /// No header was read, and damage kept a place that could hold it from the walk, which warned of it there.
  Unreachable,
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
  /// How the search of a stream that no packet reached ends at a walk's `end`.
  pub(crate) fn of_no_packet(end: &SearchEnd) -> Self {
    match end {
      SearchEnd::Examined => Assembled::Absent { packets: false },
      SearchEnd::Damaged => Assembled::Unreachable,
      SearchEnd::Stopped(reason) => Assembled::Ended {
        reason: reason.clone(),
        fields: false,
        attempted: false,
      },
    }
  }

  /// How the stream's header ends where `limit` refused what the report would keep of it, its fields with its details
  /// (`Fields::mapped`): a search that a final outcome ended falls short for that limit, its fields read and not kept,
  /// so that no report without them is complete, while one that fell short already keeps the reason for which it did,
  /// and the limit is a second reason of the headers for the stream (`api.md` section 5.4; the maintainer's choice at
  /// the review of revision 243 of plan Phase 4, task 8).
  pub(crate) fn not_kept(self, limit: Limit) -> Self {
    match self {
      Assembled::Malformed | Assembled::Absent { .. } | Assembled::Unreachable | Assembled::Ended { .. } => self,
      Assembled::Parsed(_) | Assembled::PartiallyParsedByDesign(_) | Assembled::UnsupportedVersion => {
        Assembled::Ended {
          reason: Reason::exhausted(limit),
          fields: true,
          attempted: true,
        }
      }
    }
  }

  /// The stream's header status (`api.md` section 5.4): a search that ended is partially parsed for lack of bytes
  /// where a field was read, not attempted where a source failed before the stream's turn, and not found within the
  /// budget otherwise, each with its reason; a malformed header, and one that damage kept from the walk, has the reason
  /// `DamagedStructure`; and a configuration of a version that this version does not read is identified,
  /// `UnsupportedVersion`, as is a stream that holds no header, `NoPackets` or `NoHeader`.
  pub(crate) fn status(&self) -> HeaderStatus {
    let (state, reason) = match self {
      Assembled::UnsupportedVersion => return HeaderStatus::identified(Identification::UnsupportedVersion),
      Assembled::Absent { packets: false } => return HeaderStatus::identified(Identification::NoPackets),
      Assembled::Absent { packets: true } => return HeaderStatus::identified(Identification::NoHeader),
      Assembled::Parsed(_) => (HeaderState::Parsed, None),
      Assembled::PartiallyParsedByDesign(_) => (HeaderState::PartiallyParsedByDesign, None),
      Assembled::Malformed | Assembled::Unreachable => (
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
