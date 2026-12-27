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

//! The schema's tables: their order, their shape, what the registry of Element IDs has of them, and how an element
//! stands in a document of each version.

use std::collections::{HashMap, HashSet};

use super::constants::{EBML_HEADER, OPTIONAL, SEGMENT};
use super::definition::{Legacy, element};
use super::tables::GROUPS;
use super::{Allowed, Condition, DefaultValue, Definition, ElementType, GLOBAL, ROOT, Standing, children, find};

/// Every row.
fn rows() -> impl Iterator<Item = &'static Definition> {
  GROUPS.iter().flat_map(|group| group.iter())
}

/// The row with that name.
fn named(name: &str) -> &'static Definition {
  rows()
    .find(|row| row.name == name)
    .unwrap_or_else(|| panic!("no element {name}"))
}

#[test]
fn stands_in_the_order_of_the_identifiers_which_no_two_rows_share() {
  for group in GROUPS {
    assert!(group.is_sorted_by_key(|row| row.identifier), "{}", group[0].name);
    // A master element counts its children by a bit for each place of their group.
    assert!(group.len() <= 64, "{}", group[0].name);
  }
  let identifiers: HashSet<u32> = rows().map(|row| row.identifier).collect();
  let names: HashSet<&str> = rows().map(|row| row.name).collect();
  assert_eq!((identifiers.len(), names.len()), (rows().count(), rows().count()));
}

/// The element schema has 260 elements besides the two of the EBML header that it narrows. The registry "Matroska
/// Element IDs" (`iana-matroska`) has all of them but these ten, which the schema gained after RFC 9559 filled it, or
/// which that document left out. RFC 8794 gives the other 13, 11 of the EBML header and the two global ones.
#[test]
fn has_every_element_of_the_registry_and_ten_that_the_schema_has_besides() {
  assert_eq!(rows().count(), 260 + 11 + 2);
  let of_the_document = |row: &&Definition| row.parent != GLOBAL && row.name != "EBML" && !of_the_header(row);
  assert_eq!(rows().filter(of_the_document).count(), 250 + 10);
  for (name, identifier) in [
    ("Emphasis", 0x52F1),
    ("EditionFlagHidden", 0x45BD),
    ("EditionDisplay", 0x4520),
    ("EditionString", 0x4521),
    ("EditionLanguageIETF", 0x45E4),
    ("ChapterFlagEnabled", 0x4598),
    ("ChapterSkipType", 0x4588),
    ("ChapterTrack", 0x8F),
    ("ChapterTrackUID", 0x89),
    ("TagBlockAddIDValue", 0x63C7),
  ] {
    assert_eq!(named(name).identifier, identifier, "{name}");
  }
}

/// Whether the row's parents lead to the EBML header.
fn of_the_header(row: &Definition) -> bool {
  let mut parent = row.parent;
  while let Some(entry) = find(parent) {
    if parent == EBML_HEADER {
      return true;
    }
    parent = entry.definition.parent;
  }
  false
}

#[test]
fn holds_each_element_in_a_master_element_whose_children_stand_in_one_group() {
  let mut groups: HashMap<u32, HashSet<usize>> = HashMap::new();
  for (index, group) in GROUPS.iter().enumerate() {
    for row in *group {
      groups.entry(row.parent).or_default().insert(index);
      if row.parent != ROOT && row.parent != GLOBAL {
        let parent = find(row.parent).unwrap().definition;
        assert_eq!(parent.element_type, ElementType::Master, "{}", row.name);
        assert_ne!(parent.identifier, row.identifier, "{}", row.name);
      }
    }
  }
  groups.remove(&ROOT);
  assert!(groups.values().all(|groups| groups.len() == 1));
  // The rows that a row's parents lead to end at the root.
  for row in rows().filter(|row| row.parent != GLOBAL) {
    let mut parent = row.parent;
    let steps = std::iter::from_fn(|| {
      let entry = find(parent)?;
      parent = entry.definition.parent;
      Some(())
    });
    assert!(steps.take(10).count() < 10, "{}", row.name);
    assert_eq!(parent, ROOT, "{}", row.name);
  }
}

