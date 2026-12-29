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

//! The walk over sound documents: what ends an element of unknown size, what an element says where it stands, and what
//! bounds the walk.

use cc_media_probe_testkit::builder::ebml::EbmlElement;

use super::support::{
  CLUSTER, DOCUMENT_TYPE, EBML, INFORMATION, SEGMENT, SIMPLE_BLOCK, TAGS, TIMESTAMP, TITLE, TRACK_ENTRY, TRACK_NUMBER,
  TRACKS, VOID, bytes_of, header_of, outline, outline_of, outline_passing,
};
use crate::Limits;

/// An EBML header whose `DocType` is "webm".
fn header() -> EbmlElement {
  EbmlElement::master(EBML, [EbmlElement::new(DOCUMENT_TYPE, "webm")])
}

/// A cluster of a timestamp and a block, of unknown size.
fn live_cluster() -> EbmlElement {
  let children = [
    EbmlElement::unsigned(TIMESTAMP, 0),
    EbmlElement::new(SIMPLE_BLOCK, [0x81, 0, 0, 0]),
  ];
  EbmlElement::master(CLUSTER, children).with_unknown_size(8)
}

/// Section 6.2 and table 5: a cluster ends where another, a Top-Level Element or a new document starts, or the input
/// ends, and so does the `Segment` where a document does. A global element and one that the schema does not have stay
/// inside.
#[test]
fn ends_an_element_of_unknown_size_where_one_starts_that_it_cannot_hold() {
  let segment = EbmlElement::master(SEGMENT, [live_cluster(), live_cluster()]).with_unknown_size(1);
  let strange = EbmlElement::new(0x4FFF, "?");
  let elements = [
    header_of(4),
    segment,
    EbmlElement::new(VOID, [0]),
    strange,
    EbmlElement::master(TAGS, []),
    header(),
  ];
  assert_eq!(
    outline(&elements),
    [
      "EBML",
      "DocType",
      "DocTypeVersion",
      "/EBML",
      "Segment",
      "Cluster",
      "Timestamp",
      "SimpleBlock",
      "/Cluster",
      "Cluster",
      "Timestamp",
      "SimpleBlock",
      "(Void Void)",
      "(0x4fff Unknown)",
      "/Cluster",
      "Tags",
      "/Tags lacks Tag",
      "/Segment lacks Info",
      "EBML",
      "DocType",
      "/EBML",
      "end",
      "empty document at 79",
    ]
  );
  // The input's end closes both, and one inside a `Segment` of a known size ends with it.
  let steps = outline(&[EbmlElement::master(SEGMENT, [live_cluster()]).with_unknown_size(2)]);
  assert_eq!(steps[4..], ["/Cluster", "/Segment lacks Info", "end"]);
  let steps = outline(&[EbmlElement::master(SEGMENT, [live_cluster()])]);
  assert_eq!(steps[4..], ["/Cluster", "/Segment lacks Info", "end"]);
}

/// Where the input ends inside an element of a known size, it was cut, and so was a header that it ends inside.
#[test]
fn tells_a_cut_from_an_end() {
  let bytes = bytes_of(&[header(), EbmlElement::master(SEGMENT, [live_cluster()])]);
  let walk = |length: usize| outline_passing(&bytes[..length], &Limits::new(), &[]).pop().unwrap();
  assert_eq!(walk(bytes.len()), "end");
  assert_eq!(walk(0), "end");
  assert_eq!(walk(5), "cut");
  assert_eq!(walk(6), "short 2");
  assert_eq!(walk(12), "empty document at 0");
  assert_eq!(walk(14), "short 4");
  assert_eq!(walk(17), "cut");
}

