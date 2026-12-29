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

//! What the index is held to, and where an element that nothing bounds keeps recovery from going on (RFC 8794 sections
//! 5 and 6.2, RFC 9559 sections 5.1.1 and 6.3).

use super::boundaries::{everywhere, warns};
use super::cases::{details, header, information_element, tracks};
use super::evidence::indexed;
use cc_media_probe::completeness::ReasonKind;
use cc_media_probe::{Error, ErrorKind, Limit, Limits, MediaReport, Prober, probe_bytes};
use cc_media_probe_testkit::builder::ebml::EbmlElement as Element;

const CLUSTER: u32 = 0x1F43_B675;
const TRACKS: u32 = 0x1654_AE6B;
const INFORMATION: u32 = 0x1549_A966;
const TAGS: u32 = 0x1254_C367;
pub(super) const DISAGREES: &str = "matroska.seek_head_disagrees";

fn head(entries: Vec<Element>) -> Element {
  Element::master(0x114D_9B74, entries)
}

/// Two documents, of a segment of known and of unknown size, that hold an index of `entries` and `behind` it. The
/// entries take the position behind the index.
pub(super) fn segments(entries: &dyn Fn(u64) -> Vec<Element>, behind: &[u8]) -> [Vec<u8>; 2] {
  let start = head(entries(1)).build().unwrap().len() as u64;
  let mut elements = head(entries(start)).build().unwrap();
  assert_eq!(elements.len() as u64, start);
  elements.extend(behind);
  let segment = Element::new(0x1853_8067, elements);
  [segment.clone(), segment.with_unknown_size(1)].map(|segment| [header("matroska"), segment.build().unwrap()].concat())
}

fn outcomes(entries: &dyn Fn(u64) -> Vec<Element>, behind: &[u8]) -> Vec<Result<MediaReport, Error>> {
  segments(entries, behind)
    .iter()
    .flat_map(|bytes| everywhere(bytes))
    .collect()
}

/// Whether every probe of such a document warns of the index, which all of them have to agree on.
pub(super) fn disagrees(entries: &dyn Fn(u64) -> Vec<Element>, behind: &[u8]) -> bool {
  let warned: Vec<bool> = outcomes(entries, behind)
    .into_iter()
    .map(|report| {
      let report = report.unwrap();
      details(&report);
      warns(&report, DISAGREES)
    })
    .collect();
  assert!(warned.windows(2).all(|pair| pair[0] == pair[1]), "{warned:?}");
  warned[0]
}

#[test]
fn a_header_that_the_end_cuts_behind_its_identifier_ends_recovery() {
  let empty = [0x16, 0x54, 0xAE, 0x6B, 0x80];
  for (identifier, first) in [
    // A cluster and padding whose size takes 8 bytes, of which the header of an empty `Tracks` can be 5.
    (CLUSTER, &[0x1F, 0x43, 0xB6, 0x75, 0x01][..]),
    (0xEC, &[0xEC, 0x01]),
    // An element that the schema does not have.
    (0x4299, &[0x42, 0x99, 0x01]),
  ] {
    let behind = [&[0][..], first, &empty].concat();
    let length = first.len() as u64;
    for label in [identifier, TRACKS] {
      let entries = move |start| vec![indexed(label, start + 1), indexed(TRACKS, start + 1 + length)];
      for outcome in outcomes(&entries, &behind) {
        let error = outcome.unwrap_err();
        assert_eq!(error.kind(), &ErrorKind::NoStreamInventory, "{identifier:x}");
        assert_eq!(error.reason().unwrap().kind(), &ReasonKind::DamagedStructure);
      }
    }
    // The same header behind a whole element is one that recovery finds.
    let entries = move |start| vec![indexed(TRACKS, start + 1)];
    for report in outcomes(&entries, &[&[0][..], &empty].concat()) {
      assert_eq!(details(&report.unwrap()).tracks(), []);
    }
  }
}