#[test]
fn lets_the_segment_and_a_cluster_be_of_unknown_size_and_two_elements_nest_in_themselves() {
  let with = |has: fn(&Definition) -> bool| {
    let mut names: Vec<&str> = rows().filter(|row| has(row)).map(|row| row.name).collect();
    names.sort_unstable();
    names
  };
  assert_eq!(with(|row| row.can_have_unknown_size), ["Cluster", "Segment"]);
  assert_eq!(with(|row| row.nests_in_itself), ["ChapterAtom", "SimpleTag"]);
  assert_eq!(with(|row| row.is_recurring), ["Chapters", "Info", "Tracks"]);
  assert_eq!(with(|row| row.occurrence.most == Some(2)), ["SeekHead"]);
}

/// The default of the row that is a value of its own.
fn literal(row: &Definition) -> Option<DefaultValue> {
  row
    .default
    .filter(|default| !matches!(default, DefaultValue::Derived(_)))
}

/// A default and the values allowed are of the row's type, and a default is one of those.
#[test]
fn gives_defaults_and_values_of_each_element_s_type() {
  for row in rows() {
    let fits = matches!(
      (row.element_type, row.default),
      (_, None)
        | (
          ElementType::Unsigned | ElementType::Float,
          Some(DefaultValue::Derived(_))
        )
        | (ElementType::Unsigned, Some(DefaultValue::Unsigned(_)))
        | (ElementType::Signed, Some(DefaultValue::Signed(_)))
        | (ElementType::Float, Some(DefaultValue::Float(_)))
        | (
          ElementType::Text | ElementType::UnicodeText,
          Some(DefaultValue::Text(_))
        )
    );
    let allows = match (row.allowed, row.element_type) {
      (Allowed::Every, _)
      | (Allowed::Length(_) | Allowed::SegmentIdentifier, ElementType::Binary)
      | (Allowed::NotEmpty, ElementType::Text) => true,
      (Allowed::Integers(least, most), ElementType::Unsigned) => {
        let is_among = |default| matches!(default, DefaultValue::Unsigned(value) if (least..=most).contains(&value));
        literal(row).is_none_or(is_among)
      }
      (Allowed::OneOf(values), ElementType::Unsigned) => {
        let is_among = |default| matches!(default, DefaultValue::Unsigned(value) if values.contains(&value));
        values.is_sorted() && literal(row).is_none_or(is_among)
      }
      (Allowed::Floats(least, most), ElementType::Float) => {
        let is_among = |default| matches!(default, DefaultValue::Float(value) if (least..=most).contains(&value));
        literal(row).is_none_or(is_among)
      }
      (Allowed::Positive, ElementType::Float) => {
        literal(row).is_none_or(|default| matches!(default, DefaultValue::Float(value) if value > 0.0))
      }
      _ => false,
    };
    assert!(fits && allows, "{row:?}");
  }
}

/// Rows as their specifications have them, one or more of each group.
#[test]
fn reads_as_the_specifications_do() {
  let scale = named("TimestampScale");
  assert_eq!((scale.identifier, scale.parent), (0x002A_D7B1, 0x1549_A966));
  assert_eq!(scale.default, Some(DefaultValue::Unsigned(1_000_000)));
  assert_eq!(scale.allowed, Allowed::Integers(1, u64::MAX));
  assert!(scale.is_mandatory());
  assert_eq!(named("SamplingFrequency").default, Some(DefaultValue::Float(8_000.0)));
  assert_eq!(named("Language").default, Some(DefaultValue::Text("eng")));
  assert_eq!(named("TrackOffset").default, Some(DefaultValue::Signed(0)));
  assert_eq!(named("SegmentUUID").allowed, Allowed::SegmentIdentifier);
  assert_eq!(named("SegmentFamily").allowed, Allowed::Length(16));
  assert_eq!(named("ProjectionPosePitch").allowed, Allowed::Floats(-90.0, 90.0));
  assert_eq!(named("Duration").allowed, Allowed::Positive);
  assert_eq!(named("BlockAddIDValue").allowed, Allowed::Integers(2, u64::MAX));
  assert_eq!(named("EBMLMaxIDLength").allowed, Allowed::Integers(4, 4));
  assert_eq!(named("DocType").allowed, Allowed::NotEmpty);
  assert!(!named("Cues").is_mandatory());
  assert_eq!(find(0xBF).unwrap().definition.name, "CRC-32");
  assert_eq!(find(0), None);
  assert_eq!(find(0x4285_0000), None);
  let top: Vec<&str> = children(SEGMENT).map(|child| child.definition.name).collect();
  assert_eq!(
    top,
    [
      "Chapters",
      "SeekHead",
      "Tags",
      "Info",
      "Tracks",
      "Attachments",
      "Cues",
      "Cluster"
    ]
  );
}

