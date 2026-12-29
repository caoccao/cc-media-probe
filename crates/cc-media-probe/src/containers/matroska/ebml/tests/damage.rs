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

//! Damage, past which the walk goes on after the innermost element of a known size, as the maintainer chose at plan
//! Phase 5's first part.

use cc_media_probe_testkit::builder::ebml::EbmlElement;

use super::support::{
  CLUSTER, DOCUMENT_TYPE, EBML, INFORMATION, SEGMENT, TAGS, TIMESTAMP, TITLE, bytes_of, outline, outline_passing,
};
use crate::Limits;
use crate::containers::matroska::ebml::{Damage, Navigator, Step};
use crate::input::Budget;

/// An `Info` element over `broken` and a title that nothing reads after it, and `Tags` after both.
fn segment(broken: &[u8]) -> EbmlElement {
  let title = EbmlElement::new(TITLE, "toy").build().unwrap();
  let information = EbmlElement::new(INFORMATION, [broken, &title].concat());
  EbmlElement::master(SEGMENT, [information, EbmlElement::master(TAGS, [])])
}

/// The review of plan revision 307: an element whose ID was read holds what follows its header, however its size is
/// damaged, and one at the root says that a document starts there.
#[test]
fn gives_the_identifier_of_what_is_damaged_where_it_was_read() {
  let mut budget = Budget::new(&Limits::new());
  for (bytes, damage, identifier) in [
    (&[0x00, 0x81][..], Damage::Identifier, None),
    (&[0x1A, 0x45, 0xDF, 0xA3, 0x00], Damage::Size, Some(EBML)),
    (&[0x1A, 0x45, 0xDF, 0xA3, 0xFF], Damage::UnknownSize, Some(EBML)),
    (&[0xEC, 0xFF], Damage::UnknownSize, Some(0xEC)),
    (&[0x15, 0x49, 0xA9, 0x66, 0x80], Damage::Root, Some(INFORMATION)),
  ] {
    let mut navigator = Navigator::new(0);
    let Ok(Step::Damaged(damaged)) = navigator.take(&mut budget, bytes) else {
      panic!("no damage in {bytes:?}");
    };
    assert_eq!((damaged.damage, damaged.identifier), (damage, identifier));
  }
}

#[test]
fn passes_over_the_rest_of_the_parent_and_goes_on_after_it() {
  for (broken, damage) in [
    // No ID, one that a shorter form holds, no size, a size that only another element may leave unknown, and one past
    // the parent, whether its row is known or not.
    (&[0x00, 0x81, 0x00][..], "Identifier"),
    (&[0x40, 0x01, 0x81, 0x00], "Identifier"),
    (&[0xFF, 0x81, 0x00], "Identifier"),
    (&[0x7B, 0xA9, 0x00], "Size"),
    (&[0x7B, 0xA9, 0xFF], "UnknownSize"),
    (&[0x4F, 0xFF, 0xFF], "UnknownSize"),
    (&[0x7B, 0xA9, 0xC0], "Overrun"),
    (&[0x4F, 0xFF, 0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE], "Overrun"),
  ] {
    let damage = format!("!{damage} Info");
    let steps = outline(&[segment(broken)]);
    assert_eq!(
      steps,
      [
        "Segment",
        "Info",
        &damage,
        "/Info cut",
        "Tags",
        "/Tags lacks Tag",
        "/Segment",
        "end"
      ],
      "{broken:x?}"
    );
  }
}

/// A header needs more bytes than its parent has left, which no input can change.
#[test]
fn finds_a_header_that_its_parent_cuts() {
  for rest in [
    &[0xEC][..],
    &[0x4D],
    &[0x4D, 0x80],
    &[0xEC, 0x40],
    &[0x15, 0x49, 0xA9, 0x66, 0x10, 0x00],
  ] {
    let information = EbmlElement::new(INFORMATION, rest);
    let steps = outline(&[EbmlElement::master(
      SEGMENT,
      [information, EbmlElement::master(TAGS, [])],
    )]);
    assert_eq!(steps[2..5], ["!Overrun Info", "/Info cut", "Tags"], "{rest:x?}");
  }
}

/// An ID of zero, and one whose bits are all set, are no ID (RFC 8794, section 5), as the test kit writes them for an
/// element (the review of plan revision 297, whose element of the first had been an empty one of another ID).
#[test]
fn an_element_of_no_identifier_is_damage() {
  for identifier in [0, 0xFF] {
    let broken = EbmlElement::new(identifier, [0x80]);
    let steps = outline(&[EbmlElement::master(SEGMENT, [broken])]);
    assert_eq!(
      steps,
      ["Segment", "!Identifier Segment", "/Segment cut", "end"],
      "{identifier}"
    );
  }
}

/// Damage right in the `Segment`, or in a cluster of unknown size inside it, passes over the rest of the `Segment`,
/// after which a further document can stand. Where no element around has a known size, the walk ends.
#[test]
fn ends_the_segment_or_the_walk_where_no_other_parent_has_a_size() {
  let broken = EbmlElement::new(0xFF, [0x00, 0x00]);
  let cluster = EbmlElement::master(CLUSTER, [EbmlElement::unsigned(TIMESTAMP, 0), broken]).with_unknown_size(1);
  let header = EbmlElement::master(EBML, [EbmlElement::new(DOCUMENT_TYPE, "webm")]);
  let known = EbmlElement::master(SEGMENT, [cluster.clone()]);
  let steps = outline(&[known, header, EbmlElement::master(SEGMENT, [])]);
  assert_eq!(
    steps,
    [
      "Segment",
      "Cluster",
      "Timestamp",
      "!Identifier Segment",
      "/Cluster cut",
      "/Segment cut",
      "EBML",
      "DocType",
      "/EBML",
      "Segment",
      "/Segment lacks Info",
      "end"
    ]
  );
  let steps = outline(&[EbmlElement::master(SEGMENT, [cluster]).with_unknown_size(1)]);
  assert_eq!(
    steps,
    [
      "Segment",
      "Cluster",
      "Timestamp",
      "!Identifier nothing",
      "/Cluster cut",
      "/Segment cut",
      "ended"
    ]
  );
}

/// The root of a document holds an EBML header, a `Segment` and `Void` elements alone.
#[test]
fn ends_the_walk_at_anything_else_at_the_root() {
  for element in [
    EbmlElement::new(TITLE, "toy"),
    EbmlElement::new(0x4FFF, "?"),
    EbmlElement::master(CLUSTER, []),
  ] {
    assert_eq!(outline(&[element]), ["!Root nothing", "ended"]);
  }
  let steps = outline_passing(b"RIFF", &Limits::new(), &[]);
  assert_eq!(steps, ["!Root nothing", "ended"]);
  // One that ends past the largest offset, which no input holds.
  let bytes = [
    &bytes_of(&[EbmlElement::new(0xEC, [])])[..1],
    &[0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE],
  ]
  .concat();
  assert_eq!(outline_passing(&bytes, &Limits::new(), &[]), ["(Void Void)", "cut"]);
}