#[test]
fn an_entry_beyond_every_offset_is_wrong() {
  let whole = [
    information_element().build().unwrap(),
    tracks("A_TEST").build().unwrap(),
  ]
  .concat();
  let length = information_element().build().unwrap().len() as u64;
  let entries = |last: Option<u64>| {
    move |start| {
      let mut entries = vec![indexed(INFORMATION, start), indexed(TRACKS, start + length)];
      entries.extend(last.map(|last| indexed(TAGS, last)));
      entries
    }
  };
  let damaged = [&whole[..], &[0]].concat();
  for behind in [&whole, &damaged] {
    assert!(!disagrees(&entries(None), behind));
    for position in [u64::MAX, u64::MAX - 20] {
      assert!(disagrees(&entries(Some(position)), behind));
    }
  }
}

#[test]
fn the_entries_at_the_damage_are_held_to_what_stands_there() {
  let first = tracks("A_TEST").build().unwrap();
  let length = first.len() as u64;
  let entries = |label: Option<u32>| {
    move |start| {
      let mut entries = vec![indexed(TRACKS, start)];
      entries.extend(label.map(|label| indexed(label, start + length)));
      entries
    }
  };
  // No Element ID, which no entry can name.
  let bare = [&first[..], &[0]].concat();
  assert!(!disagrees(&entries(None), &bare));
  assert!(disagrees(&entries(Some(TAGS)), &bare));
  // An element whose size is damaged, or that the end cuts behind its ID, is the one that its ID says.
  for damaged in [
    &[0x1F, 0x43, 0xB6, 0x75, 0x00, 0, 0][..],
    &[0x1F, 0x43, 0xB6, 0x75, 0x40],
  ] {
    let behind = [&first[..], damaged].concat();
    assert!(!disagrees(&entries(Some(CLUSTER)), &behind), "{damaged:?}");
    assert!(disagrees(&entries(Some(TAGS)), &behind), "{damaged:?}");
  }
  assert!(disagrees(
    &entries(Some(TAGS)),
    &[&first[..], &[0x1F, 0x43, 0xB6, 0x75]].concat()
  ));
  // Recovery goes on behind the damage all the same.
  let entries = |start| vec![indexed(INFORMATION, start), indexed(TRACKS, start + 1)];
  assert!(disagrees(&entries, &[&[0][..], &first].concat()));
}

#[test]
fn an_entry_that_leads_into_what_the_walk_passed_over_is_wrong() {
  let first = tracks("A_TEST").build().unwrap();
  let length = first.len() as u64;
  let padding = Element::new(0xEC, vec![0; 20]).build().unwrap();
  let entries = |offset: u64| move |start| vec![indexed(TRACKS, start), indexed(TAGS, start + length + offset)];
  let tags = Element::new(TAGS, [0; 9]).build().unwrap();
  let behind = [&first[..], &padding, &[0], &tags].concat();
  for offset in [0, 1, 10, padding.len() as u64] {
    assert!(disagrees(&entries(offset), &behind), "{offset}");
  }
  assert!(!disagrees(&entries(padding.len() as u64 + 1), &behind));
  // So does one that leads to a block of a cluster whose end nothing tells.
  let block = Element::new(0xA3, [0x81, 0, 0, 0]).build().unwrap();
  let behind = [&first[..], &[0x1F, 0x43, 0xB6, 0x75, 0xFF], &block, &block, &[0; 9]].concat();
  for offset in [1, 5, 5 + block.len() as u64] {
    assert!(disagrees(&entries(offset), &behind), "{offset}");
  }
  // What lies behind the damage nothing tells.
  assert!(!disagrees(&entries(6 + 2 * block.len() as u64), &behind));
}

