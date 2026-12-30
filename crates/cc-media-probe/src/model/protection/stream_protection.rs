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

//! `Protection`, what a stream declares protected and where (`api.md` section 6.3; F22).

use super::constants::UNKNOWN_STATE;
use super::{ProtectionDeclaration, SampleDescriptionProtection, SampleDescriptionState};
use crate::form_record::form_record;

form_record! {
  /// What a stream declares protected, and where (F22).
  ///
  /// Absence is proof: `Stream::protection()` is absent only when every structure of the stream that can declare
  /// protection was examined and none does. A probe that stopped before such a structure, or could not keep a
  /// declaration, gives a `Protection` that says so, even when it holds no declaration.
  ///
  /// ```
  /// use cc_media_probe::Stream;
  ///
  /// fn protection(stream: &Stream) -> String {
  ///     let Some(protection) = stream.protection() else {
  ///         return "clear".to_owned();
  ///     };
  ///     let schemes: Vec<&str> = protection
  ///         .declarations()
  ///         .iter()
  ///         .filter_map(|declaration| declaration.scheme())
  ///         .map(|scheme| scheme.value())
  ///         .collect();
  ///     let configuration = match protection.is_configuration_clear() {
  ///         Some(true) => "the configuration is clear",
  ///         Some(false) => "the configuration is protected",
  ///         None => "the configuration may be protected",
  ///     };
  ///     let examined = if protection.is_fully_examined() { "" } else { " (not fully examined)" };
  ///     if !protection.has_sample_descriptions() {
  ///         return format!("{schemes:?}; {configuration}{examined}");
  ///     }
  ///     let descriptions = protection.sample_description_count().unwrap_or(0);
  ///     let first = protection.sample_description_state(1).map(|state| state.as_str());
  ///     format!("{schemes:?}; {configuration}{examined}; {descriptions} descriptions, the first {first:?}")
  /// }
  /// ```
  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct Protection {
    declarations: Vec<ProtectionDeclaration>,
    fully_examined: bool,
    has_sample_descriptions: bool,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    sample_description_count: Option<u64>,
    sample_descriptions: Vec<SampleDescriptionProtection>,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    configuration_clear: Option<bool>,
  }
  check = Protection::check_form;
}

impl Protection {
  /// A track whose protection could not yet be established.
  pub(crate) fn unexamined() -> Self {
    Self {
      declarations: Vec::new(),
      fully_examined: false,
      has_sample_descriptions: false,
      sample_description_count: None,
      sample_descriptions: Vec::new(),
      configuration_clear: None,
    }
  }

  /// The declarations, in stored order. Empty only when `is_fully_examined()` is false.
  ///
  /// A description in the state `Declared` can have no declaration here that names its index: the retained-data
  /// limit can drop a declaration and keep the description's state, and `is_fully_examined()` is then false.
  #[must_use]
  pub fn declarations(&self) -> &[ProtectionDeclaration] {
    &self.declarations
  }

  /// Whether every structure that can declare protection was examined and every declaration kept.
  #[must_use]
  pub fn is_fully_examined(&self) -> bool {
    self.fully_examined
  }

  /// Whether the stream's format has sample descriptions, such as the sample entries of an ISO track: true in the
  /// ISO family and false for a Matroska track. The format decides it, so it is known even when the probe read
  /// nothing of the stream's protection. Without sample descriptions, the count is absent, the list is empty, and
  /// no declaration has the scope `SampleDescription`.
  #[must_use]
  pub fn has_sample_descriptions(&self) -> bool {
    self.has_sample_descriptions
  }

  /// The number of sample descriptions that the file declares, such as the `entry_count` of an ISO `stsd` box.
  /// Absent for a format without sample descriptions, and when the count was not read.
  #[must_use]
  pub fn sample_description_count(&self) -> Option<u64> {
    self.sample_description_count
  }