#[test]
fn passes_over_what_says_nothing_where_it_stands() {
  let number = |value| EbmlElement::unsigned(TRACK_NUMBER, value);
  let entry = EbmlElement::master(
    TRACK_ENTRY,
    [
      number(1),
      number(2),
      // A title belongs to `Info`, `TrackOffset` to no version, and `Emphasis` to one later than the document's.
      EbmlElement::new(TITLE, "toy"),
      EbmlElement::new(0x537F, [1]),
      EbmlElement::master(0xE1, [EbmlElement::unsigned(0x52F1, 1)]),
    ],
  );
  // A third `SeekHead` is one too many. A further `Tracks` is a copy, which `copies.rs` tests.
  let tracks = EbmlElement::master(TRACKS, [entry]);
  let seek = EbmlElement::master(0x114D_9B74, []);
  let children = [tracks, seek.clone(), seek.clone(), seek];
  let steps = outline_of(4, &[EbmlElement::master(SEGMENT, children)]);
  assert_eq!(
    steps[1..],
    [
      "Tracks",
      "TrackEntry",
      "TrackNumber",
      "(TrackNumber Repeated)",
      "(Title Misplaced)",
      "(TrackOffset Obsolete)",
      "Audio",
      "Emphasis newer",
      "/Audio",
      "/TrackEntry lacks TrackType CodecID TrackUID",
      "/Tracks",
      "SeekHead",
      "/SeekHead lacks Seek",
      "SeekHead",
      "/SeekHead lacks Seek",
      "(SeekHead Repeated)",
      "/Segment lacks Info",
      "end",
    ]
  );
}

/// What the text of RFC 9559 says beside its notes, as the review of plan revision 292 asked: a `ChapterTranslate`
/// needs a `SegmentFamily` (section 5.1.2.7), a `Segment` linked to another its own UUID (section 17), and a tag has a
/// text or bytes and never both (section 5.1.8.1.2.6).
#[test]
fn asks_for_the_children_that_the_text_makes_mandatory() {
  let names = [
    EbmlElement::new(0x4D80, "toy"),
    EbmlElement::new(0x5741, "toy"),
    EbmlElement::new(0x7BA9, "toy"),
  ];
  let translate = || {
    let children = [EbmlElement::new(0x69A5, [1]), EbmlElement::unsigned(0x69BF, 0)];
    EbmlElement::master(0x6924, children)
  };
  let uuid = |identifier: u32| EbmlElement::new(identifier, [1; 16]);
  let (family, own, previous, next) = (0x4444, 0x73A4, 0x003C_B923, 0x003E_B923);
  for (children, expected) in [
    (vec![], "/Info"),
    (vec![translate()], "/Info lacks SegmentFamily"),
    (vec![translate(), uuid(family)], "/Info"),
    (vec![uuid(family)], "/Info"),
    (vec![uuid(previous)], "/Info lacks SegmentUUID"),
    (vec![uuid(next)], "/Info lacks SegmentUUID"),
    (vec![uuid(own), uuid(previous), uuid(next)], "/Info"),
    (vec![translate(), uuid(next)], "/Info lacks SegmentFamily SegmentUUID"),
  ] {
    let information = EbmlElement::master(INFORMATION, [&names[..], &children].concat());
    let steps = outline(&[EbmlElement::master(SEGMENT, [information])]);
    assert!(steps.contains(&expected.to_owned()), "{expected}: {steps:?}");
  }
  let (text, bytes) = (EbmlElement::new(0x4487, "a"), EbmlElement::new(0x4485, [1]));
  for (values, expected) in [
    (vec![], "/SimpleTag"),
    (vec![text.clone()], "/SimpleTag"),
    (vec![bytes.clone()], "/SimpleTag"),
    (vec![bytes.clone(), text.clone()], "/SimpleTag forbids TagBinary"),
    (vec![text, bytes], "/SimpleTag forbids TagBinary"),
  ] {
    let tag = EbmlElement::master(0x67C8, [vec![EbmlElement::new(0x45A3, "TITLE")], values].concat());
    let tags = EbmlElement::master(TAGS, [EbmlElement::master(0x7373, [tag])]);
    let steps = outline(&[EbmlElement::master(SEGMENT, [tags])]);
    assert!(steps.contains(&expected.to_owned()), "{expected}: {steps:?}");
  }
}

/// What depends on a value is handed to what reads the parent, whether the element was met or not.
#[test]
fn hands_over_the_children_that_depend_on_a_value() {
  let projection = |children: &[EbmlElement]| {
    let video = EbmlElement::master(0xE0, [EbmlElement::master(0x7670, children)]);
    let entry = EbmlElement::master(TRACK_ENTRY, [video]);
    outline_of(
      4,
      &[EbmlElement::master(SEGMENT, [EbmlElement::master(TRACKS, [entry])])],
    )
  };
  let private = EbmlElement::new(0x7672, [0; 4]);
  for (children, met) in [(vec![], "not met"), (vec![private], "met")] {
    let expected = format!("/Projection Projection ProjectionPrivate {met}");
    assert!(projection(&children).contains(&expected), "{expected}");
  }
  let encoding = |children: &[EbmlElement]| {
    let encodings = EbmlElement::master(0x6D80, [EbmlElement::master(0x6240, children)]);
    let entry = EbmlElement::master(TRACK_ENTRY, [encodings]);
    outline(&[EbmlElement::master(SEGMENT, [EbmlElement::master(TRACKS, [entry])])])
  };
  let (compression, encryption) = (EbmlElement::master(0x5034, []), EbmlElement::master(0x5035, []));
  for (children, first, second) in [
    (vec![], "not met", "not met"),
    (vec![compression], "met", "not met"),
    (vec![encryption], "not met", "met"),
  ] {
    let expected = format!(
      "/ContentEncoding CompressionEncoding ContentCompression {first} EncryptionEncoding ContentEncryption {second}"
    );
    assert!(encoding(&children).contains(&expected), "{expected}");
  }
}

