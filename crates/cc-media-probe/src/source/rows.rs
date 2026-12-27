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

//! `Rows`, the requests that nothing tells apart, for the searches that try one request after another where a result
//! leaves open which one it was (`json-output.md` section 7.2).
//!
//! A row is as many requests as follow one another whose entries say the same to this version, and that nothing else
//! names. In whatever
//! a lookup did with some of them, it can have done the same with the first ones of the row, in the same order, and
//! nothing with the others behind those: what came after one of its requests came after an earlier one too, and what
//! came before one came before a later one. So a search that has a few needs tries no more than as many of each row.
//!
//! What stands between two rows can be what a need depends on, so each row is tried. The review of plan revision 298
//! asked for it, which read nine requests of which the sixth alone could have given the reason that was omitted, where
//! the first ones of all and the last two had been tried.

use std::collections::{HashMap, HashSet};

use super::{SourceEntry, SourceIdentifier, Told};

/// The row of each request by its source, by a number. A source that has none, as the primary input, is alone.
#[derive(Debug, Default)]
pub(crate) struct Rows(HashMap<SourceIdentifier, usize>);

impl Rows {
  /// Those of the requests among `sources`, beside what else is `told` of these.
  pub(crate) fn of(sources: &[SourceEntry], told: &Told) -> Rows {
    let named: HashSet<SourceIdentifier> = sources.iter().filter_map(SourceEntry::alias_of).collect();
    let is_named = |source: SourceIdentifier| named.contains(&source) || told.names(source);
    let mut requests: Vec<&SourceEntry> = sources.iter().filter(|entry| entry.was_requested()).collect();
    requests.sort_unstable_by_key(|entry| entry.identifier());
    let mut rows = HashMap::with_capacity(requests.len());
    let mut last: Option<(&SourceEntry, bool)> = None;
    let mut row = 0_usize;
    for entry in requests {
      let source = entry.identifier();
      let is_apart = is_named(source);
      let goes_on = last.is_some_and(|(before, was_apart)| !was_apart && !is_apart && before.says_the_same_as(entry));
      row = row.saturating_add(usize::from(!goes_on));
      rows.insert(source, row);
      last = Some((entry, is_apart));
    }
    Rows(rows)
  }

  /// The first `count` of each row among `all`, which stand in the order of the requests of their `source`.
  pub(crate) fn first_of_each<One>(
    &self,
    all: impl IntoIterator<Item = One>,
    source: impl Fn(&One) -> SourceIdentifier,
    count: usize,
  ) -> Vec<One> {
    let mut met: HashMap<usize, usize> = HashMap::new();
    let mut is_early = |one: &One| {
      self.0.get(&source(one)).is_none_or(|row| {
        let met = met.entry(*row).or_default();
        *met = met.saturating_add(1);
        *met <= count
      })
    };
    all.into_iter().filter(|one| is_early(one)).collect()
  }
}

#[cfg(test)]
mod tests {
  use serde_json::json;

  use super::Rows;
  use crate::completeness::{Part, PartReason, Reason, ReasonKind};
  use crate::model::UnrecognizedValue;
  use crate::source::{SourceEntry, SourceIdentifier, Told};

  /// The entries of a primary input and of companions of these outcomes, of which each `*` stands for a byte that it
  /// gave.
  fn table(outcomes: &[&str]) -> Vec<SourceEntry> {
    let companions = outcomes.iter().zip(1..).map(|(outcome, source): (_, u64)| {
      let mut entry = json!({
        "identifier": source.to_string(),
        "role": "subtitle_index",
        "outcome": outcome.trim_end_matches('*'),
        "attempted_identity": { "identifier": "movie", "requested_name": "movie.idx" },
      });
      let bytes = outcome.matches('*').count();
      if bytes > 0 {
        entry["bytes_read"] = json!(bytes);
      }
      serde_json::from_value(entry).unwrap()
    });
    std::iter::once(SourceEntry::sample()).chain(companions).collect()
  }

  /// The first `count` of each row of the requests in that table, beside a reason that names the source `named`.
  fn first(outcomes: &[&str], named: Option<u64>, count: usize) -> Vec<u64> {
    let reason = named.map(|source| {
      let newer = Reason::sample(ReasonKind::Unrecognized(UnrecognizedValue::sample("later")));
      PartReason::sample(Part::Tags, newer).of_source(source)
    });
    let table = table(outcomes);
    let rows = Rows::of(&table, &Told::by(&reason));
    let first = rows.first_of_each(&table, |entry| entry.identifier(), count);
    first.iter().map(|entry| entry.identifier().value()).collect()
  }

  #[test]
  fn takes_the_first_of_each_row() {
    let same = ["later"; 6];
    assert_eq!(first(&same, None, 2), [0, 1, 2]);
    assert_eq!(first(&same, None, 9), [0, 1, 2, 3, 4, 5, 6]);
    // One that something names, whatever that says, stands between two rows and is none of either.
    assert_eq!(first(&same, Some(3), 1), [0, 1, 3, 4]);
    // What a newer outcome is called and how many bytes a source gave tell this version nothing, as the review of plan
    // revision 300 found, whose requests of two such outcomes in turn were each tried.
    assert_eq!(first(&["later", "other", "later", "other"], None, 1), [0, 1]);
    assert_eq!(first(&["opened*", "opened**", "opened"], None, 1), [0, 1, 3]);
    // So does one of another outcome, or that gave a byte.
    assert_eq!(
      first(&["later", "later", "opened", "later", "later"], None, 1),
      [0, 1, 3, 4]
    );
    assert_eq!(
      first(&["later", "later", "later*", "later", "later"], None, 1),
      [0, 1, 3, 4]
    );
  }

  #[test]
  fn an_alias_names_its_source() {
    let mut table = table(&["later"; 4]);
    let mut alias = serde_json::to_value(&table[4]).unwrap();
    alias["alias_of"] = json!("2");
    table[4] = serde_json::from_value(alias).unwrap();
    let rows = Rows::of(&table, &Told::default());
    let first = rows.first_of_each(&table, |entry| entry.identifier(), 1);
    let first: Vec<SourceIdentifier> = first.iter().map(|entry| entry.identifier()).collect();
    assert_eq!(first, [0, 1, 2, 3, 4].map(SourceIdentifier::sample));
  }
}
