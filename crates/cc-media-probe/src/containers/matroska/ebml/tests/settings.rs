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

//! What nothing tells of a document is not its default (RFC 8794, sections 6.1 and 11.1.19), and what was found ahead
//! of damage or a cut stays found, as the review of plan revision 293 asked.

use cc_media_probe_testkit::builder::ebml::EbmlElement;

use super::support::{
  EBML, INFORMATION, SEGMENT, TAGS, TITLE, TRACK_ENTRY, TRACKS, VOID, bytes_of, header_of, header_with, outline,
  outline_passing,
};
use crate::Limits;

/// The Element IDs of `DocTypeVersion`, `DocTypeReadVersion`, `EBMLMaxSizeLength` and `DocTypeExtension`.
const VERSION: u32 = 0x4287;
const READ_VERSION: u32 = 0x4285;
const LONGEST_SIZE: u32 = 0x42F3;
const EXTENSION: u32 = 0x4281;

/// An element whose ID EBML does not allow, which no parent holds.
fn broken() -> EbmlElement {
  EbmlElement::new(0xFF, [0; 2])
}

/// A `Segment` whose one track has a `TrackNumber`, a `TrackTimestampScale`, a `StereoMode`, an `OldStereoMode` and a
/// `TrackOffset`, of which every version has the first and none the last.
fn segment() -> EbmlElement {
  let video = [EbmlElement::unsigned(0x53B8, 1), EbmlElement::unsigned(0x53B9, 1)];
  let children = [
    EbmlElement::unsigned(0xD7, 1),
    EbmlElement::new(0x0023_314F, 1_f32.to_be_bytes()),
    EbmlElement::master(0xE0, video),
    EbmlElement::new(0x537F, [1]),
  ];
  let tracks = EbmlElement::master(TRACKS, [EbmlElement::master(TRACK_ENTRY, children)]);
  EbmlElement::master(SEGMENT, [tracks])
}

/// How a walk of the document behind that header finds those elements, where it passes over `passed` unread.
fn standings(header: Option<EbmlElement>, passed: &[u32]) -> Vec<String> {
  let elements: Vec<EbmlElement> = header.into_iter().chain([segment()]).collect();
  let names = ["TrackNumber", "TrackTimestampScale", "StereoMode", "TrackOffset"];
  let is_one = |step: &String| names.iter().any(|name| step.contains(name));
  outline_passing(&bytes_of(&elements), &Limits::new(), passed)
    .into_iter()
    .filter(is_one)
    .collect()
}

const UNSETTLED: [&str; 5] = [
  "TrackNumber",
  "TrackTimestampScale unsettled",
  "StereoMode unsettled",
  "OldStereoMode unsettled",
  "(TrackOffset Obsolete)",
];
const OF_VERSION_FOUR: [&str; 5] = [
  "TrackNumber",
  "(TrackTimestampScale Obsolete)",
  "StereoMode",
  "(OldStereoMode Obsolete)",
  "(TrackOffset Obsolete)",
];
const OF_VERSION_ONE: [&str; 5] = [
  "TrackNumber",
  "TrackTimestampScale",
  "StereoMode newer",
  "OldStereoMode",
  "(TrackOffset Obsolete)",
];

/// The review's case is a `DocTypeVersion` of nine bytes, after which every element was held to version 1.
#[test]
fn holds_no_element_to_a_version_that_nothing_tells() {
  let four = || EbmlElement::unsigned(VERSION, 4);
  let with = |children: &[EbmlElement]| Some(header_with("matroska", children));
  for (what, header, passed, expected) in [
    (
      "nine bytes",
      with(&[EbmlElement::new(VERSION, [0; 9])]),
      &[][..],
      UNSETTLED,
    ),
    ("no version", with(&[EbmlElement::unsigned(VERSION, 0)]), &[], UNSETTLED),
    ("not read", with(&[four()]), &[VERSION], UNSETTLED),
    ("a header not read", with(&[four()]), &[EBML], UNSETTLED),
    ("no header", None, &[], UNSETTLED),
    ("damage ahead of it", with(&[broken(), four()]), &[], UNSETTLED),
    ("damage after it", with(&[four(), broken()]), &[], OF_VERSION_FOUR),
    // A default stands for what the header does not store and for what it stores without data.
    ("not stored", with(&[]), &[], OF_VERSION_ONE),
    ("no data", with(&[EbmlElement::new(VERSION, [])]), &[], OF_VERSION_ONE),
  ] {
    assert_eq!(standings(header, passed), expected, "{what}");
  }
  // The next document has its own.
  let faulty = header_with("matroska", &[EbmlElement::new(VERSION, [0; 9])]);
  let mut steps = outline(&[faulty, segment(), header_of(4), segment()]);
  steps.retain(|step| step.contains("StereoMode"));
  assert_eq!(
    steps,
    [
      "StereoMode unsettled",
      "OldStereoMode unsettled",
      "StereoMode",
      "(OldStereoMode Obsolete)"
    ]
  );
}