/// An implementation note supersedes `minOccurs` and `maxOccurs` (RFC 8794, section 11.1.10.1), as the review of plan
/// revision 291 asked: a child that another makes mandatory is missing beside it (RFC 9559, table 30), and what depends
/// on a value or on another parent is for what reads the parent to judge.
#[test]
fn asks_for_the_children_that_others_make_mandatory() {
  let atom = |children: &[EbmlElement]| {
    let own = [EbmlElement::unsigned(0x73C4, 1), EbmlElement::unsigned(0x91, 0)];
    EbmlElement::master(0xB6, [&own, children].concat())
  };
  let edition = EbmlElement::unsigned(0x6EBC, 1);
  let segment = EbmlElement::new(0x6E67, [1; 16]);
  let end = EbmlElement::unsigned(0x92, 1);
  for (children, expected) in [
    (vec![], "/ChapterAtom OrderedEdition ChapterTimeEnd not met"),
    (vec![end], "/ChapterAtom OrderedEdition ChapterTimeEnd met"),
    // A chapter that links an edition can lack its end, which what reads the edition knows (section 17.2.2).
    (
      vec![edition.clone()],
      "/ChapterAtom lacks ChapterSegmentUUID OrderedEdition ChapterTimeEnd not met",
    ),
    (
      vec![edition, segment],
      "/ChapterAtom OrderedEdition ChapterTimeEnd not met",
    ),
  ] {
    let editions = EbmlElement::master(0x45B9, [atom(&children)]);
    let steps = outline(&[EbmlElement::master(
      SEGMENT,
      [EbmlElement::master(0x1043_A770, [editions])],
    )]);
    assert!(steps.contains(&expected.to_owned()), "{steps:?}");
  }
  let settings = EbmlElement::master(0x47E7, []);
  let encryption = EbmlElement::master(0x5035, [EbmlElement::unsigned(0x47E1, 1), settings]);
  let encoding = EbmlElement::master(0x6D80, [EbmlElement::master(0x6240, [encryption])]);
  let entry = EbmlElement::master(TRACK_ENTRY, [encoding]);
  let steps = outline_of(
    4,
    &[EbmlElement::master(SEGMENT, [EbmlElement::master(TRACKS, [entry])])],
  );
  let condition = "AdvancedEncryptionStandard";
  let settings =
    format!("/ContentEncAESSettings lacks AESSettingsCipherMode {condition} AESSettingsCipherMode not met");
  assert!(steps.contains(&settings), "{steps:?}");
  assert!(
    steps.contains(&format!("/ContentEncryption {condition} ContentEncAESSettings met")),
    "{steps:?}"
  );
}

/// Elements nest in themselves as deep as the limit allows, past which one is passed over.
#[test]
fn goes_as_deep_as_the_nesting_depth_allows() {
  let nested = (0..5).fold(EbmlElement::new(0x45A3, "TITLE"), |inside, _| {
    EbmlElement::master(0x67C8, [inside])
  });
  let tag = EbmlElement::master(0x7373, [nested]);
  let bytes = bytes_of(&[EbmlElement::master(SEGMENT, [EbmlElement::master(TAGS, [tag])])]);
  let entered = |depth: u64| {
    let steps = outline_passing(&bytes, &Limits::new().with_nesting_depth(depth), &[]);
    assert_eq!(steps.last().unwrap(), "end");
    let is_too_deep = steps.contains(&"deep".to_owned());
    (steps.iter().filter(|step| *step == "SimpleTag").count(), is_too_deep)
  };
  // The `Segment`, `Tags` and `Tag` around five simple tags.
  assert_eq!(entered(8), (5, false));
  assert_eq!(entered(7), (5, true));
  assert_eq!(entered(4), (2, true));
  // One of unknown size that cannot be entered leaves nothing to go on at.
  let live = bytes_of(&[EbmlElement::master(SEGMENT, [live_cluster()]).with_unknown_size(1)]);
  let steps = outline_passing(&live, &Limits::new().with_nesting_depth(1), &[]);
  assert_eq!(steps, ["Segment", "Cluster", "deep", "/Segment cut", "ended"]);
  let steps = outline_passing(&live, &Limits::new().with_working_memory(1), &[]);
  assert_eq!(steps, ["Segment", "deep", "ended"]);
}

