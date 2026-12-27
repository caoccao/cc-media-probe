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

//! The companions that were opened by the entries and the usage alone. An entry tells it of a companion that was
//! opened, of one that failed after it gave a byte, and of one closed after verification or for its identity token. An alias
//! tells it of the source that it names, which was open when a later request led to it again. A companion that failed
//! and gave no byte, and one of an outcome or a reason of a newer version, can have been opened or not, and the usage
//! counts how many of those were. A source that fails ends the probe (R19), so one that failed ahead of another request
//! did not fail at its opening, as the review of plan revision 293 asked, which read a request after a failed opening.

use std::collections::HashSet;

use crate::model::Usage;
use crate::source::{SourceEntry, SourceIdentifier, SourceOutcome};
use crate::utilities::widen;

/// The last companion that was requested, since requests take their identifiers in order.
pub(super) fn last_requested(sources: &[SourceEntry]) -> Option<&SourceEntry> {
  let companions = sources.iter().filter(|entry| entry.was_requested());
  companions.max_by_key(|entry| entry.identifier())
}

/// The sources that a later request led to again, by an alias whose outcome this version knows. Each was open by then,
/// so that it was not closed again for its identity either (plan section 7.7; the review of plan revision 297).
pub(crate) fn led_to_again(sources: &[SourceEntry]) -> HashSet<SourceIdentifier> {
  let is_alias = |entry: &&SourceEntry| matches!(entry.outcome(), SourceOutcome::Opened);
  let aliases = sources.iter().filter(is_alias);
  aliases.filter_map(SourceEntry::alias_of).collect()
}

/// The companions among `sources` whose sources were opened for certain: those whose entries tell it, those that an
/// alias names, and one that failed after a later request was made.
pub(super) fn known_opens(sources: &[SourceEntry]) -> HashSet<SourceIdentifier> {
  let last = last_requested(sources).map(SourceEntry::identifier);
  let failed_later = |entry: &SourceEntry| entry.has_failed() && Some(entry.identifier()) < last;
  let named = led_to_again(sources);
  sources
    .iter()
    .filter(|entry| entry.was_requested())
    .filter(|entry| entry.is_known_to_have_opened() || named.contains(&entry.identifier()) || failed_later(entry))
    .map(SourceEntry::identifier)
    .collect()
}

/// Whether as many sources were opened as `usage` counts, where so many more of those that can have been were
/// `unopened`, whichever these are, so that a count that is too high is found however many ways of it there are.
pub(crate) fn opens_leave(sources: &[SourceEntry], usage: &Usage, unopened: usize) -> bool {
  let can_have = sources.iter().filter(|entry| entry.can_have_opened()).count();
  widen(can_have.saturating_sub(unopened)) >= usage.sources_opened()
}

/// Whether `usage` counts the requests that the table lists, one for each companion, and as many sources opened as they
/// opened: at least those that were for certain, and at most those that can have been opened too.
pub(crate) fn lookup_counted(sources: &[SourceEntry], usage: &Usage) -> bool {
  let count = |is_meant: fn(&SourceEntry) -> bool| widen(sources.iter().filter(|entry| is_meant(entry)).count());
  let fewest = widen(known_opens(sources).len());
  usage.companion_requests() == count(SourceEntry::was_requested)
    && (fewest..=count(SourceEntry::can_have_opened)).contains(&usage.sources_opened())
}