/// The review's case is a header of version 2 that asks a reader for version 4 ahead of a child with a broken ID. What
/// damage or a cut can have hidden, no warning is given by.
#[test]
fn tells_a_late_read_version_where_the_header_stated_both() {
  let (two, four) = (
    EbmlElement::unsigned(VERSION, 2),
    EbmlElement::unsigned(READ_VERSION, 4),
  );
  let told = |children: &[EbmlElement], cut: usize| {
    let bytes = bytes_of(&[header_with("webm", children)]);
    let steps = outline_passing(&bytes[..bytes.len() - cut], &Limits::new(), &[]);
    steps.contains(&"late read version at 0".to_owned())
  };
  let padding = EbmlElement::new(VOID, [0; 4]);
  for (what, children, cut, expected) in [
    ("damage", vec![two.clone(), four.clone(), broken()], 0, true),
    ("a cut", vec![two.clone(), four.clone(), padding.clone()], 2, true),
    // The review of plan revision 295: the cut lies in an element that is passed over, behind which the version can
    // stand.
    ("a cut without a version", vec![four.clone(), padding.clone()], 2, false),
    // The last value is cut, so that nothing tells it.
    ("a cut of the version", vec![four.clone(), two.clone()], 1, false),
    ("a cut of the one read", vec![two.clone(), four.clone()], 1, false),
    (
      "damage ahead of the version",
      vec![four.clone(), broken(), two.clone()],
      0,
      false,
    ),
    (
      "a cut ahead of the version",
      vec![four.clone(), padding, two.clone()],
      5,
      false,
    ),
    (
      "damage ahead of the one read",
      vec![two.clone(), broken(), four.clone()],
      0,
      false,
    ),
    (
      "a faulty version",
      vec![four.clone(), EbmlElement::new(VERSION, [0; 9])],
      0,
      false,
    ),
    (
      "a faulty one read",
      vec![two, EbmlElement::new(READ_VERSION, [0; 9])],
      0,
      false,
    ),
    // The version is 1 where the header ends without it.
    ("no version", vec![four], 0, true),
  ] {
    assert_eq!(told(&children, cut), expected, "{what}");
  }
}

/// The longest size of a header whose own is faulty is not known, so no element breaks it, and one that was stated
/// ahead of damage stands.
#[test]
fn holds_a_size_to_the_longest_one_that_the_header_states() {
  let title = EbmlElement::new(TITLE, "toy").with_size_length(2);
  let segment = EbmlElement::master(SEGMENT, [EbmlElement::master(INFORMATION, [title])]);
  let one = || EbmlElement::unsigned(LONGEST_SIZE, 1);
  for (children, is_long) in [
    (vec![one()], true),
    (vec![one(), broken()], true),
    (vec![broken(), one()], false),
    (vec![EbmlElement::new(LONGEST_SIZE, [0; 9])], false),
  ] {
    let last = outline(&[header_with("webm", &children), segment.clone()])
      .pop()
      .unwrap();
    assert_eq!(last.starts_with("long size at "), is_long, "{children:?} {last}");
  }
}