  /// The descriptions whose state was established and kept, in strictly increasing order of their indexes, each
  /// from 1 and within the declared count when that is known. The list is sparse: a description that it does not
  /// hold is unknown.
  #[must_use]
  pub fn sample_descriptions(&self) -> &[SampleDescriptionProtection] {
    &self.sample_descriptions
  }

  /// The state of the description with the index `index`, as the file numbers it:
  ///
  /// - the state of its entry, where `sample_descriptions()` holds that index;
  /// - `Unknown` for any other index from 1 to the declared count, and for any index from 1 on while the count of
  ///   a stream with sample descriptions is unknown: the list holds no state entry for such an index, whether the
  ///   description was not read or its state, clear or declared, was not kept;
  /// - `None` for an index outside the declared count, and for every index where `has_sample_descriptions()` is
  ///   false, whether or not the stream was fully examined.
  ///
  /// The list is in index order, so the lookup is a binary search.
  #[must_use]
  pub fn sample_description_state(&self, index: u64) -> Option<&SampleDescriptionState> {
    let position = self
      .sample_descriptions
      .binary_search_by_key(&index, SampleDescriptionProtection::index)
      .ok();
    if let Some(entry) = position.and_then(|position| self.sample_descriptions.get(position)) {
      return Some(entry.state());
    }
    let within = match self.sample_description_count {
      Some(count) => (1..=count).contains(&index),
      None => index >= 1 && self.has_sample_descriptions,
    };
    within.then_some(&UNKNOWN_STATE)
  }

  /// Whether the configuration that the header status describes is clear: `Some(false)` when a kept declaration
  /// covers it, `Some(true)` when every structure that could cover it was examined and none does, and `None`
  /// otherwise.
  #[must_use]
  pub fn is_configuration_clear(&self) -> Option<bool> {
    self.configuration_clear
  }

  /// Whether the protection is true to itself (`json-output.md` section 7.3): without sample descriptions, no count,
  /// no entry and no declaration of the scope `sample_description`; the entries' indexes rising strictly, within the
  /// count when it is present, each entry checking its own index from 1 and its state; each declaration's index within
  /// the count; and at least one declaration once examined in full, since a stream examined in full that declares
  /// nothing has no protection (review of the third slice's first part). A `declared` entry needs no declaration of
  /// its index, which the retained-data limit can drop while it keeps the state (`api.md` section 6.3). The
  /// configuration's clarity agrees with the declarations, as the second review of that part asked, which read a
  /// declaration of the codec's private data beside a clear configuration: such a declaration covers the
  /// configuration, which is then protected, `false`, whatever else stays unknown, and a declaration whose scope
  /// was not read could cover it, which is then not clear. As the fourth review asked, which read a protection
  /// examined in full beside a scope that was not read, and description 1 kept as clear beside a declaration of
  /// description 1, a scope that was not read leaves the protection not examined in full, and a description kept as
  /// clear has no declaration: the protection holds both, so no limit explains the disagreement.
  #[cfg(feature = "serde")]
  fn check_form(&self) -> Result<(), &'static str> {
    use super::ProtectionScope;
    let within = |index: u64| self.sample_description_count.is_none_or(|count| index <= count);
    let without = !self.has_sample_descriptions
      && (self.sample_description_count.is_some()
        || !self.sample_descriptions.is_empty()
        || self
          .declarations
          .iter()
          .any(|declaration| matches!(declaration.scope(), ProtectionScope::SampleDescription)));
    let mut previous = 0;
    let entries_rise = self.sample_descriptions.iter().all(|entry| {
      let rises = entry.index() > previous && within(entry.index());
      previous = entry.index();
      rises
    });
    // A stream examined in full that declares nothing has no protection at all (`api.md` section 6.3).
    let declares = !self.fully_examined || !self.declarations.is_empty();
    let declarations_within = self
      .declarations
      .iter()
      .filter_map(ProtectionDeclaration::sample_description_index)
      .all(within);
    let scoped = |scope: &ProtectionScope| self.declarations.iter().any(|declaration| declaration.scope() == scope);
    let clarity = if scoped(&ProtectionScope::CodecPrivateData) {
      self.configuration_clear == Some(false)
    } else {
      !scoped(&ProtectionScope::Unread) || self.configuration_clear != Some(true)
    };
    // A scope that was not read was cut short, and a description kept as clear declares nothing (fourth review).
    let unread_fits = !self.fully_examined || !scoped(&ProtectionScope::Unread);
    let clear_fits = self
      .declarations
      .iter()
      .filter_map(ProtectionDeclaration::sample_description_index)
      .all(|index| {
        !matches!(
          self.sample_description_state(index),
          Some(SampleDescriptionState::Clear)
        )
      });
    let fits = entries_rise && declarations_within && declares && clarity && unread_fits && clear_fits;
    if !without && fits && has_its_next_encodings(&self.declarations) {
      Ok(())
    } else {
      Err(super::constants::PROTECTION_MESSAGE)
    }
  }
}

