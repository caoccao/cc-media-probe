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
//! section 5; plan section 7.2): the three lists that every detail keeps, so that a toy report keeps a value beyond
//! the exact range as any format does (R24), as the maintainer chose at the review of plan Phase 3, task 6, and the
//! titles whose bytes are not UTF-8, which G3.4 keeps undecoded, as the maintainer chose for plan Phase 3, task 12. No
//! published build has it. The list of titles came after the other three, so a toy details object that lacks it reads
//! as one without such a title, as `json-output.md` section 5.2 rules for a list that a later version adds, as the
//! review of that task asked.

use super::ToyUndecodedTitle;
use crate::details::SharedDetails;
use crate::details::{Conflict, ExactValue, ObservedBound};

/// The typed details of the toy format: the conflicts, the observed lower bounds and the values beyond the exact
/// range, and the titles whose bytes are not UTF-8. Only repository builds and fuzzing have it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[doc(hidden)]
pub struct ToyDetails {
  /// The conflicts, absent only while a reader has not read the member yet, as each list is.
  conflicts: Option<Vec<Conflict>>,
  observed_lower_bounds: Option<Vec<ObservedBound>>,
  exact_values: Option<Vec<ExactValue>>,
  undecoded_titles: Option<Vec<ToyUndecodedTitle>>,
}

impl ToyDetails {
  /// The titles whose bytes are not UTF-8, in walk order, each a title tag without a value (G3.4), with the offset of
  /// its element.
  #[must_use]
  pub fn undecoded_titles(&self) -> &[ToyUndecodedTitle] {
    self.undecoded_titles.as_deref().unwrap_or_default()
  }