/// `Info` stands among the groups of the schema with other children than the `Segment`'s, which count apart.
#[test]
fn counts_the_children_of_each_parent_apart() {
  let information = || EbmlElement::master(INFORMATION, [EbmlElement::new(TITLE, "toy")]);
  let segment = || EbmlElement::master(SEGMENT, [information()]);
  let steps = outline(&[segment(), header(), segment()]);
  assert_eq!(steps.iter().filter(|step| *step == "Title").count(), 2);
}

/// Whatever the input ends inside is cut with all the elements around it, whether it is read, passed over unread, of no
/// use where it stands or deeper than the walk goes, as the review of plan revision 295 asked, which found a cut `Void`
/// leave its parent whole. The last one of each ends where its parents do.
#[test]
fn an_element_that_is_passed_over_is_cut_too() {
  let title = EbmlElement::new(TITLE, "toy");
  let padding = EbmlElement::new(VOID, [0; 3]);
  let misplaced = EbmlElement::unsigned(TRACK_NUMBER, 0x0102_0304);
  let limits = Limits::new();
  for (last, limits, passed, steps) in [
    (&title, limits.clone(), &[][..], &["Title"][..]),
    (&title, limits.clone(), &[TITLE], &["Title"]),
    (&padding, limits.clone(), &[], &["(Void Void)"]),
    (&misplaced, limits.clone(), &[], &["(TrackNumber Misplaced)"]),
  ] {
    let information = EbmlElement::master(INFORMATION, [last.clone()]);
    let bytes = bytes_of(&[EbmlElement::master(SEGMENT, [information])]);
    let walk = |length: usize| outline_passing(&bytes[..length], &limits, passed);
    let expected: Vec<&str> = [&["Segment", "Info"], steps, &["/Info cut", "/Segment cut", "cut"]].concat();
    assert_eq!(walk(bytes.len() - 1), expected);
    let whole = walk(bytes.len());
    assert_eq!(whole.last().unwrap(), "end", "{whole:?}");
    assert!(!whole.iter().any(|step| step.ends_with(" cut")), "{whole:?}");
  }
  let bytes = bytes_of(&[EbmlElement::master(
    SEGMENT,
    [EbmlElement::master(INFORMATION, [title])],
  )]);
  let limits = limits.with_nesting_depth(1);
  let steps = outline_passing(&bytes[..bytes.len() - 1], &limits, &[]);
  assert_eq!(steps, ["Segment", "Info", "deep", "/Segment cut", "cut"]);
}

/// The review of plan revision 296: a damaged child whose declared end is that of its header, both past the input's
/// end. What damage passes over is not known to be there, so the header is cut, and nothing it did not state is a
/// default.
#[test]
fn an_element_that_damage_passes_over_is_cut_too() {
  let bytes = [
    0x1A, 0x45, 0xDF, 0xA3, 0x92, 0x42, 0x82, 0x84, 0x77, 0x65, 0x62, 0x6D, 0x42, 0x85, 0x81, 0x04, 0x42, 0x81, 0x84,
    0x00,
  ];
  let expected = [
    "EBML",
    "DocType",
    "DocTypeReadVersion",
    "DocTypeExtension",
    "!Identifier DocTypeExtension",
    "/DocTypeExtension cut",
    "/EBML cut",
    "cut",
  ];
  assert_eq!(outline_passing(&bytes, &Limits::new(), &[]), expected);
  // With the three bytes that follow, the header is whole but for that child.
  let whole = outline_passing(&[&bytes[..], &[0; 3]].concat(), &Limits::new(), &[]);
  let told = [
    "/DocTypeExtension cut",
    "/EBML",
    "end",
    "late read version at 0",
    "empty document at 0",
  ];
  assert_eq!(whole[5..], told);
}