#[test]
fn an_entry_that_names_what_stands_there_is_right() {
  let first = tracks("A_TEST").build().unwrap();
  let length = first.len() as u64;
  let attachments = Element::new(0x1941_A469, []).build().unwrap();
  for (label, other) in [
    // A second element of a kind that a segment has once, one of another parent, and one that the schema does not have.
    (0x1941_A469, [&attachments[..], &attachments].concat()),
    (0xAE, vec![0xAE, 0x80, 0xAE, 0x80]),
    (0x4299, vec![0x42, 0x99, 0x80, 0x42, 0x99, 0x80]),
  ] {
    let half = other.len() as u64 / 2;
    let entries = move |start| {
      vec![
        indexed(TRACKS, start),
        indexed(label, start + length),
        indexed(label, start + length + half),
      ]
    };
    for end in [&[][..], &[0]] {
      assert!(!disagrees(&entries, &[&first[..], &other, end].concat()), "{label:x}");
    }
  }
  // The first `SeekHead`, which no index has to name.
  let entries = |start| vec![indexed(0x114D_9B74, 0), indexed(TRACKS, start)];
  assert!(!disagrees(&entries, &first));
}

#[test]
fn an_identifier_at_the_end_of_the_segment_ends_the_cluster_ahead_of_it() {
  let first = tracks("A_TEST").build().unwrap();
  let length = first.len() as u64;
  // What a cluster holds is never read, so one without data alone is held to its checksum.
  let mut cluster = Element::master(CLUSTER, [Element::new(0xE7, []), Element::new(0xA7, [])])
    .with_checksum()
    .with_unknown_size(1)
    .build()
    .unwrap();
  let end = length + cluster.len() as u64;
  for is_spoiled in [false, true] {
    if is_spoiled {
      let stored = cluster.iter().position(|byte| *byte == 0xBF).unwrap() + 2;
      cluster[stored] ^= 1;
    }
    for (identifier, own) in [
      (TAGS, &TAGS.to_be_bytes()[..]),
      (0x1C53_BB6B, &[0x1C, 0x53, 0xBB, 0x6B]),
      (CLUSTER, &CLUSTER.to_be_bytes()),
    ] {
      let behind = [&first[..], &cluster, own].concat();
      let entries = |label: u32| {
        move |start| {
          vec![
            indexed(TRACKS, start),
            indexed(CLUSTER, start + length),
            indexed(label, start + end),
          ]
        }
      };
      // The segment of unknown size ends with the input, inside the header.
      for report in outcomes(&entries(identifier), &behind) {
        let report = report.unwrap();
        details(&report);
        assert_eq!(
          warns(&report, "matroska.checksum_mismatch"),
          is_spoiled,
          "{identifier:x}"
        );
        assert!(!warns(&report, DISAGREES), "{identifier:x}");
      }
      assert!(disagrees(&entries(INFORMATION), &behind), "{identifier:x}");
    }
  }
  // Behind other damage, an ID that ends with the segment is the one that an entry can name too.
  let behind = [&first[..], &[0], &TAGS.to_be_bytes()].concat();
  for (label, wrong) in [(TAGS, false), (CLUSTER, true)] {
    let entries = move |start| vec![indexed(TRACKS, start), indexed(label, start + length + 1)];
    assert_eq!(disagrees(&entries, &behind), wrong);
  }
}

/// The working memory has no room for all of the padding, which leaves an entry in doubt that leads to it alone.
#[test]
fn padding_that_is_not_kept_hides_no_entry_that_leads_elsewhere() {
  let first = tracks("A_TEST").build().unwrap();
  let length = first.len() as u64;
  let padding = [0xEC, 0x80].repeat(1_000);
  let behind = [&first[..], &padding, &first, &padding].concat();
  let half = length + 2_000;
  let limited = Prober::new().with_limits(Limits::new().with_working_memory(8_000));
  for (offset, label, wrong) in [
    // Into either `Tracks`, and to the start of each by another name.
    (1, TAGS, true),
    (length - 1, 0xEC, true),
    (0, TAGS, true),
    (half + 3, 0xEC, true),
    (half, 0xEC, true),
    // Into the padding that was kept, and by a name that none of it can have.
    (length + 1, 0xEC, true),
    (length + 1_500, TRACKS, true),
    (length + 1_500, CLUSTER, true),
    (length + 1_500, TAGS, true),
    // To padding, and to what can be some that was not kept.
    (length, 0xEC, false),
    (length + 1_500, 0xEC, false),
    (half + length + 1_500, 0xEC, false),
  ] {
    let entries = |start| {
      vec![
        indexed(TRACKS, start),
        indexed(TRACKS, start + half),
        indexed(label, start + offset),
      ]
    };
    for bytes in segments(&entries, &behind) {
      for report in everywhere(&bytes).into_iter().chain([limited.probe_bytes(&bytes)]) {
        let report = report.unwrap();
        assert!(!report.completeness().record().exhausted(&Limit::WorkingMemory));
        assert_eq!(warns(&report, DISAGREES), wrong, "{label:x} at {offset}");
      }
    }
  }
}

