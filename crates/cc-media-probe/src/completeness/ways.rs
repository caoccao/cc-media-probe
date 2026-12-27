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

//! `Ways`, the ways in which the requests can have ended that a result needs and does not name (`super::endings`),
//! made one after another. Each demand has its choices: a request that is known to have met it, a refusal, a reason
//! that only a newer version knows, and each request that can have. The walk takes one choice for each demand after
//! another and goes back where none is left, on a stack of its own.
//!
//! So it holds one way at a time, however many there are, and copies no reason. The review of plan revision 299 found
//! 4,096 of them made at once, each with its own copy of every reason, which took 242 MB for a report of 24 KB.

use std::collections::HashSet;

use super::Reason;
use super::constants::{CHOICES_AHEAD_OF_REQUESTS, MOST_CHOICES};
use super::endings::{Demand, Ending, Endings};

/// One way in which the requests can have ended.
#[derive(Debug)]
pub(crate) struct Way<'endings> {
  /// The places in the table of the requests that it settles, each with its ending.
  pub(super) endings: Vec<(usize, &'endings Ending)>,
  /// The causes for which a companion was refused before its request instead.
  pub(crate) refused: Vec<&'endings Reason>,
}

/// What meets a demand.
#[derive(Clone, Copy)]
enum Choice {
  /// The request that is known to have.
  Known,
  /// A refusal before a request.
  Refusal,
  /// A request whose reason is of a newer kind, which any limit can have given.
  OfANewerReason,
  /// The request at that place of the table.
  Request(usize),
}

/// The walk over the ways.
pub(crate) struct Ways<'endings> {
  endings: &'endings Endings,
  /// The choice for each demand so far, with its number.
  chosen: Vec<(usize, Choice)>,
  /// The places of the requests among them, each of which has one ending.
  taken: HashSet<usize>,
  /// How many of them took a request whose reason is of a newer kind.
  unknown: usize,
  /// The number of the next choice for the demand behind those.
  number: usize,
  /// How many more choices are tried.
  left: usize,
  has_ended: bool,
  is_cut: bool,
}

impl<'endings> Ways<'endings> {
  /// The walk over those of `endings`, at its start.
  pub(super) fn of(endings: &'endings Endings) -> Ways<'endings> {
    Ways {
      endings,
      chosen: Vec::new(),
      taken: HashSet::new(),
      unknown: 0,
      number: 0,
      left: MOST_CHOICES.max(endings.demands.len().saturating_mul(CHOICES_AHEAD_OF_REQUESTS)),
      has_ended: !endings.has_enough(),
      is_cut: false,
    }
  }

  /// Whether the walk ended ahead of the last way.
  pub(crate) fn is_cut(&self) -> bool {
    self.is_cut
  }

  /// The next choice for the `demand`, or nothing behind the last one.
  fn choose(&mut self, demand: &Demand) -> Option<(usize, Choice)> {
    loop {
      let number = self.number;
      self.number = number.saturating_add(1);
      let cause = match &demand.ending {
        Ending::Failed => None,
        Ending::Answered(cause) => Some(cause),
      };
      let ahead: [Option<Choice>; CHOICES_AHEAD_OF_REQUESTS] = [
        demand.known.map(|_| Choice::Known),
        demand.can_be_a_refusal.then_some(Choice::Refusal),
        cause
          .filter(|cause| cause.refuses_for_good() && self.unknown < self.endings.unknown)
          .map(|_| Choice::OfANewerReason),
      ];
      let choice = if let Some(choice) = ahead.get(number) {
        *choice
      } else {
        let of_a_request = number.saturating_sub(ahead.len());
        let place = self.endings.place(demand, of_a_request)?;
        (!self.taken.contains(&place)).then_some(Choice::Request(place))
      };
      match (choice, self.left.checked_sub(1)) {
        (_, None) => {
          self.is_cut = true;
          return None;
        }
        (Some(choice), Some(left)) => {
          self.left = left;
          return Some((number, choice));
        }
        (None, Some(left)) => self.left = left,
      }
    }
  }

  /// Takes that choice for the next demand.
  fn take_up(&mut self, (number, choice): (usize, Choice)) {
    match choice {
      Choice::Request(place) => {
        self.taken.insert(place);
      }
      Choice::OfANewerReason => self.unknown = self.unknown.saturating_add(1),
      Choice::Known | Choice::Refusal => {}
    }
    self.chosen.push((number, choice));
    self.number = 0;
  }

  /// Gives back the last choice, so that the one behind it is next, and says whether there was one.
  fn give_back(&mut self) -> bool {
    let Some((number, choice)) = self.chosen.pop() else {
      return false;
    };
    match choice {
      Choice::Request(place) => {
        self.taken.remove(&place);
      }
      Choice::OfANewerReason => self.unknown = self.unknown.saturating_sub(1),
      Choice::Known | Choice::Refusal => {}
    }
    self.number = number.saturating_add(1);
    true
  }

  /// The way that the choices make.
  fn way(&self) -> Way<'endings> {
    let mut way = Way {
      endings: Vec::new(),
      refused: Vec::new(),
    };
    for (demand, (_, choice)) in self.endings.demands.iter().zip(&self.chosen) {
      match (choice, &demand.ending) {
        (Choice::Request(place), ending) => way.endings.push((*place, ending)),
        (Choice::Refusal, Ending::Answered(reason)) => way.refused.push(reason),
        _ => {}
      }
    }
    way
  }
}

