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

//! What became of the requests whose entries have an outcome of a newer version, as far as a result needs one of them
//! to have ended in a way that this version knows (`json-output.md` sections 7.2 and 7.14).
//!
//! Only the newer version knows such an outcome, but it is one: a companion that was not found was not read, and one
//! request gives one answer. The review of plan revision 296 found reports in which such an entry was one thing for one
//! check and another for the next. So what became of it is settled first, and every check then reads one table:
//!
//! - **What a reason or an error says of it** by its source is what became of it: the answer that its request gave, or
//!   that its source failed, that of the probed file among them. Two of these for one source contradict each other, and
//!   so does an answer beside something that was read out of it, or beside an alias, which was found to be a source
//!   that was open (the review of plan revision 297). A reason that such an entry holds says nothing, since only its
//!   version knows what it says beside its outcome.
//! - **What the result needs of one that it does not name** is tried: the answer for which a header's state or an error
//!   says that a companion was not read, the answer by which a limit of lookup was exhausted that refused none, and the
//!   failure that a reason tells without a source. Each takes a request of its own, since each is another ending. An
//!   answer for a limit of a newer version is one of them, as the review of plan revision 298 asked, which read the
//!   state of a header with it beside such an entry as that of a companion which was never requested.
//! - **Where another request gave that answer,** the header can have ended ahead of it all the same, so an earlier one
//!   is tried too, as that review asked, and a refusal.
//! - **Of the others** nothing is known: they can have been opened and read, and they gave no answer that this version
//!   would have recorded, or the result would need it.
//!
//! The ways in which the needs can be met are as many as the requests that can meet each, multiplied. Which of the
//! requests can, only the order of everything tells (`super::order`), so none is left out for its place. But of those
//! in a row that nothing tells apart (`crate::source::Rows`), as many are tried as there are needs, those of the order
//! among them, and two more, for the companions that a header was searched for in. The last request is tried too for a
//! failure, since a source that failed at its opening was the last. The ways are made one after another, each when it
//! is tried (`super::ways`), and no more are tried than `super::order::Tries` allows. Where that leaves some, reading
//! takes the result, since it does not know better. The review of plan revision 298 asked for it, which read a report
//! whose only way had been left out, and one where a reason that only a newer version knows had said ahead of which
//! requests none was looked for.

use std::collections::{HashMap, HashSet};

use super::constants::{HEADER_NEEDS, LASTING_LIMITS};
use super::ways::{Way, Ways};
use super::{Cause, LimitRecord, Part, PartReason, Reason, ReasonKind};
use crate::source::{
  Rows, SourceEntry, SourceIdentifier, SourceOutcome, Told, failure_reasons, first_answers, led_to_again,
};

/// What became of a request.
#[derive(Clone, Debug)]
pub(super) enum Ending {
  /// Its source failed.
  Failed,
  /// It gave no companion, for that reason.
  Answered(Reason),
}

/// An ending that the result needs of a request which it does not name.
pub(super) struct Demand {
  pub(super) ending: Ending,
  /// Whether a refusal before a request answers it as well.
  pub(super) can_be_a_refusal: bool,
  /// The first request that is known to have ended so, ahead of which another can have.
  pub(super) known: Option<SourceIdentifier>,
}

impl Demand {
  /// Whether only the answer of a request that gave no companion meets it.
  fn needs_an_answer(&self) -> bool {
    !self.can_be_a_refusal && matches!(self.ending, Ending::Answered(_))
  }
}

/// The sources whose entries have an outcome of a newer version and that nothing names, in the order of their requests.
struct Open {
  source: SourceIdentifier,
  /// Its place in the table.
  place: usize,
  /// Whether it is a companion's, which a limit of a newer version can have stopped at any time.
  was_requested: bool,
  /// Whether its request can have given no companion.
  can_have_given_none: bool,
  /// Whether it was opened for certain.
  was_opened: bool,
}

