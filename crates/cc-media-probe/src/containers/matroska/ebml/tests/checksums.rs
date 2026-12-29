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

//! The `CRC-32` element: over what a walk reads, over what it passes over, and where it stands wrong.

use cc_media_probe_testkit::builder::ebml::{EbmlElement, crc32};

use super::support::{
  CHECKSUM, CLUSTER, EBML, INFORMATION, MUXING_APPLICATION, SEGMENT, SIMPLE_BLOCK, TIMESTAMP, TITLE, TRACK_ENTRY,
  TRACK_NUMBER, TRACKS, VOID, bytes_of, outline, outline_passing,
};
use crate::Limits;

/// An `Info` element with its title, a `Void` and its application, under a checksum.
fn information() -> EbmlElement {
  let children = [
    EbmlElement::new(TITLE, "toy"),
    EbmlElement::new(VOID, [0; 5]),
    EbmlElement::new(MUXING_APPLICATION, "a"),
  ];
  EbmlElement::master(INFORMATION, children).with_checksum()
}

#[test]
fn matches_the_bytes_that_a_walk_read_whole_and_differs_once_one_changed() {
  let segment = EbmlElement::master(SEGMENT, [information()]);
  let expected = |verdict: &str| {
    let information = format!("/Info {verdict} lacks WritingApp");
    let steps = [
      "Segment",
      "Info",
      "CRC-32",
      "Title",
      "(Void Void)",
      "MuxingApp",
      &information,
      "/Segment",
      "end",
    ];
    steps.map(str::to_owned).to_vec()
  };
  let mut bytes = segment.build().unwrap();
  let walk = |bytes: &[u8], passed: &[u32]| outline_passing(bytes, &Limits::new(), passed);
  assert_eq!(walk(&bytes, &[]), expected("matches"));
  // A walk that leaves a value unread says nothing of the sum.
  assert_eq!(walk(&bytes, &[TITLE]), expected("unread"));
  let title = bytes.windows(3).position(|bytes| bytes == b"toy").unwrap();
  bytes[title] = b'j';
  assert_eq!(walk(&bytes, &[]), expected("differs"));
}

/// A checksum covers those of the elements inside its own, the header of an element that a header of unknown size ends,
/// and each header once, though the walk reads that one again.
#[test]
fn covers_what_the_elements_inside_hold_with_their_own_checksums() {
  let entry = EbmlElement::master(TRACK_ENTRY, [EbmlElement::unsigned(TRACK_NUMBER, 1)]).with_checksum();
  let tracks = EbmlElement::master(TRACKS, [entry]).with_checksum();
  let cluster = EbmlElement::master(CLUSTER, [EbmlElement::unsigned(TIMESTAMP, 0)]).with_unknown_size(1);
  let segment = EbmlElement::master(SEGMENT, [cluster, tracks]).with_checksum();
  let steps = outline(&[segment]);
  let lacks = "/TrackEntry matches lacks TrackType CodecID TrackUID";
  assert_eq!(
    steps,
    [
      "Segment",
      "CRC-32",
      "Cluster",
      "Timestamp",
      "/Cluster",
      "Tracks",
      "CRC-32",
      "TrackEntry",
      "CRC-32",
      "TrackNumber",
      lacks,
      "/Tracks matches",
      "/Segment matches lacks Info",
      "end",
    ]
  );
}

/// The element must be the first of its parent and has 4 bytes (section 11.3.1), so another covers nothing.
#[test]
fn is_misplaced_after_another_element_or_of_another_length() {
  let title = EbmlElement::new(TITLE, "toy");
  let sum = crc32(&title.build().unwrap()).to_le_bytes();
  for children in [
    vec![title.clone(), EbmlElement::new(CHECKSUM, sum)],
    vec![EbmlElement::new(CHECKSUM, [0; 3]), title.clone()],
  ] {
    let steps = outline(&[EbmlElement::master(
      SEGMENT,
      [EbmlElement::master(INFORMATION, children)],
    )]);
    assert!(steps.contains(&"(CRC-32 Misplaced)".to_owned()), "{steps:?}");
    assert!(
      steps.contains(&"/Info lacks MuxingApp WritingApp".to_owned()),
      "{steps:?}"
    );
  }
  // At the root nothing holds it (its path is `\(1-\)CRC-32`).
  assert_eq!(outline(&[EbmlElement::new(CHECKSUM, sum)]), ["!Root nothing", "ended"]);
}

/// A checksum that the input's end cuts is none, wherever the cut falls, and neither is that of an element whose last
/// value is cut, as the review of plan revision 294 asked of the walk that these tests share.
#[test]
fn says_nothing_of_an_element_that_the_input_cut() {
  let bytes = bytes_of(&[EbmlElement::master(SEGMENT, [information()])]);
  let told = |length: usize| {
    let steps = outline_passing(&bytes[..length], &Limits::new(), &[]);
    let of_the_checksum = ["matches", "differs", "unread"];
    let told = steps
      .iter()
      .find_map(|step| of_the_checksum.into_iter().find(|verdict| step.contains(verdict)));
    (told, steps.last().unwrap().clone())
  };
  let stored = bytes
    .windows(2)
    .position(|bytes| bytes == [0xBF, 0x84])
    .unwrap()
    .saturating_add(2);
  assert_eq!(told(bytes.len()), (Some("matches"), "end".to_owned()));
  for length in stored..bytes.len() {
    let (verdict, end) = told(length);
    // Behind the stored value nothing but whole elements was read, which are not all of them.
    let expected = (length >= stored + 4).then_some("unread");
    assert_eq!(verdict, expected, "{length}");
    assert!(end == "cut" || end.starts_with("short"), "{length} {end}");
  }
}

