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

//! `Told`, what a result says of its companions' sources beside the table and the usage, and what it needs of one.
//!
//! A reason of what lies in a companion says that it was opened, as the review of plan revision 291 asked, which read a
//! header cut inside a companion that was not found. And a refusal for good by the limit of the sources opened needs
//! the last request to have opened its source, and a header that was searched for needs a companion that it was
//! searched for in. A failure of the companions that names a stream is that of a header which was read in the companion
//! that failed, whether or not it names that one too, as the review of plan revision 299 asked, which read one without
//! the source beside no companion opened. And so is every other reason of theirs that names a stream: it needs a
//! companion that was opened, and one of a structure one that gave a byte, as the review of plan revision 300 asked,
//! which read a damaged header of a companion beside lookup that was off (`needed_by`).

use std::collections::HashSet;

use crate::completeness::{Part, PartReason, ReasonKind};
use crate::source::{SourceEntry, SourceIdentifier};

/// What a result needs of one companion, whichever it is, each more than the one before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Need {
  /// Nothing.
  #[default]
  Nothing,
  /// A header was searched for in it.
  Searched,
  /// It gave a part of a header, so that it gave a byte.
  Part,
}

/// Whether the kind of reason is of a structure that was read, which gave its bytes.
fn is_of_a_structure(kind: &ReasonKind) -> bool {
  matches!(
    kind,
    ReasonKind::DamagedStructure | ReasonKind::UnsupportedStructure | ReasonKind::FeatureDisabled
  )
}

/// What a reason of the companions needs of one that it does not name, where it names a stream: that a header of the
/// stream was searched for in it, or was read where the reason is of a structure (`api.md` section 5.4). The failure of
/// a source is that of the one that failed, and what a reason of a newer version says, only that version knows.
pub(crate) fn needed_by(reason: &PartReason) -> Need {
  let own = reason.reason();
  let is_of_a_header = *reason.part() == Part::Companions && reason.stream().is_some();
  if !is_of_a_header || reason.source_identifier().is_some() || own.is_newer() {
    return Need::Nothing;
  }
  match own.kind() {
    ReasonKind::SourceFailed => Need::Nothing,
    kind if is_of_a_structure(kind) => Need::Part,
    _ => Need::Searched,
  }
}

/// What a result needs of the last request, by what followed it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum LastRequest {
  /// Nothing.
  #[default]
  Any,
  /// The probe went on after its answer, so that it did not fail at its opening.
  Answered,
  /// It opened its source, which reached the limit of those opened.
  Opened,
}

/// What a result says of its companions' sources beside the table and the usage.
#[derive(Clone, Debug, Default)]
pub(crate) struct Told {
  /// Those that a reason names, whatever it says of them.
  pub(super) named: HashSet<SourceIdentifier>,
  /// Those that were opened to be read, since something of them was said that only reading one tells.
  pub(super) opened: HashSet<SourceIdentifier>,
  /// Those that gave a byte, since something in them was read and found wrong.
  pub(super) read: HashSet<SourceIdentifier>,
  /// The one that failed, by a reason or an error that names it, whatever its entry says.
  pub(super) failed: Option<SourceIdentifier>,
  /// Whether the one that failed, whichever it is, was opened to be read.
  pub(super) failed_later: bool,
  /// What the end of lookup by a limit says of the last request.
  pub(crate) last: LastRequest,
  /// What it needs of a companion that it does not name.
  pub(super) need: Need,
}

impl Told {
  /// What the `reasons` say that name a companion's source. One of a request says that the companion was not opened,
  /// and that of a source that failed can be of its opening. Every other says how far the source was read, so it was
  /// opened (`api.md` section 5.4), and one of a structure in it says that it gave the bytes of that structure. One of
  /// the companions that names a stream is that of a header in a companion which was opened, a failure too, since one
  /// that was not read gives them one reason without a stream (the review of plan revision 298, which took one for that
  /// of a failed opening), and whether or not it names the source. What a part and a reason of a newer version say,
  /// only that version knows.
  pub(crate) fn by<'reason>(reasons: impl IntoIterator<Item = &'reason PartReason>) -> Told {
    let mut told = Told::default();
    for reason in reasons {
      let own = reason.reason();
      told.named.extend(reason.source_identifier());
      let is_known = !own.is_newer() && !matches!(reason.part(), Part::Unrecognized(_));
      let is_of_a_header = *reason.part() == Part::Companions && reason.stream().is_some();
      told.failed_later |= is_of_a_header && *own.kind() == ReasonKind::SourceFailed;
      told.add_need(needed_by(reason));
      let Some(source) = reason.source_identifier().filter(|_| is_known && !own.is_a_requests()) else {
        continue;
      };
      match own.kind() {
        ReasonKind::SourceFailed => {
          told.failed = Some(source);
          if is_of_a_header {
            told.add_opened(source);
          }
        }
        kind if is_of_a_structure(kind) => {
          told.add_read(source);
          told.add_opened(source);
        }
        _ => told.add_opened(source),
      }
    }
    told
  }

  /// Takes that a companion is needed for `need`.
  pub(crate) fn add_need(&mut self, need: Need) {
    self.need = self.need.max(need);
  }

  /// Takes that `source` failed, whatever its entry says.
  pub(crate) fn add_failure(&mut self, source: SourceIdentifier) {
    self.failed = Some(source);
  }

  /// Takes that something in `source` was read, so that it gave a byte.
  pub(crate) fn add_read(&mut self, source: SourceIdentifier) {
    self.read.insert(source);
  }

  /// Takes that a place in `source` was named, so that it was opened.
  pub(crate) fn add_opened(&mut self, source: SourceIdentifier) {
    self.opened.insert(source);
  }

  /// Whether the source of `entry` failed, by the entry or by what is told.
  pub(super) fn has_failed(&self, entry: &SourceEntry) -> bool {
    entry.has_failed() || self.failed == Some(entry.identifier())
  }

  /// Whether what is told of the source of `entry` can hold beside the entry itself.
  pub(super) fn fits(&self, entry: &SourceEntry) -> bool {
    !entry.was_requested() || !self.opened.contains(&entry.identifier()) || entry.can_have_been_read()
  }

  /// Whether something is told of `source`, or a reason names it.
  pub(crate) fn names(&self, source: SourceIdentifier) -> bool {
    self.named.contains(&source) || self.is_read(source) || self.failed == Some(source)
  }

  /// Whether something is told that only reading `source` tells.
  pub(crate) fn is_read(&self, source: SourceIdentifier) -> bool {
    self.opened.contains(&source) || self.read.contains(&source)
  }
}