/// An element that the working memory has no room to remember ends the walk, and stands where its entry says.
#[test]
fn a_right_index_has_no_warning_within_any_memory() {
  let first = tracks("A_TEST").build().unwrap();
  let length = first.len() as u64;
  let clusters = [CLUSTER.to_be_bytes().as_slice(), &[0x80]].concat().repeat(70);
  let behind = [&first[..], &clusters].concat();
  // Every position takes as many bytes, however large it is.
  let named = |label: u32, position: u64| {
    let fields = [
      Element::new(0x53AB, label.to_be_bytes()),
      Element::new(0x53AC, position.to_be_bytes()),
    ];
    Element::master(0x4DBB, fields)
  };
  let entries = |start| {
    let of_a_cluster = |number: u64| named(CLUSTER, start + length + 5 * number);
    let mut entries: Vec<Element> = (0..70).map(of_a_cluster).collect();
    entries.push(named(TRACKS, start));
    entries
  };
  let mut stopped = 0;
  for bytes in segments(&entries, &behind) {
    let used = probe_bytes(&bytes).unwrap().usage().peak_working_memory();
    for memory in (1_000..=used).step_by(8) {
      let limits = Limits::new().with_working_memory(memory);
      let Ok(report) = Prober::new().with_limits(limits).probe_bytes(&bytes) else {
        continue;
      };
      assert!(!warns(&report, DISAGREES), "within {memory}");
      stopped += u32::from(report.completeness().record().exhausted(&Limit::WorkingMemory));
    }
  }
  assert!(stopped > 0);
}

#[test]
fn a_limit_hides_nothing_that_the_walk_had_read_of_an_entry() {
  let first = tracks("A_TEST").build().unwrap();
  let length = first.len() as u64;
  let cluster = Element::new(CLUSTER, [0; 40]).build().unwrap();
  let behind = [&first[..], &cluster, &first].concat();
  let last = length + cluster.len() as u64;
  for (offset, label, wrong) in [
    (0, CLUSTER, false),
    (0, TAGS, true),
    // Into the header and the payload that were read as well.
    (2, CLUSTER, true),
    (30, TRACKS, true),
  ] {
    let entries = |start| {
      vec![
        indexed(TRACKS, start),
        indexed(TRACKS, start + last),
        indexed(label, start + length + offset),
      ]
    };
    for bytes in segments(&entries, &behind) {
      let free = Prober::new().probe_bytes(&bytes).unwrap().usage().clone();
      let mut told = Vec::new();
      for units in 1..free.work_units() {
        let prober = Prober::new().with_limits(Limits::new().with_work_units(units));
        let Ok(report) = prober.probe_bytes(&bytes) else {
          continue;
        };
        details(&report);
        told.push(warns(&report, DISAGREES));
      }
      // The last two units go to the second `Tracks` and its entry, and the one before those to the cluster, whose
      // refusal leaves its header read.
      let refused = told.len() - 3;
      assert_eq!(told[refused..], [wrong; 3], "{label:x} at {offset}: {told:?}");
      assert!(told[..refused].iter().all(|told| !told));
      // No limit of the storage gives a warning of an entry that is right.
      for memory in (500..free.peak_working_memory() + 500).step_by(16) {
        let prober = Prober::new().with_limits(Limits::new().with_working_memory(memory));
        if let Ok(report) = prober.probe_bytes(&bytes) {
          assert!(
            wrong || !warns(&report, DISAGREES),
            "{label:x} at {offset} within {memory}"
          );
        }
      }
    }
  }
}
