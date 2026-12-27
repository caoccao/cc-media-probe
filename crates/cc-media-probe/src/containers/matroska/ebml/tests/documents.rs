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

//! What a document's header says of its elements, the version of its type and the longest size, each for that document
//! alone (RFC 8794, sections 9, 11.2.5 and 11.2.7), and what a walk costs.

use cc_media_probe_testkit::builder::ebml::EbmlElement;

use super::support::{
  DOCUMENT_TYPE, EBML, INFORMATION, SEGMENT, TITLE, TRACK_ENTRY, TRACKS, VOID, bytes_of, header_of, header_with,
  outline, outline_of, outline_passing,
};
use crate::Limits;

/// A `Segment` whose one track has a `TrackTimestampScale`, a `StereoMode` and an `OldStereoMode`.
fn segment() -> EbmlElement {
  let video = [EbmlElement::unsigned(0x53B8, 1), EbmlElement::unsigned(0x53B9, 1)];
  let scale = EbmlElement::new(0x0023_314F, 1_f32.to_be_bytes());
  let entry = EbmlElement::master(TRACK_ENTRY, [scale, EbmlElement::master(0xE0, video)]);
  EbmlElement::master(SEGMENT, [EbmlElement::master(TRACKS, [entry])])
}

/// The three elements of that track, as a walk finds them.
fn found(steps: &[String]) -> Vec<&str> {
  let names = ["TrackTimestampScale", "StereoMode"];
  let is_one = |step: &&String| names.iter().any(|name| step.contains(name));
  steps.iter().filter(is_one).map(String::as_str).collect()
}

/// Version 2 stored `StereoMode` with other values (RFC 9559, section 18.10), so it breaks no rule of that version, as
/// the review of plan revision 290 found it reported.
#[test]
fn reads_an_element_by_the_version_that_the_document_states() {
  for (version, expected) in [
    (1, ["TrackTimestampScale", "StereoMode newer", "OldStereoMode"]),
    (2, ["TrackTimestampScale", "StereoMode legacy", "OldStereoMode"]),
    (3, ["TrackTimestampScale", "StereoMode", "(OldStereoMode Obsolete)"]),
    (
      4,
      [
        "(TrackTimestampScale Obsolete)",
        "StereoMode",
        "(OldStereoMode Obsolete)",
      ],
    ),
  ] {
    assert_eq!(found(&outline_of(version, &[segment()])), expected, "{version}");
  }
}

/// The review's case: a document that states no version after one that states 4 has version 1.
#[test]
fn starts_each_document_with_its_own_version() {
  let unstated = EbmlElement::master(EBML, [EbmlElement::new(DOCUMENT_TYPE, "matroska")]);
  let steps = outline(&[header_of(4), segment(), unstated, segment()]);
  let of_the_second = ["TrackTimestampScale", "StereoMode newer", "OldStereoMode"];
  assert_eq!(found(&steps)[3..], of_the_second);
}

/// The review's case: a document whose sizes have at most one byte, and an element whose size has two. It is read, and
/// the first of them is told for the file. The header's own elements are none of the document's.
#[test]
fn tells_the_first_size_that_is_longer_than_its_document_allows() {
  let header = |longest: Option<u64>| {
    let longest = longest.map(|longest| EbmlElement::unsigned(0x42F3, longest));
    let kind = EbmlElement::new(DOCUMENT_TYPE, "webm").with_size_length(3);
    EbmlElement::master(EBML, longest.into_iter().chain([kind]).collect::<Vec<_>>()).with_size_length(4)
  };
  let segment = |length: u32| {
    let title = EbmlElement::new(TITLE, "toy").with_size_length(length);
    EbmlElement::master(SEGMENT, [EbmlElement::master(INFORMATION, [title])])
  };
  for (longest, length, is_long) in [
    (Some(1), 1, false),
    (Some(1), 2, true),
    (Some(4), 4, false),
    (Some(4), 5, true),
    (None, 8, false),
    // One that no document may state, which says nothing (RFC 9559, section 4.3).
    (Some(9), 8, false),
  ] {
    let elements = [header(longest), segment(length)];
    let steps = outline(&elements);
    let end = steps.len().saturating_sub(usize::from(is_long)).saturating_sub(1);
    assert_eq!(steps[end], "end", "{longest:?} {length}");
    assert!(steps.contains(&"Title".to_owned()), "{longest:?} {length}");
    if is_long {
      let title = bytes_of(&elements).len() - 3 - usize::try_from(length).unwrap() - 2;
      assert_eq!(steps.last().unwrap(), &format!("long size at {title}"));
    }
  }
  // The next document has its own, a padding between the two among its elements.
  let padding = EbmlElement::new(VOID, [0]).with_size_length(2);
  let steps = outline(&[header(Some(1)), segment(1), header(None), padding.clone(), segment(8)]);
  assert_eq!(steps.last().unwrap(), "end");
  let steps = outline(&[header(None), segment(8), header(Some(1)), padding, segment(1)]);
  assert!(steps.last().unwrap().starts_with("long size at "), "{steps:?}");
}

