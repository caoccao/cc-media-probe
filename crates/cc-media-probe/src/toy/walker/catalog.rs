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

//! `Catalog`, the companions that the probed file expects (`docs/design/toy-format.md` section 2.4; plan section
//! 7.7): each validated identifier once, in the order found, which a set finds again in constant time, and each
//! companion whose identifier fails the rule, which has no name to repeat. Whether the file expects one is kept
//! apart from the list, which the retained data can leave short (plan section 7.5, "References beyond a limit").

use super::identifier_set::IdentifierSet;
use crate::Limit;
use crate::input::{Budget, Drain, Room, Segments};

/// The companions that the file expects.
#[derive(Debug, Default)]
pub(crate) struct Catalog {
  /// Whether the file expects a companion, listed or not.
  found: bool,
  /// The companions listed, in the order found, each with its identifier where it has a valid one.
  expected: Segments<Option<String>>,
  /// The identifiers found, listed or not.
  identifiers: IdentifierSet,
}

impl Catalog {
  /// Notes a companion whose identifier is `identifier`, a validated one, and says whether the file names it for the
  /// first time; a buffer of the set that does not fit names the working memory.
  pub(crate) fn find(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    identifier: Option<&str>,
  ) -> Result<bool, Limit> {
    self.found = true;
    identifier.map_or(Ok(true), |identifier| {
      self.identifiers.insert(budget, room, identifier.as_bytes())
    })
  }

  /// Lists a companion that the file names for the first time, with its identifier where it has a valid one, which
  /// the walk charged to the retained data; a segment that does not fit names the working memory.
  pub(crate) fn list(
    &mut self,
    budget: &mut Budget,
    room: &mut dyn Room,
    identifier: Option<String>,
  ) -> Result<(), Limit> {
    self.expected.push(budget, room, identifier)
  }

  /// Whether the file expects a companion.
  pub(crate) fn is_empty(&self) -> bool {
    !self.found
  }

  /// The companions listed, in the order found, which the tests read.
  #[cfg(test)]
  pub(crate) fn expected(&self) -> impl Iterator<Item = &Option<String>> {
    self.expected.iter()
  }

  /// The companions listed, moved out of the catalog, whose storage the release returns.
  pub(crate) fn drain(&mut self) -> Drain<'_, Option<String>> {
    self.expected.drain()
  }

  /// Releases the catalog's storage and returns its charges.
  pub(crate) fn release(&mut self, budget: &mut Budget) {
    self.expected.release(budget);
    self.identifiers.release(budget);
  }
}

#[cfg(test)]
mod tests {
  use super::Catalog;
  use crate::Limits;
  use crate::input::{Budget, Memory};

  #[test]
  fn finds_each_identifier_once_and_each_unnamed_companion() {
    let mut budget = Budget::new(&Limits::new());
    let mut room = Memory::new(&[]);
    let mut catalog = Catalog::default();
    assert!(catalog.is_empty());
    for (identifier, first) in [
      (Some("first"), true),
      (None, true),
      (Some("second"), true),
      (Some("first"), false),
    ] {
      assert_eq!(catalog.find(&mut budget, &mut room, identifier), Ok(first));
      if first {
        catalog
          .list(&mut budget, &mut room, identifier.map(str::to_owned))
          .unwrap();
      }
    }
    let listed: Vec<Option<&str>> = catalog.expected().map(Option::as_deref).collect();
    assert_eq!(listed, [Some("first"), None, Some("second")]);
    assert!(!catalog.is_empty());
    catalog.release(&mut budget);
    assert_eq!(budget.working_memory(), 0);
  }
}