/// What a result says of its requests.
pub(crate) struct Requested<'result> {
  pub(crate) record: &'result LimitRecord,
  /// The reasons that it keeps.
  pub(crate) kept: &'result [PartReason],
  /// The causes for which it says that a companion was not read, without the source of one.
  pub(crate) stated: Vec<&'result Reason>,
  pub(crate) sources: &'result [SourceEntry],
  /// What else it says of its sources, and which of the requests that leaves alike.
  pub(crate) told: &'result Told,
  pub(crate) rows: &'result Rows,
  /// The source that failed, where an error names it.
  pub(crate) failed: Option<SourceIdentifier>,
  /// Whether the state of a header says that a source failed.
  pub(crate) has_failed: bool,
}

impl Ending {
  /// The entry with this ending.
  fn of(&self, entry: &SourceEntry) -> SourceEntry {
    let Ending::Answered(reason) = self else {
      return entry.that_ended(SourceOutcome::Failed, None);
    };
    let outcome = match reason.kind() {
      ReasonKind::CompanionNotFound => SourceOutcome::NotFound,
      ReasonKind::CompanionDeclined => SourceOutcome::Declined,
      _ => SourceOutcome::LimitReached,
    };
    entry.that_ended(outcome, Some(reason.without_detail()))
  }

  /// Whether the two are one ending.
  fn is(&self, other: &Ending) -> bool {
    match (self, other) {
      (Ending::Failed, Ending::Failed) => true,
      (Ending::Answered(own), Ending::Answered(other)) => own.same_apart_from_detail(other),
      _ => false,
    }
  }
}

/// Requests that can have ended in some way, in their order, each with its place in the table.
type Places = Vec<(SourceIdentifier, usize)>;

/// How the requests of a result ended: as it says of those that it names, and in one of many ways of the others.
pub(crate) struct Endings {
  /// The endings of the requests that the result names, which every way has.
  named: Vec<(usize, Ending)>,
  /// What it needs of the others.
  pub(super) demands: Vec<Demand>,
  /// Those that can have given the answer of a limit of a newer version, and any other.
  limited: Places,
  answered: Places,
  /// Those whose source can have failed.
  failed: Places,
  /// How many entries of a refused companion have a reason of a newer kind.
  pub(super) unknown: usize,
}

impl Endings {
  /// Every way in which the requests can have ended, each made when it is asked for.
  pub(crate) fn ways(&self) -> Ways<'_> {
    Ways::of(self)
  }

  /// The table of what every way has: each entry of `sources` that the result names as this version would have written
  /// it.
  pub(crate) fn told(&self, sources: &[SourceEntry]) -> Vec<SourceEntry> {
    let mut table = sources.to_vec();
    settle(&mut table, self.named.iter().map(|(place, ending)| (*place, ending)));
    table
  }

  /// The demands that require another request, whichever one meets each.
  fn unanswered(&self) -> impl Iterator<Item = &Demand> {
    self
      .demands
      .iter()
      .filter(|demand| demand.known.is_none() && demand.needs_an_answer())
  }

  /// How many of those requests could not have opened a source. A decline can follow a successful open.
  pub(crate) fn unopened(&self) -> usize {
    self
      .unanswered()
      .filter(
        |demand| !matches!(&demand.ending, Ending::Answered(reason) if *reason.kind() == ReasonKind::CompanionDeclined),
      )
      .count()
  }

  /// Whether there are as many requests that can have given no companion as the needs that only an answer meets, so
  /// that the walk over the ways does not look for more.
  pub(super) fn has_enough(&self) -> bool {
    self.unanswered().count() <= self.answered.len()
  }

  /// The causes for which the companions have a reason more in every way, whichever request gave each or whether one
  /// was refused for it: those of the demands that no request is known to have met.
  pub(crate) fn causes(&self) -> impl Iterator<Item = &Reason> {
    let unmet = self.demands.iter().filter(|demand| demand.known.is_none());
    let causes = unmet.filter_map(|demand| match &demand.ending {
      Ending::Failed => None,
      Ending::Answered(cause) => Some(cause),
    });
    causes.filter(|cause| self.unknown == 0 || !cause.refuses_for_good())
  }

  /// The place of the request of that `number` among those that can have met the `demand`.
  pub(super) fn place(&self, demand: &Demand, number: usize) -> Option<usize> {
    let places = match &demand.ending {
      Ending::Failed => &self.failed,
      Ending::Answered(cause) if cause.is_newer() => &self.limited,
      Ending::Answered(_) => &self.answered,
    };
    let (source, place) = places.get(number)?;
    demand.known.is_none_or(|known| *source < known).then_some(*place)
  }

  /// The table of that `way`, with each settled entry of `sources` as this version would have written it.
  pub(crate) fn table(&self, way: &Way<'_>, sources: &[SourceEntry]) -> Vec<SourceEntry> {
    let mut table = self.told(sources);
    settle(&mut table, way.endings.iter().copied());
    table
  }
}