/// The implementation notes that supersede a default or an occurrence, and what the text of RFC 9559 and of the element
/// schema says of an occurrence, as the review of plan revision 292 asked. The note of `Cues` alone is none of them,
/// since it says "SHOULD" of a file that is no live stream.
#[test]
fn has_the_defaults_and_the_occurrences_of_the_implementation_notes() {
  let derived = rows().filter(|row| matches!(row.default, Some(DefaultValue::Derived(_))));
  let mut derived: Vec<&str> = derived.map(|row| row.name).collect();
  derived.sort_unstable();
  assert_eq!(
    derived,
    [
      "BlockDuration",
      "DisplayHeight",
      "DisplayWidth",
      "OutputSamplingFrequency"
    ]
  );
  let mut conditions: Vec<(&str, Condition)> = rows().filter_map(|row| Some((row.name, row.condition?))).collect();
  conditions.sort_unstable_by_key(|(name, _)| *name);
  assert_eq!(
    conditions,
    [
      ("AESSettingsCipherMode", Condition::AdvancedEncryptionStandard),
      ("BlockDuration", Condition::DefaultDuration),
      ("ChapterSegmentUUID", Condition::Beside(&[0x6EBC])),
      ("ChapterSkipType", Condition::OuterSkipType),
      ("ChapterTimeEnd", Condition::OrderedEdition),
      ("ContentCompression", Condition::CompressionEncoding),
      ("ContentEncAESSettings", Condition::AdvancedEncryptionStandard),
      ("ContentEncryption", Condition::EncryptionEncoding),
      ("ProjectionPrivate", Condition::Projection),
      ("ReferenceBlock", Condition::UnknownReference),
      ("SegmentFamily", Condition::Beside(&[0x6924])),
      ("SegmentUUID", Condition::Beside(&[0x3C_B923, 0x3E_B923])),
      ("TagBinary", Condition::NotBeside(0x4487)),
      ("UncompressedFourCC", Condition::UncompressedVideo),
    ]
  );
  // Each of those that stand beside another is one of the same parent.
  for (name, others) in [
    ("ChapterSegmentUUID", &["ChapterSegmentEditionUID"][..]),
    ("SegmentFamily", &["ChapterTranslate"]),
    ("SegmentUUID", &["PrevUUID", "NextUUID"]),
    ("TagBinary", &["TagString"]),
  ] {
    let row = named(name);
    let identifiers = match row.condition.unwrap() {
      Condition::Beside(identifiers) => identifiers.to_vec(),
      Condition::NotBeside(identifier) => vec![identifier],
      other => panic!("{other:?}"),
    };
    let found = identifiers
      .iter()
      .map(|identifier| find(*identifier).unwrap().definition);
    let found: Vec<(&str, u32)> = found.map(|other| (other.name, other.parent)).collect();
    let expected: Vec<(&str, u32)> = others.iter().map(|other| (*other, row.parent)).collect();
    assert_eq!(found, expected, "{name}");
  }
}

