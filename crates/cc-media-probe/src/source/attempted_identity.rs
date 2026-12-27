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

//! `AttemptedIdentity`, the identity that a request for a companion asked for (`api.md` sections 6.15 and 13).

use crate::form_record::form_record;

form_record! {
  /// The identity that a request for a companion asked for: the validated identifier and the requested name, each as
  /// text that the report owns.
  ///
  /// ```
  /// use cc_media_probe::source::SourceEntry;
  ///
  /// fn requested(entry: &SourceEntry) -> Option<&str> {
  ///     Some(entry.attempted_identity()?.requested_name())
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct AttemptedIdentity {
    identifier: String,
    requested_name: String,
  }
  check = AttemptedIdentity::check_form;
}

/// Whether the two name a companion: its validated identifier and the name built from it, neither of them empty
/// (`api.md` sections 6.12, 6.15 and 13). The rest of the rule that a name follows is the writer's, so that a later
/// version can name companions that this one could not, as the maintainer chose at the review of plan revision 285.
#[cfg(feature = "serde")]
pub(crate) fn names_a_companion(identifier: Option<&str>, name: Option<&str>) -> bool {
  let is_given = |text: Option<&str>| text.is_some_and(|text| !text.is_empty());
  is_given(identifier) && is_given(name)
}

impl AttemptedIdentity {
  /// Whether the identity is one that a request asked for, which holds both, neither of them empty, as the maintainer
  /// chose at the review of plan revision 285, wherever it stands: in a source entry, in an error record and alone.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    if names_a_companion(Some(self.identifier()), Some(self.requested_name())) {
      Ok(())
    } else {
      Err(super::constants::COMPANION_IDENTITY_MESSAGE)
    }
  }

  /// The validated identifier of the companion, such as the stem `movie`.
  ///
  /// ```
  /// use cc_media_probe::source::AttemptedIdentity;
  ///
  /// fn stem(identity: &AttemptedIdentity) -> &str {
  ///     identity.identifier()
  /// }
  /// ```
  #[must_use]
  pub fn identifier(&self) -> &str {
    &self.identifier
  }

  /// The name that the request carried, such as `movie.sub`.
  ///
  /// ```
  /// use cc_media_probe::source::AttemptedIdentity;
  ///
  /// fn name(identity: &AttemptedIdentity) -> &str {
  ///     identity.requested_name()
  /// }
  /// ```
  #[must_use]
  pub fn requested_name(&self) -> &str {
    &self.requested_name
  }
}

#[cfg(test)]
mod tests {
  use super::AttemptedIdentity;

  impl AttemptedIdentity {
    /// The identity of a request for `requested_name` under `identifier`.
    pub(crate) fn sample(identifier: &str, requested_name: &str) -> AttemptedIdentity {
      AttemptedIdentity {
        identifier: identifier.to_owned(),
        requested_name: requested_name.to_owned(),
      }
    }
  }

  #[test]
  fn keeps_the_identifier_and_the_name() {
    let identity = AttemptedIdentity::sample("movie", "movie.sub");
    assert_eq!(identity.identifier(), "movie");
    assert_eq!(identity.requested_name(), "movie.sub");
  }
}