/// An overlong but readable size still reaches `Tracks` (plan Phase 5, task 13). One more declared byte would
/// overrun the `Segment`. An unknown size is forbidden for `Tracks` even where the `Segment` has room.
#[test]
fn accepts_a_long_tracks_size_only_within_the_segment() {
  for kind in ["matroska", "webm"] {
    let header = header_with(kind, &[EbmlElement::unsigned(0x42F3, 1)]);
    let entry = EbmlElement::master(TRACK_ENTRY, []);
    let tracks = EbmlElement::master(TRACKS, [entry]).with_size_length(2);
    let segment = EbmlElement::master(SEGMENT, [tracks]);
    let bytes = bytes_of(&[header, segment]);
    // Omit the two bytes of TrackEntry, leaving the complete six-byte Tracks header.
    let cut = &bytes[..bytes.len() - 2];
    let walk = |input: &[u8]| outline_passing(input, &Limits::new(), &[]);
    let steps = walk(cut);
    assert!(steps.iter().any(|step| step == "Tracks"));
    assert!(steps.iter().any(|step| step == "/Tracks cut"));
    assert!(!steps.iter().any(|step| step == "TrackEntry"));
    assert_eq!(steps.last().unwrap(), &format!("long size at {}", cut.len() - 6));
    for (size, damage) in [([0x40, 3], "Overrun"), ([0x7F, 0xFF], "UnknownSize")] {
      let changed = [&cut[..cut.len() - 2], &size].concat();
      let steps = walk(&changed);
      assert!(!steps.iter().any(|step| step == "Tracks"));
      assert!(steps.contains(&format!("!{damage} Segment")));
    }
  }
}

/// The review's case: a header that states version 2 and asks a reader for version 4, though the second "MUST be less
/// than or equal to" the first (section 11.2.8), each of them 1 where the header does not state it.
#[test]
fn tells_a_header_that_asks_for_a_later_version_than_it_states() {
  let header = |version: Option<u64>, read: Option<u64>| {
    let version = version.map(|version| EbmlElement::unsigned(0x4287, version));
    let read = read.map(|read| EbmlElement::unsigned(0x4285, read));
    let kind = EbmlElement::new(DOCUMENT_TYPE, "webm");
    EbmlElement::master(
      EBML,
      [Some(kind), read, version].into_iter().flatten().collect::<Vec<_>>(),
    )
  };
  for (version, read, is_late) in [
    (Some(2), Some(4), true),
    (Some(4), Some(2), false),
    (Some(4), Some(4), false),
    (None, Some(2), true),
    (Some(2), None, false),
    (None, None, false),
  ] {
    let segment = EbmlElement::master(SEGMENT, []);
    let before = [header(Some(4), Some(4)), segment.clone()];
    let at = bytes_of(&before).len();
    let steps = outline(&[&before[..], &[header(version, read), segment]].concat());
    let expected = if is_late {
      format!("late read version at {at}")
    } else {
      "end".to_owned()
    };
    assert_eq!(steps.last().unwrap(), &expected, "{version:?} {read:?}");
  }
}

/// The review's case: two `Segment`s behind one header, of which a document has one (RFC 8794, section 11.1). The
/// second is passed over whole, with a padding between them or none, and one of unknown size ends the walk, since
/// nothing tells where what it holds ends.
#[test]
fn reads_one_segment_of_each_document() {
  let segment = || {
    let title = EbmlElement::new(TITLE, "toy");
    EbmlElement::master(SEGMENT, [EbmlElement::master(INFORMATION, [title])])
  };
  let padding = || EbmlElement::new(VOID, [0]);
  let read = |elements: &[EbmlElement]| {
    let steps = outline(elements);
    let count = |name: &str| steps.iter().filter(|step| *step == name).count();
    (
      count("Title"),
      count("(Segment Repeated)"),
      steps.last().unwrap().clone(),
    )
  };
  let end = || "end".to_owned();
  assert_eq!(read(&[header_of(4), segment()]), (1, 0, end()));
  assert_eq!(read(&[header_of(4), segment(), segment()]), (1, 1, end()));
  assert_eq!(
    read(&[header_of(4), segment(), padding(), segment(), segment()]),
    (1, 2, end())
  );
  assert_eq!(read(&[header_of(4), segment(), header_of(4), segment()]), (2, 0, end()));
  let live = || segment().with_unknown_size(8);
  assert_eq!(read(&[header_of(4), live(), segment()]), (1, 1, end()));
  // An unknown size is legal for a Segment. It prevents skipping the second one, but the walk still identifies
  // the repeat, even if a third document follows its unread contents.
  for first in [segment(), live()] {
    for between in [vec![], vec![padding(), padding()]] {
      let mut elements = vec![header_of(4), first.clone()];
      elements.extend(between);
      elements.extend([live(), header_of(4), segment()]);
      assert_eq!(read(&elements), (1, 1, "ended".to_owned()));
    }
  }
  assert_eq!(read(&[header_of(4), segment(), header_of(4), live()]), (2, 0, end()));
  // A walk that starts behind a header takes one too.
  assert_eq!(read(&[segment(), segment()]), (1, 1, end()));
}