  /// The details that keep `exact_values` and `undecoded_titles`, with no conflict and no observed lower bound.
  pub(crate) fn new(exact_values: Vec<ExactValue>, undecoded_titles: Vec<ToyUndecodedTitle>) -> ToyDetails {
    let (conflicts, observed_lower_bounds) = (Some(Vec::new()), Some(Vec::new()));
    let (exact_values, undecoded_titles) = (Some(exact_values), Some(undecoded_titles));
    ToyDetails {
      conflicts,
      observed_lower_bounds,
      exact_values,
      undecoded_titles,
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
impl crate::details::DetailsKind for ToyDetails {
  const MEMBERS: &'static [&'static str] = &[
    crate::details::constants::CONFLICTS_MEMBER,
    crate::details::constants::OBSERVED_LOWER_BOUNDS_MEMBER,
    crate::details::constants::EXACT_VALUES_MEMBER,
    crate::details::constants::UNDECODED_TITLES_MEMBER,
  ];

  fn unread() -> ToyDetails {
    let (conflicts, observed_lower_bounds, exact_values, undecoded_titles) = (None, None, None, None);
    ToyDetails {
      conflicts,
      observed_lower_bounds,
      exact_values,
      undecoded_titles,
    }
  }

  fn read_member<'input, Members: serde::de::MapAccess<'input>>(
    &mut self,
    member: crate::form::Member<'_, '_, Members>,
  ) -> Result<(), Members::Error> {
    use crate::details::constants::{
      CONFLICTS_MEMBER, EXACT_VALUES_MEMBER, OBSERVED_LOWER_BOUNDS_MEMBER, UNDECODED_TITLES_MEMBER,
    };
    use crate::details::read_once;
    match member.name {
      CONFLICTS_MEMBER => read_once(&mut self.conflicts, CONFLICTS_MEMBER, member),
      OBSERVED_LOWER_BOUNDS_MEMBER => read_once(&mut self.observed_lower_bounds, OBSERVED_LOWER_BOUNDS_MEMBER, member),
      EXACT_VALUES_MEMBER => read_once(&mut self.exact_values, EXACT_VALUES_MEMBER, member),
      _ => read_once(&mut self.undecoded_titles, UNDECODED_TITLES_MEMBER, member),
    }
  }

  /// The three lists of every detail are required, and the titles, which a toy details object of the revision before
  /// them lacks, are none where absent (`json-output.md` section 5.2).
  fn whole(mut self) -> Option<ToyDetails> {
    let whole = self.conflicts.is_some() && self.observed_lower_bounds.is_some() && self.exact_values.is_some();
    self.undecoded_titles.get_or_insert_with(Vec::new);
    whole.then_some(self)
  }

  fn write_members<Map: serde::ser::SerializeMap>(&self, map: &mut Map) -> Result<(), Map::Error> {
    use crate::details::constants::{
      CONFLICTS_MEMBER, EXACT_VALUES_MEMBER, OBSERVED_LOWER_BOUNDS_MEMBER, UNDECODED_TITLES_MEMBER,
    };
    map.serialize_entry(CONFLICTS_MEMBER, self.conflicts())?;
    map.serialize_entry(OBSERVED_LOWER_BOUNDS_MEMBER, self.observed_lower_bounds())?;
    map.serialize_entry(EXACT_VALUES_MEMBER, self.exact_values())?;
    map.serialize_entry(UNDECODED_TITLES_MEMBER, self.undecoded_titles())
  }
}

#[cfg(test)]
mod tests {
  use super::ToyDetails;
  use crate::details::{ExactValue, FormatDetails, ToyUndecodedTitle};

  /// The details of a toy report whose input states a length of 2^53 and a title `caf\xe9` at offset 24, which is not
  /// UTF-8.
  fn details() -> FormatDetails {
    let exact = ExactValue::of_whole_integer("size", 1 << 53, "length");
    let title = ToyUndecodedTitle::new(24, b"caf\xe9".to_vec());
    FormatDetails::Toy(ToyDetails::new(vec![exact], vec![title]))
  }

  #[test]
  fn keeps_the_three_lists_of_every_detail_and_the_undecoded_titles() {
    let details = details();
    assert_eq!(details.as_str(), "toy");
    assert_eq!(details.conflicts(), []);
    assert_eq!(details.observed_lower_bounds(), []);
    assert_eq!(details.exact_values()[0].numerator(), "9007199254740992");
    let FormatDetails::Toy(toy) = details else {
      panic!("{details:?}")
    };
    assert_eq!(toy.undecoded_titles()[0].text().data(), b"caf\xe9");
    assert_eq!(toy.undecoded_titles()[0].element_offset().offset(), 24);
  }

  #[cfg(feature = "serde")]
  #[test]
  fn writes_its_kind_and_its_lists_and_reads_each_member_once() {
    let text = serde_json::to_string(&details()).unwrap();
    let written = concat!(
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"exact_values":[{"field":"size","#,
      r#""numerator":"9007199254740992","inputs":[{"name":"length","value":"9007199254740992"}]}],"#,
      r#""undecoded_titles":[{"element_offset":{"source_identifier":"0","offset":24},"#,
      r#""text":{"encoding":{"kind":"utf8"},"data":"636166e9"}}]}"#,
    );
    assert_eq!(text, written);
    assert_eq!(serde_json::from_str::<FormatDetails>(&text).unwrap(), details());
    // The kind may come last, the members before it kept until it is read.
    let kind_last =
      r#"{"conflicts":[],"observed_lower_bounds":[],"exact_values":[],"undecoded_titles":[],"kind":"toy"}"#;
    assert_eq!(
      serde_json::from_str::<FormatDetails>(kind_last).unwrap().exact_values(),
      []
    );
    let title =
      r#"{"element_offset":{"source_identifier":"0","offset":24},"text":{"encoding":{"kind":"utf8"},"data":"e9"}}"#;
    let refused = [
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[]}"#,
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"undecoded_titles":[]}"#,
      r#"{"kind":"toy","conflicts":[],"conflicts":[],"observed_lower_bounds":[],"exact_values":[],"undecoded_titles":[]}"#,
      &format!(
        r#"{{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"exact_values":[],"undecoded_titles":[{title}],"undecoded_titles":[]}}"#
      ),
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"exact_values":[],"undecoded_titles":[{"element_offset":{"source_identifier":"0","offset":24},"text":{"encoding":{"kind":"utf8"},"data":""}}]}"#,
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"exact_values":[],"undecoded_titles":[{"encoding":{"kind":"utf8"},"data":"e9"}]}"#,
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"exact_values":[{"field":"size","numerator":"5","inputs":[]}]}"#,
    ];
    for text in refused {
      assert!(serde_json::from_str::<FormatDetails>(text).is_err(), "{text}");
    }
  }

  #[cfg(feature = "serde")]
  #[test]
  fn reads_the_details_of_the_revision_before_the_titles_as_none_kept() {
    // The review of plan Phase 3, task 12, found the three lists of the revision before refused once the titles were
    // required; a list that a later version adds is empty where a record lacks it (`json-output.md` section 5.2).
    let older = concat!(
      r#"{"kind":"toy","conflicts":[],"observed_lower_bounds":[],"exact_values":[{"field":"size","#,
      r#""numerator":"9007199254740992","inputs":[{"name":"length","value":"9007199254740992"}]}]}"#,
    );
    let read = serde_json::from_str::<FormatDetails>(older).unwrap();
    let exact = ExactValue::of_whole_integer("size", 1 << 53, "length");
    assert_eq!(read, FormatDetails::Toy(ToyDetails::new(vec![exact], Vec::new())));
    let written = serde_json::to_string(&read).unwrap();
    assert!(written.ends_with(r#""undecoded_titles":[]}"#), "{written}");
  }
}