/// Whether each encryption of the settings of a next encoding can be of an encoding of its own whose own settings were
/// read. The orders are unique, and a reader undoes the encodings from the highest to the lowest (RFC 9559 section
/// 5.1.4.1.31.2), so no two of them are ahead of the same one, and the lowest alone has none behind it, which only
/// encodings that were read whole tell (the review of plan revision 318).
///
/// The settings of the encoding that one of them is ahead of are unreadable, so that one declares nothing, and each
/// declaration is of another encoding between its next one and the one that the declaration above it protects. So the
/// orders of the next ones leave one free between any two, and one below the least where an encoding has none next (that
/// of revision 319).
#[cfg(feature = "serde")]
fn has_its_next_encodings(declarations: &[ProtectionDeclaration]) -> bool {
  let is_meant = |own: &&ProtectionDeclaration| own.scope() == &super::ProtectionScope::EncodingSettings;
  let own = || declarations.iter().filter(is_meant);
  let with = |flag: Option<bool>| own().filter(|own| own.has_next_encoding() == flag).count();
  let mut orders: Vec<u64> = own().filter_map(ProtectionDeclaration::encoding_order).collect();
  orders.sort_unstable();
  let (last, unknown) = (with(Some(false)), with(None));
  let mut pairs = orders.iter().zip(orders.iter().skip(1));
  last <= 1
    && (last == 0 || (unknown == 0 && orders.first().is_none_or(|least| *least > 0)))
    && pairs.all(|(own, next)| next.saturating_sub(*own) > 1)
}

#[cfg(test)]
mod tests {
  use super::Protection;
  use crate::model::{ProtectionDeclaration, SampleDescriptionProtection, SampleDescriptionState};

  impl Protection {
    /// The protection of an ISO track whose first of two descriptions is protected and whose second is clear.
    pub(crate) fn sample() -> Protection {
      Protection {
        declarations: vec![ProtectionDeclaration::sample(1)],
        fully_examined: true,
        has_sample_descriptions: true,
        sample_description_count: Some(2),
        sample_descriptions: vec![
          SampleDescriptionProtection::sample(1, SampleDescriptionState::Declared),
          SampleDescriptionProtection::sample(2, SampleDescriptionState::Clear),
        ],
        configuration_clear: Some(true),
      }
    }

    /// The protection of a Matroska track whose blocks are encrypted and whose private data is clear: its format
    /// has no sample descriptions.
    pub(crate) fn matroska_sample() -> Protection {
      Protection {
        declarations: vec![ProtectionDeclaration::packets_sample()],
        fully_examined: true,
        has_sample_descriptions: false,
        sample_description_count: None,
        sample_descriptions: Vec::new(),
        configuration_clear: Some(true),
      }
    }
  }

  #[test]
  fn has_no_description_in_a_matroska_track() {
    let protection = Protection::matroska_sample();
    assert!(!protection.has_sample_descriptions());
    assert_eq!(protection.sample_description_count(), None);
    assert_eq!(protection.sample_descriptions(), []);
    assert!(
      protection
        .declarations()
        .iter()
        .all(|declaration| declaration.sample_description_index().is_none())
    );
    assert_eq!(protection.sample_description_state(1), None);
  }