/// A document without its `Segment`, ahead of another one or at the input's end, is told once for the file, by its
/// header.
#[test]
fn tells_a_document_without_its_segment() {
  let header = || header_of(4);
  let length = |elements: &[EbmlElement]| bytes_of(elements).len();
  let (segment, padding) = (EbmlElement::master(SEGMENT, []), EbmlElement::new(VOID, [0]));
  let told = |elements: &[EbmlElement]| outline(elements).pop().unwrap();
  assert_eq!(told(&[header(), segment.clone()]), "end");
  assert_eq!(told(&[header()]), "empty document at 0");
  assert_eq!(told(&[header(), padding.clone()]), "empty document at 0");
  let elements = [header(), segment.clone(), padding.clone(), header(), padding, header()];
  let second = length(&elements[..3]);
  assert_eq!(told(&elements), format!("empty document at {second}"));
  assert_eq!(told(&[header(), segment.clone(), header(), segment.clone()]), "end");
  // What ends a `Segment` of unknown size is no end of a document without one.
  assert_eq!(told(&[header(), segment.with_unknown_size(1), header()]), {
    let second = length(&[header(), EbmlElement::master(SEGMENT, []).with_unknown_size(1)]);
    format!("empty document at {second}")
  });
  assert_eq!(told(&[]), "end");
}

/// The ID of the next header ends a document (RFC 8794, section 8.2), whatever follows that ID: nothing, the first
/// bytes of a size, a size that is none, or a limit that ends the walk there. The review of plan revision 299 found the
/// document untold where the input ended in the next header.
#[test]
fn an_identifier_alone_ends_a_document() {
  let next = [0x1A, 0x45, 0xDF, 0xA3];
  let walk = |ahead: &[EbmlElement], behind: &[u8], units: u64| {
    let bytes = [&bytes_of(ahead), behind].concat();
    outline_passing(&bytes, &Limits::new().with_work_units(units), &[])
  };
  let is_told = |steps: &[String]| steps.contains(&"empty document at 0".to_owned());
  let segment = EbmlElement::master(SEGMENT, []);
  for size in [&[][..], &[0x40], &[0x01, 0, 0], &[0], &[0xFF], &[0x80], &[0x81]] {
    let behind = [&next, size].concat();
    assert!(is_told(&walk(&[header_of(4)], &behind, 100)), "{size:?}");
    let steps = walk(&[header_of(4), segment.clone()], &behind, 100);
    assert!(!is_told(&steps), "{size:?} {steps:?}");
    // Fewer bytes than the ID has say nothing yet, and what is behind an ID of another element is in the document.
    assert!(!is_told(&walk(&[header_of(4)], &next[..3], 100)), "{size:?}");
    assert!(
      !is_told(&walk(&[header_of(4)], &[0x18, 0x53, 0x80, 0x67], 100)),
      "{size:?}"
    );
  }
  // The header, its two elements, and no unit left for the next one.
  assert!(is_told(&walk(&[header_of(4)], &[&next[..], &[0x80]].concat(), 3)));
}

/// Each header costs a work unit once it was read, so that as many as the limit allows are read and no more.
#[test]
fn costs_a_work_unit_for_each_header() {
  let segment = EbmlElement::master(SEGMENT, [EbmlElement::new(VOID, []), EbmlElement::new(VOID, [])]);
  for segment in [segment.clone(), segment.with_unknown_size(1)] {
    let bytes = bytes_of(&[header_of(4), segment]);
    let walk = |units: u64| {
      outline_passing(&bytes, &Limits::new().with_work_units(units), &[])
        .pop()
        .unwrap()
    };
    // The header with its two elements, and the `Segment` with its own.
    assert_eq!(walk(6), "end");
    assert_eq!(walk(5), "worked");
    assert_eq!(walk(0), "worked");
  }
}
