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

//! `DetailLists`, the three lists that every typed detail keeps beside its own fields (`api.md` section 11.3;
//! `json-output.md` section 8): the raw values of each conflict, the observed lower bounds and the values beyond the
//! exact range. Every kind holds them through this one type, so that each reads and writes them the same way (R36).

use super::{Conflict, ExactValue, ObservedBound, SharedDetails};

/// The three lists of a typed detail. Each is absent only while a reader has not read its member yet.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct DetailLists {
  /// The raw values of each conflict between sources.
  conflicts: Option<Vec<Conflict>>,
  /// The observed lower bounds of totals that were not established for the whole.
  observed_lower_bounds: Option<Vec<ObservedBound>>,
  /// The values beyond the exact range.
  exact_values: Option<Vec<ExactValue>>,
}

impl DetailLists {
  /// The lists of a detail that keeps `exact_values`, with no conflict and no observed lower bound.
  pub(crate) fn with_exact_values(exact_values: Vec<ExactValue>) -> DetailLists {
    let (conflicts, observed_lower_bounds) = (Some(Vec::new()), Some(Vec::new()));
    DetailLists {
      conflicts,
      observed_lower_bounds,
      exact_values: Some(exact_values),
    }
  }
}

impl SharedDetails for DetailLists {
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
impl DetailLists {
  /// The names of the three members, in the order written, which every known kind reads beside its own.
  pub(crate) const MEMBERS: &'static [&'static str] = &[
    super::constants::CONFLICTS_MEMBER,
    super::constants::OBSERVED_LOWER_BOUNDS_MEMBER,
    super::constants::EXACT_VALUES_MEMBER,
  ];

  /// The lists with no member read yet.
  pub(crate) fn unread() -> DetailLists {
    let (conflicts, observed_lower_bounds, exact_values) = (None, None, None);
    DetailLists {
      conflicts,
      observed_lower_bounds,
      exact_values,
    }
  }

  /// Reads `member` where it is one of the three, each once, and hands any other member back.
  pub(crate) fn read_member<'input, 'name, 'value, Members: serde::de::MapAccess<'input>>(
    &mut self,
    member: crate::form::Member<'name, 'value, Members>,
  ) -> Result<Option<crate::form::Member<'name, 'value, Members>>, Members::Error> {
    use super::constants::{CONFLICTS_MEMBER, EXACT_VALUES_MEMBER, OBSERVED_LOWER_BOUNDS_MEMBER};
    use super::read_once;
    match member.name {
      CONFLICTS_MEMBER => read_once(&mut self.conflicts, CONFLICTS_MEMBER, member).map(|()| None),
      OBSERVED_LOWER_BOUNDS_MEMBER => {
        read_once(&mut self.observed_lower_bounds, OBSERVED_LOWER_BOUNDS_MEMBER, member).map(|()| None)
      }
      EXACT_VALUES_MEMBER => {
        read_once(&mut self.exact_values, EXACT_VALUES_MEMBER, member)?;
        if has_two_of_a_field(self.exact_values()) {
          return Err(serde::de::Error::custom(super::constants::EXACT_TWICE_MESSAGE));
        }
        Ok(None)
      }
      _ => Ok(Some(member)),
    }
  }

  /// Whether each of the three was read, which every detail requires.
  pub(crate) fn is_whole(&self) -> bool {
    self.conflicts.is_some() && self.observed_lower_bounds.is_some() && self.exact_values.is_some()
  }

  /// Writes the three members.
  pub(crate) fn write<Map: serde::ser::SerializeMap>(&self, map: &mut Map) -> Result<(), Map::Error> {
    use super::constants::{CONFLICTS_MEMBER, EXACT_VALUES_MEMBER, OBSERVED_LOWER_BOUNDS_MEMBER};
    map.serialize_entry(CONFLICTS_MEMBER, self.conflicts())?;
    map.serialize_entry(OBSERVED_LOWER_BOUNDS_MEMBER, self.observed_lower_bounds())?;
    map.serialize_entry(EXACT_VALUES_MEMBER, self.exact_values())
  }
}

/// Within one detail record, the field path and the owner identify a single quantity.
#[cfg(feature = "serde")]
fn has_two_of_a_field(values: &[ExactValue]) -> bool {
  let mut seen = std::collections::HashSet::new();
  !values.iter().all(|exact| seen.insert((exact.field(), exact.owner())))
}

#[cfg(test)]
mod tests {
  #[cfg(feature = "serde")]
  use super::{ExactValue, has_two_of_a_field};

  #[cfg(feature = "serde")]
  #[test]
  fn standalone_format_details_distinguish_owners_in_the_same_list() {
    use crate::details::{FormatDetails, MatroskaDetails};
    use serde_json::json;

    let coordinate = |index: usize| {
      json!({
        "field":"future_coordinate", "owner":{"kind":"stream", "index":index, "chapter_path":[]},
        "stream":index, "numerator":"9007199254740992", "inputs":[]
      })
    };
    for kind in ["matroska", "webm"] {
      let mut details = json!({
        "kind":kind, "document_type":kind, "segment_families":[], "further_segments":[], "tracks":[],
        "conflicts":[], "observed_lower_bounds":[], "exact_values":[coordinate(0),coordinate(1)]
      });
      let read = serde_json::from_value::<FormatDetails>(details.clone()).unwrap();
      assert_eq!(serde_json::to_value(read).unwrap(), details);
      assert!(serde_json::from_value::<MatroskaDetails>(details.clone()).is_ok());
      details["exact_values"][1] = coordinate(0);
      assert!(serde_json::from_value::<FormatDetails>(details.clone()).is_err());
      assert!(serde_json::from_value::<MatroskaDetails>(details).is_err());
    }
  }

  #[cfg(feature = "serde")]
  #[test]
  fn mastering_display_coordinates_have_distinct_paths_for_one_stream() {
    // The red and green x coordinates from the review of revision 322, independent of their source.
    let coordinate = |field: &str, numerator: &str, denominator: &str| {
      serde_json::from_value::<ExactValue>(serde_json::json!({
        "field":field, "owner":{"kind":"stream", "index":0, "chapter_path":[]}, "stream":0,
        "numerator":numerator, "denominator":denominator, "inputs":[]
      }))
      .unwrap()
    };
    let red = coordinate(
      "mastering_display.red.x_coordinate",
      "5764607523034235",
      "9007199254740992",
    );
    let green = coordinate(
      "mastering_display.green.x_coordinate",
      "5404319552844595",
      "18014398509481984",
    );
    assert!(!has_two_of_a_field(&[red.clone(), green]));
    assert!(has_two_of_a_field(&[red.clone(), red]));
  }
}