#[test]
fn stands_by_the_version_of_the_document() {
  use Standing::{Legacy, Newer, Obsolete, Present, Unsettled};
  for (name, standings, unknown) in [
    ("TrackNumber", [Present, Present, Present, Present, Present], Present),
    ("SimpleBlock", [Newer, Present, Present, Present, Present], Unsettled),
    ("StereoMode", [Newer, Legacy, Present, Present, Present], Unsettled),
    (
      "OldStereoMode",
      [Present, Present, Obsolete, Obsolete, Obsolete],
      Unsettled,
    ),
    (
      "TrackTimestampScale",
      [Present, Present, Present, Obsolete, Obsolete],
      Unsettled,
    ),
    ("Emphasis", [Newer, Newer, Newer, Newer, Present], Unsettled),
    // An element of a draft, which no version has.
    (
      "SilentTracks",
      [Obsolete, Obsolete, Obsolete, Obsolete, Obsolete],
      Obsolete,
    ),
    ("DocTypeVersion", [Present, Present, Present, Present, Present], Present),
  ] {
    let versions = [1, 2, 3, 4, 5].map(|version| named(name).standing(Some(version)));
    assert_eq!(versions, standings, "{name}");
    assert_eq!(named(name).standing(None), unknown, "{name}");
  }
  // Without a version, an element stands as in every one, where all of them agree.
  for row in rows() {
    let standings = [1, 2, 3, 4, 5, 6].map(|version| row.standing(Some(version)));
    let is_settled = standings.iter().all(|standing| *standing == standings[0]);
    let expected = if is_settled { standings[0] } else { Unsettled };
    assert_eq!(row.standing(None), expected, "{}", row.name);
  }
}

/// One element had other values in an earlier version (RFC 9559, section 18.10), which its own cover, so that a
/// document whose version is not known loses none.
#[test]
fn has_the_values_of_the_version_that_stored_others() {
  let older: Vec<&Definition> = rows().filter(|row| row.legacy.is_some()).collect();
  let [stereo] = older[..] else { panic!("{older:?}") };
  assert_eq!(stereo.name, "StereoMode");
  let values = named("OldStereoMode").allowed;
  assert_eq!(
    (stereo.legacy.unwrap().version, stereo.legacy.unwrap().allowed),
    (2, values)
  );
  assert_eq!(stereo.allowed_as(Standing::Legacy), values);
  for standing in [Standing::Present, Standing::Newer, Standing::Unsettled] {
    assert_eq!(stereo.allowed_as(standing), Allowed::Every, "{standing:?}");
  }
}

/// The tables are built as the library is compiled, so a test alone runs what builds a row: each part of one that a row
/// can state, and no other changed by it.
#[test]
fn builds_a_row_of_what_it_states() {
  let bare = || element(0x81, "Bare", SEGMENT, ElementType::Unsigned, OPTIONAL);
  let row = bare();
  assert_eq!((row.identifier, row.name, row.parent), (0x81, "Bare", SEGMENT));
  assert_eq!((row.element_type, row.occurrence), (ElementType::Unsigned, OPTIONAL));
  assert_eq!((row.default, row.condition, row.legacy), (None, None, None));
  assert_eq!(
    (row.allowed, row.first_version, row.last_version),
    (Allowed::Every, 1, None)
  );
  assert!(!row.can_have_unknown_size && !row.nests_in_itself && !row.is_recurring);
  let default = Some(DefaultValue::Unsigned(3));
  let values = Allowed::Integers(0, 3);
  let condition = Some(Condition::Projection);
  let legacy = Some(Legacy {
    version: 2,
    allowed: values,
  });
  for (built, expected) in [
    (
      bare().with_default(DefaultValue::Unsigned(3)),
      Definition { default, ..row },
    ),
    (
      bare().depending_on(Condition::Projection),
      Definition { condition, ..row },
    ),
    (bare().allowing(values), Definition { allowed: values, ..row }),
    (
      bare().since(3),
      Definition {
        first_version: 3,
        ..row
      },
    ),
    (bare().with_other_values_in(2, values), Definition { legacy, ..row }),
    (
      bare().until(2),
      Definition {
        last_version: Some(2),
        ..row
      },
    ),
    (
      bare().of_unknown_size(),
      Definition {
        can_have_unknown_size: true,
        ..row
      },
    ),
    (
      bare().nesting_in_itself(),
      Definition {
        nests_in_itself: true,
        ..row
      },
    ),
    (
      bare().recurring(),
      Definition {
        is_recurring: true,
        ..row
      },
    ),
  ] {
    assert_eq!(built, expected);
    assert_ne!(built, row);
  }
}