  #[test]
  fn gives_the_state_of_each_description() {
    let protection = Protection::sample();
    assert_eq!(protection.declarations().len(), 1);
    assert!(protection.is_fully_examined());
    assert!(protection.has_sample_descriptions());
    assert_eq!(protection.sample_description_count(), Some(2));
    assert_eq!(protection.sample_descriptions().len(), 2);
    assert_eq!(protection.is_configuration_clear(), Some(true));
    assert_eq!(
      protection.sample_description_state(1),
      Some(&SampleDescriptionState::Declared)
    );
    assert_eq!(
      protection.sample_description_state(2),
      Some(&SampleDescriptionState::Clear)
    );
    assert_eq!(protection.sample_description_state(3), None);
    assert_eq!(protection.sample_description_state(0), None);
  }

  #[test]
  fn finds_each_entry_of_a_long_list() {
    let states = [SampleDescriptionState::Clear, SampleDescriptionState::Declared];
    let long = Protection {
      sample_description_count: Some(1_000),
      sample_descriptions: (1..=1_000)
        .filter(|index| index % 3 != 0)
        .map(|index| SampleDescriptionProtection::sample(index, states[usize::from(index % 2 == 0)].clone()))
        .collect(),
      ..Protection::sample()
    };
    for index in 1..=1_000 {
      let expected = match (index % 3, index % 2) {
        (0, _) => SampleDescriptionState::Unknown,
        (_, 0) => SampleDescriptionState::Declared,
        _ => SampleDescriptionState::Clear,
      };
      assert_eq!(long.sample_description_state(index), Some(&expected));
    }
    assert_eq!(long.sample_description_state(1_001), None);
  }

  #[test]
  fn leaves_a_description_unknown_that_was_not_kept() {
    let sparse = Protection {
      sample_descriptions: vec![SampleDescriptionProtection::sample(2, SampleDescriptionState::Clear)],
      fully_examined: false,
      configuration_clear: None,
      ..Protection::sample()
    };
    assert_eq!(
      sparse.sample_description_state(1),
      Some(&SampleDescriptionState::Unknown)
    );
    let uncounted = Protection {
      sample_description_count: None,
      ..sparse.clone()
    };
    assert_eq!(
      uncounted.sample_description_state(9),
      Some(&SampleDescriptionState::Unknown)
    );
    assert_eq!(uncounted.sample_description_state(0), None);
    let without_descriptions = Protection {
      declarations: Vec::new(),
      fully_examined: true,
      has_sample_descriptions: false,
      sample_description_count: None,
      sample_descriptions: Vec::new(),
      configuration_clear: Some(true),
    };
    assert!(!without_descriptions.has_sample_descriptions());
    assert_eq!(without_descriptions.sample_description_state(1), None);
  }

  #[test]
  fn keeps_a_declared_state_whose_declaration_was_dropped() {
    let dropped = Protection {
      declarations: Vec::new(),
      fully_examined: false,
      configuration_clear: None,
      ..Protection::sample()
    };
    assert_eq!(dropped.declarations(), []);
    assert!(!dropped.is_fully_examined());
    assert_eq!(
      dropped.sample_description_state(1),
      Some(&SampleDescriptionState::Declared)
    );
    assert_eq!(
      dropped.sample_description_state(2),
      Some(&SampleDescriptionState::Clear)
    );
  }

  #[test]
  fn knows_a_format_without_descriptions_before_examining_it() {
    let cut_short = Protection {
      declarations: Vec::new(),
      fully_examined: false,
      has_sample_descriptions: false,
      sample_description_count: None,
      sample_descriptions: Vec::new(),
      configuration_clear: None,
    };
    assert_eq!(cut_short.sample_description_state(1), None);
    assert_eq!(cut_short.sample_description_state(u64::MAX), None);
  }
}