/// The review's case: two extensions of one name, which "MUST be unique within the EBML Header" (section 11.2.10). The
/// first name that repeats one is told, once for the file.
#[test]
fn tells_an_extension_whose_name_another_one_has() {
  let extension = |name: &str| {
    let children = [EbmlElement::new(0x4283, name), EbmlElement::unsigned(0x4284, 1)];
    EbmlElement::master(EXTENSION, children)
  };
  let told = |headers: &[EbmlElement], limits: &Limits| {
    let bytes = bytes_of(headers);
    let places = bytes.windows(2).enumerate().filter(|(_, bytes)| *bytes == [0x42, 0x83]);
    let places: Vec<usize> = places.map(|(place, _)| place).collect();
    let steps = outline_passing(&bytes, limits, &[]);
    let found = steps
      .iter()
      .find_map(|step| step.strip_prefix("repeated extension at "));
    found.map(|found| places.iter().position(|place| place.to_string() == found).unwrap())
  };
  let header = |names: &[&str]| {
    let extensions: Vec<EbmlElement> = names.iter().map(|name| extension(name)).collect();
    header_with("webm", &extensions)
  };
  let limits = Limits::new();
  for (names, expected) in [
    (&[][..], None),
    (&["a"], None),
    (&["a", "b"], None),
    (&["a", "a"], Some(1)),
    (&["a", "b", "c", "b", "a"], Some(3)),
    (&["b", "a", "a", "b"], Some(2)),
    (&["a", "a", "a"], Some(1)),
    // A name ends at its first null octet, and a letter of another case makes another.
    (&["a", "a\0b"], Some(1)),
    (&["a", "A"], None),
    // Two names that break the row are no name.
    (&["", ""], None),
  ] {
    assert_eq!(told(&[header(names)], &limits), expected, "{names:?}");
  }
  let segment = || EbmlElement::master(SEGMENT, []);
  let documents = [
    header(&["a"]),
    segment(),
    header(&["a"]),
    segment(),
    header(&["b", "b"]),
  ];
  assert_eq!(told(&documents, &limits), Some(3));
  let damaged = header_with("webm", &[extension("a"), extension("a"), broken()]);
  assert_eq!(told(&[damaged], &limits), Some(1));
  // The names wait in the working memory, and one that does not fit there stops nothing.
  let long = "a".repeat(4_096);
  let names = [long.as_str(), &long];
  assert_eq!(told(&[header(&names)], &limits), Some(1));
  let little = Limits::new().with_working_memory(4_096);
  assert_eq!(told(&[header(&names)], &little), None);
  let steps = outline_passing(&bytes_of(&[header(&names), segment()]), &little, &[]);
  assert_eq!(steps.last().unwrap(), "end");
}

/// What an element holds that it cannot is told of one that damage or a cut ended too, and what it lacks is not, since
/// nothing tells it.
#[test]
fn tells_what_it_found_in_an_element_that_it_could_not_walk_whole() {
  let tag = |last: EbmlElement| {
    let children = [
      EbmlElement::new(0x45A3, "TITLE"),
      EbmlElement::new(0x4487, "a"),
      EbmlElement::new(0x4485, [1]),
      last,
    ];
    let tag = EbmlElement::master(0x7373, [EbmlElement::master(0x67C8, children)]);
    EbmlElement::master(SEGMENT, [EbmlElement::master(TAGS, [tag])])
  };
  let steps = outline(&[tag(broken())]);
  assert_eq!(
    steps[7..],
    [
      "!Identifier SimpleTag",
      "/SimpleTag cut forbids TagBinary",
      "/Tag lacks Targets",
      "/Tags",
      "/Segment lacks Info",
      "end"
    ]
  );
  let bytes = bytes_of(&[tag(EbmlElement::new(VOID, [0; 4]))]);
  let steps = outline_passing(&bytes[..bytes.len() - 6], &Limits::new(), &[]);
  assert_eq!(
    steps[7..],
    [
      "/SimpleTag cut forbids TagBinary",
      "/Tag cut",
      "/Tags cut",
      "/Segment cut",
      "cut"
    ]
  );
  // An encoding of which a cut hides whether it has a compression.
  let encryption = EbmlElement::master(0x5035, []);
  let encodings = EbmlElement::master(0x6D80, [EbmlElement::master(0x6240, [encryption, broken()])]);
  let entry = EbmlElement::master(TRACK_ENTRY, [encodings]);
  let steps = outline(&[EbmlElement::master(SEGMENT, [EbmlElement::master(TRACKS, [entry])])]);
  let expected = "/ContentEncoding cut EncryptionEncoding ContentEncryption met";
  assert!(steps.contains(&expected.to_owned()), "{steps:?}");
}