/// Writes the entry at each of those places as this version would have written its ending.
fn settle<'ending>(table: &mut [SourceEntry], endings: impl Iterator<Item = (usize, &'ending Ending)>) {
  for (place, ending) in endings {
    if let Some(entry) = table.get_mut(place) {
      *entry = ending.of(entry);
    }
  }
}

impl<'result> Requested<'result> {
  /// The reasons that the result gives.
  fn given(&self) -> impl Iterator<Item = &'result PartReason> {
    self.kept.iter().chain(self.record.first_reasons())
  }

  /// How the requests ended, or nothing where the result says two things of one.
  pub(crate) fn endings(&self) -> Option<Endings> {
    let again = led_to_again(self.sources);
    let named = self.named(&again)?;
    let open = self.open(&named, &again);
    let mut table = self.sources.to_vec();
    settle(&mut table, named.iter().map(|(place, ending)| (*place, ending)));
    let demands = self.demands(&table);
    let of_the_order = self.record.stops().count().saturating_add(HEADER_NEEDS);
    let count = demands.len().saturating_add(of_the_order);
    let first = |can_be: &dyn Fn(&&Open) -> bool| -> Places {
      let first = self
        .rows
        .first_of_each(open.iter().filter(can_be), |open| open.source, count);
      first.into_iter().map(|open| (open.source, open.place)).collect()
    };
    // One that was opened for certain takes nothing from the others, and it failed later.
    let mut failed = [first(&|open| open.was_opened), first(&|open| !open.was_opened)].concat();
    let last = open.last().map(|open| (open.source, open.place));
    failed.extend(last.filter(|last| !failed.contains(last)));
    let is_unknown =
      |entry: &&SourceEntry| entry.was_refused() && entry.reason().is_some_and(Reason::is_of_a_newer_kind);
    Some(Endings {
      limited: first(&|open| open.was_requested),
      answered: first(&|open| open.can_have_given_none),
      failed,
      unknown: self.sources.iter().filter(is_unknown).count(),
      named,
      demands,
    })
  }

  /// Whether something says of the source that it was opened to be read, beside its outcome.
  fn was_read(&self, entry: &SourceEntry, again: &HashSet<SourceIdentifier>) -> bool {
    let source = entry.identifier();
    self.told.is_read(source) || entry.gave_bytes() || again.contains(&source)
  }

  /// The sources of which nothing but an outcome of a newer version tells what became of them, but for the `named`.
  fn open(&self, named: &[(usize, Ending)], again: &HashSet<SourceIdentifier>) -> Vec<Open> {
    let is_named: HashSet<usize> = named.iter().map(|(place, _)| *place).collect();
    let places = self.sources.iter().enumerate();
    let mut open: Vec<Open> = places
      .filter(|(place, entry)| entry.is_of_a_newer_outcome() && !is_named.contains(place))
      .map(|(place, entry)| {
        let was_read = self.was_read(entry, again);
        Open {
          source: entry.identifier(),
          place,
          was_requested: entry.was_requested(),
          can_have_given_none: entry.can_have_given_none() && !was_read,
          was_opened: was_read || !entry.was_requested(),
        }
      })
      .collect();
    open.sort_unstable_by_key(|open| open.source);
    open
  }

  /// How each source ended that the result names, by its place, or nothing where it says two things of one.
  fn named(&self, again: &HashSet<SourceIdentifier>) -> Option<Vec<(usize, Ending)>> {
    let mut endings = Vec::new();
    let mut named: Vec<(SourceIdentifier, Ending)> = self
      .given()
      .filter(|reason| !matches!(reason.part(), Part::Unrecognized(_)) && reason.reason().is_a_requests())
      .filter_map(|reason| Some((reason.source_identifier()?, Ending::Answered(reason.reason().clone()))))
      .collect();
    let failures = failure_reasons(self.given()).filter_map(PartReason::source_identifier);
    named.extend(failures.chain(self.failed).map(|source| (source, Ending::Failed)));
    named.sort_by_key(|(source, _)| *source);
    named.dedup_by(|(one, own), (other, ending)| one == other && own.is(ending));
    let mut pairs = named.iter().zip(named.iter().skip(1));
    if pairs.any(|((one, _), (other, _))| one == other) {
      return None;
    }
    for (place, entry) in self.sources.iter().enumerate() {
      let found = named.binary_search_by_key(&entry.identifier(), |(source, _)| *source);
      let Some((_, ending)) = found.ok().and_then(|place| named.get(place)) else {
        continue;
      };
      let gave_none = matches!(ending, Ending::Answered(reason) if !reason.is_newer());
      if gave_none && (self.was_read(entry, again) || entry.alias_of().is_some()) {
        return None;
      }
      let is_of_its_kind = entry.was_requested() || matches!(ending, Ending::Failed);
      if is_of_its_kind && entry.is_of_a_newer_outcome() {
        endings.push((place, ending.clone()));
      }
    }
    Some(endings)
  }

  /// What the result needs of a request that it does not name, beside a `table` in which those that it names are
  /// settled.
  fn demands(&self, table: &[SourceEntry]) -> Vec<Demand> {
    let is_a_refusal = |reason: &&PartReason| {
      let is_of_a_companion = matches!(reason.part(), Part::Companions | Part::Headers);
      is_of_a_companion && reason.source_identifier().is_none() && reason.reason().refuses_a_request()
    };
    let refusals = self.given().filter(is_a_refusal).map(PartReason::reason);
    let refused: HashMap<Cause<'_>, &Reason> = refusals.map(|reason| (reason.stated_cause(), reason)).collect();
    // The causes and the first answers are looked up in an index, so that no number of either makes the search slow.
    let mut seen = HashSet::new();
    let stated = self.stated.iter().filter(|cause| cause.is_a_requests());
    let mut causes: Vec<Reason> = stated
      .filter(|cause| cause.fits_the_request(true) && !refused.contains_key(&cause.stated_cause()))
      .filter(|cause| seen.insert(cause.stated_cause()))
      .map(|cause| cause.without_detail())
      .collect();
    let answers = first_answers(table);
    let mut of_the_companions = self.given().filter(|reason| *reason.part() == Part::Companions);
    let is_open = of_the_companions.any(|reason| reason.reason().is_of_a_newer_kind());
    for limit in LASTING_LIMITS
      .iter()
      .filter(|limit| self.record.exhausted(limit) && !is_open)
    {
      let names_it = |reason: &Reason| reason.limit() == Some(limit);
      let mut known = table
        .iter()
        .filter_map(SourceEntry::answer)
        .chain(refused.values().copied());
      if !known.any(names_it) && !causes.iter().any(names_it) {
        causes.push(Reason::limited(limit.clone()));
      }
    }
    let mut demands: Vec<Demand> = causes
      .into_iter()
      .map(|cause| Demand {
        can_be_a_refusal: cause.refuses_a_request(),
        known: answers.get(&cause.stated_cause()).copied(),
        ending: Ending::Answered(cause),
      })
      .collect();
    let is_known = self.failed.is_some() || table.iter().any(SourceEntry::has_failed);
    if !is_known && (self.has_failed || failure_reasons(self.given()).next().is_some()) {
      demands.push(Demand {
        ending: Ending::Failed,
        can_be_a_refusal: false,
        known: None,
      });
    }
    // Those that fewer can meet come first, so that the walk finds what leaves one of them out without trying every way
    // to meet the others.
    demands.sort_by_key(|demand| demand.can_be_a_refusal);
    demands
  }
}