impl<'endings> Iterator for Ways<'endings> {
  type Item = Way<'endings>;

  fn next(&mut self) -> Option<Way<'endings>> {
    let demands = &self.endings.demands;
    while !self.has_ended {
      let Some(demand) = demands.get(self.chosen.len()) else {
        let way = self.way();
        self.has_ended = !self.give_back();
        return Some(way);
      };
      match self.choose(demand) {
        Some(choice) => self.take_up(choice),
        None => self.has_ended = self.is_cut || !self.give_back(),
      }
    }
    None
  }
}

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use serde_json::json;

  use crate::Limit;
  use crate::completeness::constants::MOST_CHOICES;
  use crate::completeness::{LimitRecord, Reason, ReasonKind, Requested, Way};
  use crate::model::UnrecognizedValue;
  use crate::source::{Rows, SourceEntry, Told};

  /// The entries of a primary input and of `count` companions of a newer outcome, the first `read` of which gave a
  /// byte.
  fn table(count: u64, read: u64) -> Vec<SourceEntry> {
    let companions = (1..=count).map(|source| {
      let entry = json!({
        "identifier": source.to_string(),
        "role": "subtitle_index",
        "outcome": "later",
        "bytes_read": u64::from(source <= read),
        "attempted_identity": { "identifier": "movie", "requested_name": "movie.idx" },
      });
      serde_json::from_value(entry).unwrap()
    });
    std::iter::once(SourceEntry::sample()).chain(companions).collect()
  }

  /// Reads the first `most` ways that `stated` causes leave beside those `sources`, each by `read`, and says whether
  /// the walk ended ahead of the last one.
  fn walk<Read>(
    stated: &[Reason],
    sources: &[SourceEntry],
    most: usize,
    read: impl Fn(&Way<'_>) -> Read,
  ) -> (Vec<Read>, bool) {
    let (record, told) = (LimitRecord::empty(), Told::default());
    let rows = Rows::of(sources, &told);
    let requested = Requested {
      record: &record,
      kept: &[],
      stated: stated.iter().collect(),
      sources,
      told: &told,
      rows: &rows,
      failed: None,
      has_failed: false,
    };
    let endings = requested.endings().unwrap();
    let mut ways = endings.ways();
    let found = ways.by_ref().take(most).map(|way| {
      let settled = endings.table(&way, sources);
      let mut places = way.endings.iter().map(|(place, _)| *place);
      assert!(places.all(|place| !settled[place].is_of_a_newer_outcome()));
      read(&way)
    });
    let found = found.collect();
    (found, ways.is_cut())
  }

  /// The places of the requests that each of those ways settles beside `count` companions that gave no byte, and how
  /// many refusals it has.
  fn ways(stated: &[Reason], count: u64, most: usize) -> (Vec<(Vec<usize>, usize)>, bool) {
    walk(stated, &table(count, 0), most, |way| {
      let places = way.endings.iter().map(|(place, _)| *place);
      (places.collect(), way.refused.len())
    })
  }

  #[test]
  fn every_way_is_made_once() {
    let missing = Reason::sample(ReasonKind::CompanionNotFound);
    let declined = Reason::sample(ReasonKind::CompanionDeclined);
    let refused = Reason::limited(Limit::Unrecognized(UnrecognizedValue::sample("later")));
    assert_eq!(ways(&[], 2, 9), (vec![(vec![], 0)], false));
    assert_eq!(ways(std::slice::from_ref(&missing), 0, 9), (vec![], false));
    assert_eq!(
      ways(std::slice::from_ref(&missing), 2, 9),
      (vec![(vec![1], 0), (vec![2], 0)], false)
    );
    // Each request has one ending.
    let both = ways(&[missing.clone(), declined], 3, 9).0;
    let places: Vec<Vec<usize>> = both.into_iter().map(|(places, _)| places).collect();
    assert_eq!(places, [[1, 2], [1, 3], [2, 1], [2, 3], [3, 1], [3, 2]]);
    assert_eq!(
      ways(&[refused, missing], 1, 9),
      (vec![(vec![1], 1)], false),
      "a refusal leaves the request to the other"
    );
  }

  /// The reasons of 48 limits of a newer version.
  fn newer_limits() -> Vec<Reason> {
    (0..48)
      .map(|number| Limit::Unrecognized(UnrecognizedValue::sample(&format!("later_{number}"))))
      .map(Reason::limited)
      .collect()
  }

  /// The review of plan revision 299 found all the ways made at once. Of 48 limits of a newer version beside nine
  /// requests there are more than any memory holds, and each is made when it is asked for.
  #[test]
  fn makes_one_way_after_another_however_many_there_are() {
    let limits = newer_limits();
    assert_eq!(ways(&limits, 9, 1), (vec![(vec![], 48)], false));
    let (found, is_cut) = walk(&limits, &table(9, 0), 10_000, |way| format!("{way:?}"));
    assert!(!is_cut);
    let distinct: HashSet<String> = found.into_iter().collect();
    assert_eq!(distinct.len(), 10_000);
  }

  /// Two answers need two requests that can have given no companion. Where one alone can, no way comes out, whatever
  /// the limits took, and the walk says so at once, though these can have stopped eight more companions, which were
  /// read, in more ways than it tries.
  #[test]
  fn a_walk_without_a_way_ends() {
    let answers = [ReasonKind::CompanionNotFound, ReasonKind::CompanionDeclined].map(Reason::sample);
    let stated: Vec<Reason> = newer_limits().into_iter().chain(answers).collect();
    for (sources, count) in [(table(1, 0), 0), (table(9, 8), 0), (table(10, 8), 1)] {
      assert_eq!(walk(&stated, &sources, 1, |_| ()), (vec![(); count], false));
    }
  }

  /// Where there are more ways than it tries, it ends ahead of the last one and says so.
  #[test]
  fn a_walk_ends_at_its_bound() {
    let (found, is_cut) = walk(&newer_limits(), &table(9, 0), usize::MAX, |_| ());
    assert!(is_cut);
    assert!((10_000..=MOST_CHOICES).contains(&found.len()), "{}", found.len());
  }
}
