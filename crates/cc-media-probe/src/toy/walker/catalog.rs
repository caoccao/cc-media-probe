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

//! `Catalog`, the companions that the probed file expects (`docs/design/toy-format.md` section 2.4; plan section
//! 7.7): each validated identifier once, in the order found, which a set finds again in constant time, and each
//! companion whose identifier fails the rule, which has no name to repeat.

use std::collections::HashSet;

/// The companions found so far.
#[derive(Debug, Default)]
pub(crate) struct Catalog {
  /// Each expected companion in the order found: its validated identifier, or `None` for one that failed the rule.
  expected: Vec<Option<String>>,
  /// The validated identifiers listed so far.
  identifiers: HashSet<String>,
}

impl Catalog {
  /// Lists the companion that `identifier` names, unless it is listed already.
  pub(crate) fn add(&mut self, identifier: &str) {
    if self.identifiers.insert(identifier.to_owned()) {
      self.expected.push(Some(identifier.to_owned()));
    }
  }

  /// Lists a companion whose identifier failed the rule.
  pub(crate) fn add_unnamed(&mut self) {
    self.expected.push(None);
  }

  /// Whether the file expects a companion.
  pub(crate) fn is_empty(&self) -> bool {
    self.expected.is_empty()
  }

  /// Each expected companion in the order found.
  pub(crate) fn expected(&self) -> &[Option<String>] {
    &self.expected
  }
}

#[cfg(test)]
mod tests {
  use super::Catalog;

  #[test]
  fn lists_each_identifier_once_and_each_unnamed_companion() {
    let mut catalog = Catalog::default();
    assert!(catalog.is_empty());
    catalog.add("first");
    catalog.add_unnamed();
    catalog.add("second");
    catalog.add("first");
    catalog.add_unnamed();
    assert_eq!(
      catalog.expected(),
      [Some("first".to_owned()), None, Some("second".to_owned()), None]
    );
    assert!(!catalog.is_empty());
  }
}
