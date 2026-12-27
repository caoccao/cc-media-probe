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

//! The copies of an element that repeats by design, `Info`, `Tracks` and `Chapters` (RFC 8794, section 11.1.17): the
//! first one "with a valid CRC-32 value should be used", and without any the first one, as the review of plan revision
//! 290 asked, which found every copy after the first passed over.

use cc_media_probe_testkit::builder::ebml::EbmlElement;

use super::support::{SEGMENT, TRACK_ENTRY, TRACK_NUMBER, TRACKS, bytes_of, outline, outline_passing};
use crate::Limits;

/// A track list without a checksum.
fn tracks() -> EbmlElement {
  EbmlElement::master(
    TRACKS,
    [EbmlElement::master(
      TRACK_ENTRY,
      [EbmlElement::unsigned(TRACK_NUMBER, 7)],
    )],
  )
}

/// What a walk says of each track list among `copies`, of which it changes the number of the track in those at the
/// places `damaged`, so that their checksums differ.
fn copies_of(copies: &[EbmlElement], damaged: &[usize]) -> Vec<String> {
  let mut bytes = bytes_of(&[EbmlElement::master(SEGMENT, copies)]);
  let is_number = |(_, element): &(usize, &[u8])| *element == [0xD7, 0x81, 7];
  let elements = bytes.windows(3).enumerate().filter(is_number);
  let numbers: Vec<usize> = elements.map(|(at, _)| at.saturating_add(2)).collect();
  assert_eq!(numbers.len(), copies.len());
  for copy in damaged {
    bytes[numbers[*copy]] = 8;
  }
  let is_one = |step: &String| step.contains("Tracks");
  outline_passing(&bytes, &Limits::new(), &[])
    .into_iter()
    .filter(is_one)
    .collect()
}

#[test]
fn reads_a_copy_until_the_checksum_of_one_matches() {
  let sound = tracks().with_checksum();
  let copies = [sound.clone(), sound.clone(), sound.clone()];
  let ignored = "(Tracks Recurring)";
  assert_eq!(copies_of(&copies, &[]), ["Tracks", "/Tracks matches", ignored, ignored]);
  assert_eq!(
    copies_of(&copies, &[0]),
    ["Tracks", "/Tracks differs", "Tracks copy", "/Tracks matches", ignored]
  );
  assert_eq!(
    copies_of(&copies, &[0, 1, 2]),
    [
      "Tracks",
      "/Tracks differs",
      "Tracks copy",
      "/Tracks differs",
      "Tracks copy",
      "/Tracks differs"
    ]
  );
  // A copy without a checksum settles nothing, and one with it does.
  assert_eq!(
    copies_of(&[tracks(), tracks(), sound], &[]),
    [
      "Tracks",
      "/Tracks",
      "Tracks copy",
      "/Tracks",
      "Tracks copy",
      "/Tracks matches"
    ]
  );
}

/// The checksum of an element inside a copy says nothing of the copy, and an element that does not repeat by design has
/// no copy, whatever its checksum says.
#[test]
fn takes_the_checksum_of_the_copy_alone() {
  let entry = EbmlElement::master(TRACK_ENTRY, [EbmlElement::unsigned(TRACK_NUMBER, 7)]).with_checksum();
  let inside = EbmlElement::master(TRACKS, [entry]);
  let steps = copies_of(&[inside.clone(), inside], &[]);
  assert_eq!(steps, ["Tracks", "/Tracks", "Tracks copy", "/Tracks"]);
  let cues = EbmlElement::master(0x1C53_BB6B, []);
  let steps = outline(&[EbmlElement::master(SEGMENT, [cues.clone(), cues])]);
  assert!(steps.contains(&"(Cues Repeated)".to_owned()), "{steps:?}");
}
