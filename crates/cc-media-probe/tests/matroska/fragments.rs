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

//! What the index is held to by a part of an element: the bytes of its ID, those of its size, and an extent that the
//! input does not reach (RFC 8794 sections 5, 6 and 11.3, RFC 9559 sections 5.1.1 and 6.3). Whatever kept the walk from
//! the rest takes nothing of what these say.

use super::boundaries::{everywhere, warns};
use super::cases::{details, header, tracks};
use super::evidence::indexed;
use super::index::{DISAGREES, disagrees, segments};
use cc_media_probe::{Limits, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const TRACKS: u32 = 0x1654_AE6B;
const TAGS: u32 = 0x1254_C367;
const CLUSTER: u32 = 0x1F43_B675;
const ATTACHMENTS: u32 = 0x1941_A469;
const SEEK_HEAD: u32 = 0x114D_9B74;
const CUES: u32 = 0x1C53_BB6B;
const VOID: u32 = 0xEC;

fn first() -> (Vec<u8>, u64) {
  let first = tracks("A_TEST").build().unwrap();
  let length = first.len() as u64;
  (first, length)
}

#[test]
fn an_identifier_that_recovery_read_stands_where_a_limit_refuses_its_size() {
  let (first, length) = first();
  let cluster = [&CLUSTER.to_be_bytes()[..], &[0x40, 0x02, 0, 0]].concat();
  let behind = [&first[..], &[0], &cluster].concat();
  let place = length + 1;
  // The position and the label of a second entry, and of how many bytes of the header it takes to tell it wrong.
  for (offset, label, needed) in [
    (0, TAGS, 1),
    (0, CLUSTER, u64::MAX),
    // Into the size, whose first byte an ID always has behind it, and whose second one the first tells of.
    (4, TAGS, 4),
    (5, TAGS, 5),
  ] {
    let entries = |start| {
      vec![
        indexed(TRACKS, start),
        indexed(CLUSTER, start + place),
        indexed(label, start + place + offset),
      ]
    };
    let [_, bytes] = segments(&entries, &behind);
    let whole = probe_bytes(&bytes).unwrap();
    assert_eq!(warns(&whole, DISAGREES), needed != u64::MAX);
    // Recovery ends at the cluster, so the last six bytes that a probe reads are those of its header.
    let used = whole.usage().bytes_read();
    for read in 0..=6 {
      let limits = Limits::new().with_bytes_read(used - 6 + read);
      let report = Prober::new().with_limits(limits).probe_bytes(&bytes).unwrap();
      details(&report);
      assert_eq!(
        warns(&report, DISAGREES),
        read >= needed,
        "{label:x} at {offset} of {read}"
      );
    }
  }
}

#[test]
fn no_entry_leads_into_the_size_of_an_element() {
  let (first, length) = first();
  let own = CLUSTER.to_be_bytes();
  let with = |size: &[u8]| [&own[..], size].concat();
  for (header, sizes) in [
    // More than the segment holds, a size that is none, and one that the input ends in.
    (with(&[0x50, 0x00]), 4..6),
    (with(&[0x10, 0x00, 0x10, 0x00]), 4..8),
    (with(&[0x00, 0x81]), 4..5),
    (with(&[0x20, 0x01]), 4..7),
    (with(&[0x40]), 4..6),
  ] {
    for ahead in [&[][..], &[0]] {
      let behind = [&first[..], ahead, &header].concat();
      let place = length + ahead.len() as u64;
      let entries = |label: u32, offset: u64| {
        move |start| {
          vec![
            indexed(TRACKS, start),
            indexed(CLUSTER, start + place),
            indexed(label, start + place + offset),
          ]
        }
      };
      assert!(!disagrees(&entries(CLUSTER, 0), &behind), "{header:x?}");
      for offset in sizes.clone() {
        assert!(disagrees(&entries(TAGS, offset), &behind), "{header:x?} at {offset}");
      }
    }
  }
}

#[test]
fn an_entry_into_a_block_that_the_input_ends_in_is_wrong() {
  let (first, length) = first();
  let block = Element::new(0xA3, [0x81; 60]).build().unwrap();
  let cluster = [&CLUSTER.to_be_bytes()[..], &[0xFF], &block].concat();
  let checked = Element::master(CLUSTER, [Element::new(0xE7, [])])
    .with_checksum()
    .with_unknown_size(1);
  let checked = checked.build().unwrap();
  let padded = [&CLUSTER.to_be_bytes()[..], &[0xFF, 0xEC, 0xBC], &[0; 60]].concat();
  // The input ends inside a block, padding and a checksum.
  for (cluster, cut, offsets) in [(&cluster, 20, 5..67), (&padded, 20, 5..67), (&checked, 3, 4..11)] {
    let whole = [&first[..], cluster].concat();
    for offset in offsets {
      let entries = |start| {
        vec![
          indexed(TRACKS, start),
          indexed(CLUSTER, start + length),
          indexed(TAGS, start + length + offset),
        ]
      };
      assert!(disagrees(&entries, &whole), "{offset}");
      // Every input tells it, one whose length nothing says among them.
      let [_, bytes] = segments(&entries, &whole);
      for report in everywhere(&bytes[..bytes.len() - cut]) {
        let report = report.unwrap();
        details(&report);
        assert!(warns(&report, DISAGREES), "{offset}");
      }
    }
  }
  // A cluster whose blocks end with the input is where its entry says.
  let entries = |start| vec![indexed(TRACKS, start), indexed(CLUSTER, start + length)];
  let [_, bytes] = segments(&entries, &[&first[..], &cluster].concat());
  for cut in 0..60 {
    for report in everywhere(&bytes[..bytes.len() - cut]) {
      assert!(!warns(&report.unwrap(), DISAGREES), "{cut}");
    }
  }
}

/// An element inside a cluster is none that an index can name, whether or not the walk could go past its header.
#[test]
fn an_element_of_a_cluster_is_none_of_the_top_level() {
  let (first, length) = first();
  for (own, inside) in [
    (0xA3, &[0xA3, 0x82, 0, 0][..]),
    (0xA3, &[0xA3, 0x00]),
    (0x4299, &[0x42, 0x99, 0x80]),
    (0x4299, &[0x42, 0x99, 0x40]),
  ] {
    let behind = [&first[..], &CLUSTER.to_be_bytes(), &[0xFF], inside].concat();
    let entries = |start| {
      vec![
        indexed(TRACKS, start),
        indexed(CLUSTER, start + length),
        indexed(own, start + length + 5),
      ]
    };
    assert!(disagrees(&entries, &behind), "{inside:x?}");
  }
}

#[test]
fn the_index_can_name_a_checksum_and_no_number_that_is_no_identifier() {
  let named = |label: u32, position: u64| {
    let entry = [
      Element::new(0x53AB, label.to_be_bytes()),
      Element::new(0x53AC, position.to_be_bytes()),
    ];
    Element::master(0x4DBB, entry)
  };
  // A checksum of the segment itself, which "SHOULD NOT" be there, is an element all the same.
  for (label, position, wrong) in [
    (0xBF, 0, false),
    (0xBF, 1, true),
    (TAGS, 0, true),
    (TAGS, 2, true),
    (0, u64::from(u32::MAX), true),
    (0x1F43, u64::from(u32::MAX), true),
    (0xFF, u64::from(u32::MAX), true),
    (0xEC00_0000, u64::from(u32::MAX), true),
  ] {
    let index = |tracks: u64| Element::master(SEEK_HEAD, [named(TRACKS, tracks), named(label, position)]);
    let start = 6 + index(0).build().unwrap().len() as u64;
    let elements = [index(start), tracks("A_TEST")];
    // The segment ends in damage, behind which nothing is known.
    let body = elements.iter().flat_map(|element| element.build().unwrap());
    let body: Vec<u8> = [0xBF, 0x84, 1, 2, 3, 4].into_iter().chain(body).chain([0]).collect();
    let segment = Element::new(0x1853_8067, body).with_unknown_size(1).build().unwrap();
    let bytes = [header("matroska"), segment].concat();
    for report in everywhere(&bytes) {
      let report = report.unwrap();
      details(&report);
      assert_eq!(warns(&report, DISAGREES), wrong, "{label:x} at {position}");
    }
  }
}

/// Of padding that was not kept, only one more of what a segment has already can be a bounded element that says
/// nothing.
#[test]
fn padding_that_is_not_kept_is_no_first_element_of_its_kind() {
  let (first, length) = first();
  let padding = [0xEC, 0x80].repeat(1_000);
  let one = |identifier: u32| [&identifier.to_be_bytes()[..], &[0x80]].concat();
  let limited = Prober::new().with_limits(Limits::new().with_working_memory(8_000));
  let warned = |entries: &dyn Fn(u64) -> Vec<Element>, behind: &[u8]| {
    let mut warned = Vec::new();
    for bytes in segments(entries, behind) {
      for report in everywhere(&bytes).into_iter().chain([limited.probe_bytes(&bytes)]) {
        let report = report.unwrap();
        details(&report);
        warned.push(warns(&report, DISAGREES));
      }
    }
    assert!(warned.windows(2).all(|pair| pair[0] == pair[1]), "{warned:?}");
    warned[0]
  };
  let place = length + 1_500;
  for label in [ATTACHMENTS, CUES, SEEK_HEAD] {
    // Where the segment has none, or its first one, which the entry of it names, stands behind that place.
    for has_one in [false, true] {
      let own = if has_one { one(label) } else { Vec::new() };
      let behind = [&first[..], &padding, &own].concat();
      let entries = |start| {
        let mut entries = vec![indexed(TRACKS, start), indexed(label, start + place)];
        entries.extend(has_one.then(|| indexed(label, start + length + 2_000)));
        entries
      };
      assert!(warned(&entries, &behind), "{label:x}");
    }
  }
  // One more behind the last that the segment can have is what the entry says, kept or not.
  for (label, count) in [(ATTACHMENTS, 1), (CUES, 1), (SEEK_HEAD, 1), (VOID, 0), (0x4299, 0)] {
    let more = one(label);
    let more = more.get(more.iter().take_while(|byte| **byte == 0).count()..).unwrap();
    let behind = [&first[..], &more.repeat(count), &padding, more, &padding].concat();
    let ahead = (more.len() * count) as u64;
    let entries = |start| {
      let own = (0..count as u64).map(|_| indexed(label, start + length));
      let mut entries: Vec<Element> = own.collect();
      entries.extend([indexed(TRACKS, start), indexed(label, start + length + ahead + 2_000)]);
      entries
    };
    assert!(!warned(&entries, &behind), "{label:x}");
  }
}
