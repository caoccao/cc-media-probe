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

//! `ToyDetails`, the typed details of the toy format of repository builds and fuzzing (`docs/design/toy-format.md`
//! section 5; plan section 7.2): only the three lists that every detail keeps, so that a toy report keeps a value
//! beyond the exact range as any format does (R24), as the maintainer chose at the review of plan Phase 3, task 6. No
//! published build has it.

use super::enumeration::SharedDetails;
use super::{Conflict, ExactValue, ObservedBound};

/// The typed details of the toy format: the conflicts, the observed lower bounds and the values beyond the exact
/// range, and nothing of its own. Only repository builds and fuzzing have it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[doc(hidden)]
pub struct ToyDetails {
  /// The conflicts, absent only while a reader has not read the member yet, as each list is.
  conflicts: Option<Vec<Conflict>>,
  observed_lower_bounds: Option<Vec<ObservedBound>>,
  exact_values: Option<Vec<ExactValue>>,
}

impl ToyDetails {
  /// The details that keep `exact_values`, with no conflict and no observed lower bound.
  pub(crate) fn of_exact_values(exact_values: Vec<ExactValue>) -> ToyDetails {
    let (conflicts, observed_lower_bounds) = (Some(Vec::new()), Some(Vec::new()));
    let exact_values = Some(exact_values);
    ToyDetails {
      conflicts,
      observed_lower_bounds,
      exact_values,
    }
  }
}

impl SharedDetails for ToyDetails {
  fn conflicts(&self) -> &[Conflict] {
    self.conflicts.as_deref().unwrap_or_default()
  }

  fn observed_lower_bounds(&self) -> &[ObservedBound] {
    self.observed_lower_bounds.as_deref().unwrap_or_default()
  }

  fn exact_values(&self) -> &[ExactValue] {
    self.exact_values.as_deref().unwrap_or_default()
  }
}

#[cfg(feature = "serde")]
impl super::DetailsKind for ToyDetails {
  const MEMBERS: &'static [&'static str] = &[
    super::constants::CONFLICTS_MEMBER,
    super::constants::OBSERVED_LOWER_BOUNDS_MEMBER,
    super::constants::EXACT_VALUES_MEMBER,
  ];

  fn unread() -> ToyDetails {
    let (conflicts, observed_lower_bounds, exact_values) = (None, None, None);
    ToyDetails {
      conflicts,
      observed_lower_bounds,
      exact_values,
    }
  }

  fn read_member<'input, Members: serde::de::MapAccess<'input>>(
    &mut self,
    member: crate::form::Member<'_, '_, Members>,
  ) -> Result<(), Members::Error> {
    use super::constants::{CONFLICTS_MEMBER, EXACT_VALUES_MEMBER, OBSERVED_LOWER_BOUNDS_MEMBER};
    match member.name {
      CONFLICTS_MEMBER => super::read_once(&mut self.conflicts, CONFLICTS_MEMBER, member),
      OBSERVED_LOWER_BOUNDS_MEMBER => {
        super::read_once(&mut self.observed_lower_bounds, OBSERVED_LOWER_BOUNDS_MEMBER, member)
      }
      _ => super::read_once(&mut self.exact_values, EXACT_VALUES_MEMBER, member),
    }
  }

  fn is_whole(&self) -> bool {
    self.conflicts.is_some() && self.observed_lower_bounds.is_some() && self.exact_values.is_some()
  }

  fn write_members<Map: serde::ser::SerializeMap>(&self, map: &mut Map) -> Result<(), Map::Error> {
    use super::constants::{CONFLICTS_MEMBER, EXACT_VALUES_MEMBER, OBSERVED_LOWER_BOUNDS_MEMBER};
    map.serialize_entry(CONFLICTS_MEMBER, self.conflicts())?;
    map.serialize_entry(OBSERVED_LOWER_BOUNDS_MEMBER, self.observed_lower_bounds())?;
    map.serialize_entry(EXACT_VALUES_MEMBER, self.exact_values())
  }
}

#[cfg(test)]
mod tests {
  use super::ToyDetails;
  use crate::details::{ExactValue, FormatDetails};

  /// The details of a toy report whose input states a length of 2^53.
  fn details() -> FormatDetails {
    let exact = ExactValue::of_whole_integer("size", 1 << 53, "length");
    FormatDetails::Toy(ToyDetails::of_exact_values(vec![exact]))
  }

  #[test]
  fn keeps_the_three_lists_of_every_detail() {
    let details = details();
    assert_eq!(details.as_str(), "toy");
    assert_eq!(details.conflicts(), []);
    assert_eq!(details.observed_lower_bounds(), []);
    assert_eq!(details.exact_values()[0].numerator(), "9007199254740992");
  }

  #[cfg(feature = "serde")]
  #[test]
  fn writes_its_kind_and_its_lists_and_reads_each_member_once() {
    let text = serde_json::to_string(&details()).unwrap();
    let written = concat!(
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"exact_values":[{"field":"size","#,
      r#""numerator":"9007199254740992","inputs":[{"name":"length","value":"9007199254740992"}]}]}"#,
    );
    assert_eq!(text, written);
    assert_eq!(serde_json::from_str::<FormatDetails>(&text).unwrap(), details());
    // The kind may come last, the members before it kept until it is read.
    let kind_last = r#"{"conflicts":[],"observed_lower_bounds":[],"exact_values":[],"kind":"toy"}"#;
    assert_eq!(
      serde_json::from_str::<FormatDetails>(kind_last).unwrap().exact_values(),
      []
    );
    let refused = [
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[]}"#,
      r#"{"kind":"toy","conflicts":[],"conflicts":[],"observed_lower_bounds":[],"exact_values":[]}"#,
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"exact_values":[{"field":"size","numerator":"5","inputs":[]}]}"#,
    ];
    for text in refused {
      assert!(serde_json::from_str::<FormatDetails>(text).is_err(), "{text}");
    }
  }
}