/// The ID of the element behind a cluster of unknown size ends it (RFC 8794, section 6.2), so that its checksum says
/// what it held, whatever follows that ID: nothing, the first bytes of a size, a size that is none, or one past the end
/// of the `Segment`. The review of plan revision 298 found the cluster's damage hidden where the input ended there.
#[test]
fn an_identifier_alone_ends_an_element_of_unknown_size() {
  const LIVE_CLUSTER: [u8; 15] = [
    0x1F, 0x43, 0xB6, 0x75, 0xFF, 0xBF, 0x84, 0, 0, 0, 0, 0xE7, 0x81, 0, 0x16,
  ];
  let walked = |segment: &[u8], behind: &[u8]| {
    let bytes = [&[0x18, 0x53, 0x80, 0x67], segment, &LIVE_CLUSTER[..14], behind].concat();
    let steps = outline_passing(&bytes, &Limits::new(), &[]);
    let of_the_cluster = steps.iter().find(|step| step.starts_with("/Cluster")).unwrap();
    let of_the_segment = steps.iter().find(|step| step.starts_with("/Segment")).unwrap();
    (
      of_the_cluster.clone(),
      of_the_segment.starts_with("/Segment cut"),
      steps.last().unwrap().clone(),
    )
  };
  let differs = || "/Cluster differs".to_owned();
  let tracks = [0x16, 0x54, 0xAE, 0x6B];
  for (size, end) in [
    (&[][..], "short 5"),
    (&[0x40], "short 6"),
    (&[0x01, 0, 0], "short 12"),
    (&[0], "ended"),
  ] {
    assert_eq!(
      walked(&[0xFF], &[&tracks, size].concat()),
      (differs(), true, end.to_owned()),
      "{size:?}"
    );
  }
  assert_eq!(
    walked(&[0xFF], &[&tracks[..], &[0x80]].concat()),
    (differs(), false, "end".to_owned())
  );
  // The next document ends the `Segment` too, and a `Segment` that ends inside the header is damaged alone.
  assert_eq!(
    walked(&[0xFF], &[0x1A, 0x45, 0xDF, 0xA3]),
    (differs(), false, "short 5".to_owned())
  );
  assert_eq!(walked(&[0x92], &tracks), (differs(), true, "end".to_owned()));
  // Fewer bytes than the ID has say nothing yet, and neither does the ID of a child.
  let unread = || "/Cluster cut unread".to_owned();
  assert_eq!(walked(&[0xFF], &tracks[..3]), (unread(), true, "short 4".to_owned()));
  assert_eq!(walked(&[0x91], &tracks[..3]), (unread(), true, "end".to_owned()));
  assert_eq!(walked(&[0xFF], &[0xA3]), (unread(), true, "short 2".to_owned()));
}

/// Damage inside an element takes nothing from the sums around it, its own included, whichever byte is damaged and
/// whether a writer stored it (the review of plan revision 309).
#[test]
fn says_of_the_bytes_behind_damage_whether_they_were_written() {
  let header = EbmlElement::master(EBML, [EbmlElement::new(0x4282, "webm")]).with_checksum();
  for (broken, damage) in [
    (vec![0x7B, 0xA9, 0xDA, b't', b'o', b'y'], "Overrun"),
    (vec![0x7B, 0xA9, 0xFF, b't', b'o', b'y'], "UnknownSize"),
    (vec![0x7B, 0xA9, 0x00, b't', b'o', b'y'], "Size"),
    (vec![0x00, 0xA9, 0x83, b't', b'o', b'y'], "Identifier"),
  ] {
    let information = EbmlElement::new(INFORMATION, broken).with_checksum();
    let segment = EbmlElement::master(SEGMENT, [information, EbmlElement::new(VOID, [1])]).with_checksum();
    let whole = bytes_of(&[header.clone(), segment]);
    let expected = |verdict: &str| {
      let damaged = format!("!{damage} Info");
      let (inner, outer) = (format!("/Info cut {verdict}"), format!("/Segment {verdict}"));
      [
        "Segment",
        "CRC-32",
        "Info",
        "CRC-32",
        &damaged,
        &inner,
        "(Void Void)",
        &outer,
        "end",
      ]
      .map(str::to_owned)
    };
    let found = |bytes: &[u8]| outline_passing(bytes, &Limits::new(), &[])[4..].to_vec();
    assert_eq!(found(&whole), expected("matches"));
    let place = whole.windows(3).position(|part| part == b"toy").unwrap();
    let mut spoiled = whole.clone();
    spoiled[place] = b'T';
    assert_eq!(found(&spoiled), expected("differs"));
  }
  assert_eq!(bytes_of(&[EbmlElement::new(SIMPLE_BLOCK, [])]), [0xA3, 0x80]);
}
