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

//! The EBML target: the outcome of each kind of input, and many inputs made of sound documents without a `mismatch`.

use cc_media_probe_testkit::builder::ebml::EbmlElement;

use super::documents::Documents;
use super::ebml;
use super::entry::ebml_within;
use crate::Limits;
use crate::containers::matroska::ebml::Breaches;
use crate::fuzzing_entry_points::Parser;

/// The outcome of `input`.
fn outcome(input: &[u8]) -> String {
  let reached = ebml(input);
  assert_eq!(reached.parser(), Some(Parser::Ebml));
  reached.outcome().to_owned()
}

/// A document of an EBML header, a track list and a live cluster, with checksums.
fn document() -> Vec<u8> {
  let header = EbmlElement::master(
    0x1A45_DFA3,
    [EbmlElement::new(0x4282, "matroska"), EbmlElement::unsigned(0x4287, 4)],
  );
  let entry = EbmlElement::master(0xAE, [EbmlElement::unsigned(0xD7, 1), EbmlElement::new(0x86, "V_VP9")]);
  let tracks = EbmlElement::master(0x1654_AE6B, [entry.with_checksum()]).with_checksum();
  let cluster = EbmlElement::master(
    0x1F43_B675,
    [EbmlElement::unsigned(0xE7, 0), EbmlElement::new(0xEC, [0; 3])],
  );
  let segment = EbmlElement::master(0x1853_8067, [tracks, cluster.with_unknown_size(1)]).with_unknown_size(8);
  [header.with_checksum().build().unwrap(), segment.build().unwrap()].concat()
}

#[test]
fn names_the_outcome_of_each_kind_of_input() {
  let document = document();
  assert_eq!(outcome(&document), "walked");
  assert_eq!(outcome(&[document.clone(), document.clone()].concat()), "walked");
  assert_eq!(outcome(b""), "walked");
  assert_eq!(outcome(&document[..document.len() - 1]), "cut_short");
  assert_eq!(outcome(&document[..3]), "cut_short");
  // A `CRC-32` whose bytes the input ends inside.
  assert_eq!(outcome(&document[..9]), "cut_short");
  assert_eq!(outcome(b"RIFF"), "damaged");
  // Tags deeper than the walk goes, in elements whose ends tell where it goes on.
  let nested = (0..80).fold(EbmlElement::new(0x45A3, "TITLE"), |inside, _| {
    EbmlElement::master(0x67C8, [inside])
  });
  let tags = EbmlElement::master(0x1254_C367, [EbmlElement::master(0x7373, [nested])]).with_checksum();
  let segment = EbmlElement::master(0x1853_8067, [tags]);
  assert_eq!(outcome(&segment.build().unwrap()), "walked");
}

/// The review's case: more empty elements than the default limit has work units, which ended `walked`.
#[test]
fn ends_at_the_work_units() {
  let padding = [0xEC, 0x80];
  assert_eq!(outcome(&padding.repeat(2_000_000)), "walked");
  assert_eq!(outcome(&padding.repeat(2_000_001)), "limited");
}

/// The review's case, a header of 160,000 empty extensions ahead of its settings, for which the target's model searched
/// all that it had met at each question, and names of as many. Each takes a moment, where a search of all took minutes.
#[test]
fn walks_a_header_of_many_elements_as_fast_as_it_reads_them() {
  let header = |of_the_extensions: &[u8]| {
    let settings = [EbmlElement::unsigned(0x4287, 4), EbmlElement::unsigned(0x4285, 2)];
    let settings: Vec<u8> = settings.iter().flat_map(|setting| setting.build().unwrap()).collect();
    let header = EbmlElement::new(0x1A45_DFA3, [of_the_extensions, &settings].concat());
    let segment = EbmlElement::master(0x1853_8067, []);
    [header.build().unwrap(), segment.build().unwrap()].concat()
  };
  assert_eq!(outcome(&header(&[0x42, 0x81, 0x80].repeat(640_000))), "walked");
  let extension = |number: u32| {
    let name = EbmlElement::new(0x4283, format!("{number}"));
    EbmlElement::master(0x4281, [name]).build().unwrap()
  };
  let names: Vec<u8> = (0..160_000).flat_map(extension).collect();
  assert_eq!(outcome(&header(&names)), "walked");
}

/// The review's three cases, each a size of two bytes in a document that allows one: that of a `CRC-32`, of a `Void`
/// that ends past its parent, and of a `Void` of unknown size, which the target's model did not count.
#[test]
fn counts_the_size_of_every_element_whose_header_was_read() {
  let kind = [EbmlElement::new(0x4282, "webm"), EbmlElement::unsigned(0x42F3, 1)];
  let header = EbmlElement::master(0x1A45_DFA3, kind).build().unwrap();
  let checksum = EbmlElement::new(0xBF, [0; 4]).with_size_length(2);
  let overrun = [&[0xEC, 0x40, 0x7E][..]].concat();
  let unknown = EbmlElement::new(0xEC, []).with_unknown_size(2);
  for (element, expected) in [
    (checksum.build().unwrap(), "walked"),
    (overrun, "damaged"),
    (unknown.build().unwrap(), "damaged"),
    // Bytes that are no element have no size, and a header that its parent cuts is none.
    (vec![0x00, 0x40, 0x01], "damaged"),
    (vec![0xEC, 0x40], "damaged"),
  ] {
    let information = EbmlElement::new(0x1549_A966, element.clone());
    let segment = EbmlElement::master(0x1853_8067, [information]).build().unwrap();
    assert_eq!(outcome(&[header.clone(), segment].concat()), expected, "{element:x?}");
  }
}

/// Documents after one another, each by its own header, one whose sizes are longer than it allows among them.
/// What stands at the root and cannot is told by its first byte, so the size behind it breaks no limit of the document.
/// The fuzz run of plan revision 311 found this model to count it, once a header came in the pieces that a walk reads.
#[test]
fn counts_no_size_behind_what_cannot_stand_at_the_root() {
  let header = EbmlElement::master(
    0x1A45_DFA3,
    [EbmlElement::new(0x4282, "matroska"), EbmlElement::unsigned(0x42F3, 1)],
  );
  let header = header.build().unwrap();
  for behind in [
    &[0x49, 0x6B, 0x61, 0xFF, 0x3A][..],
    &[0x1A, 0x45, 0xDF, 0xA4, 0x40, 0x00],
    &[0x81, 0x40, 0x00],
  ] {
    assert_eq!(outcome(&[&header[..], behind].concat()), "damaged", "{behind:x?}");
  }
}

#[test]
fn walks_documents_by_their_own_headers() {
  let header = |settings: &[EbmlElement]| {
    let kind = [EbmlElement::new(0x4282, "webm")];
    EbmlElement::master(0x1A45_DFA3, [&kind, settings].concat())
      .build()
      .unwrap()
  };
  let segment = EbmlElement::master(0x1853_8067, [EbmlElement::new(0xEC, []).with_size_length(3)]);
  let segment = segment.build().unwrap();
  let short = header(&[EbmlElement::unsigned(0x42F3, 1), EbmlElement::unsigned(0x4287, 4)]);
  let input = [short, segment.clone(), header(&[]), segment].concat();
  assert_eq!(outcome(&input), "walked");
}

/// The review's case, two `Segment`s behind one header, and a header without one, each beside another document.
#[test]
fn walks_documents_of_one_segment_or_of_none_or_of_two() {
  let document = document();
  let segment = EbmlElement::master(0x1853_8067, []).build().unwrap();
  let header = EbmlElement::master(0x1A45_DFA3, [EbmlElement::new(0x4282, "webm")]);
  let header = header.build().unwrap();
  for parts in [
    vec![&header, &segment, &segment],
    vec![&segment, &segment],
    vec![&header, &header, &segment],
    vec![&header],
    vec![&document, &header],
    vec![&document, &segment, &document],
  ] {
    let input: Vec<u8> = parts.into_iter().flatten().copied().collect();
    assert_eq!(outcome(&input), "walked", "{input:x?}");
  }
}

/// A second Segment without its own header cannot be skipped when its size is unknown. The walk stops for the
/// repeated root even if another document follows. A limit before that header still ends the walk first.
#[test]
fn stops_at_a_repeated_segment_of_unknown_size() {
  let first = [0x18, 0x53, 0x80, 0x67, 0x80];
  let padding = [0xEC, 0x80];
  for length in 1..=8 {
    let repeat = EbmlElement::master(0x1853_8067, [])
      .with_unknown_size(length)
      .build()
      .unwrap();
    let input = [&first[..], &padding, &repeat].concat();
    assert_eq!(outcome(&input), "damaged");
    assert_eq!(outcome(&[input.clone(), document()].concat()), "damaged");
    assert_eq!(
      ebml_within(&input, &Limits::new().with_work_units(2)).outcome(),
      "limited"
    );
    assert_eq!(outcome(&[document(), repeat].concat()), "damaged");
  }
}

/// Every cut of a document, alone and behind a header that has none of its `Segment`, and each of their bytes changed
/// in turn to each of these.
#[test]
fn finds_what_the_bytes_hold_whatever_they_are() {
  let header = EbmlElement::master(0x1A45_DFA3, [EbmlElement::new(0x4282, "webm")]);
  let behind_a_header = [header.build().unwrap(), document()].concat();
  for document in [document(), behind_a_header] {
    for length in 0..document.len() {
      assert_ne!(outcome(&document[..length]), "mismatch", "{length}");
    }
    for place in 0..document.len() {
      for byte in [0x00, 0x01, 0x40, 0x7F, 0x80, 0x81, 0x90, 0xAE, 0xBF, 0xEC, 0xFF] {
        let mut changed = document.clone();
        changed[place] = byte;
        assert_ne!(outcome(&changed), "mismatch", "{place} {byte:#x}");
      }
    }
  }
}

/// The review of plan revision 300: the ID of an EBML header ends the document before it, whatever follows, as the walk
/// had it and the target's model had not. The input ends behind it or inside its size, the size is damaged, or the work
/// units end the walk there.
#[test]
fn an_identifier_alone_ends_a_document() {
  let empty = [0x1A, 0x45, 0xDF, 0xA3, 0x80];
  for (behind, expected) in [
    (&[][..], "walked"),
    (&[0x1A, 0x45, 0xDF], "cut_short"),
    (&[0x1A, 0x45, 0xDF, 0xA3], "cut_short"),
    (&[0x1A, 0x45, 0xDF, 0xA3, 0x40], "cut_short"),
    (&[0x1A, 0x45, 0xDF, 0xA3, 0x00], "damaged"),
    (&[0x1A, 0x45, 0xDF, 0xA3, 0x40, 0x00], "walked"),
  ] {
    assert_eq!(outcome(&[&empty, behind].concat()), expected, "{behind:x?}");
  }
  let limits = Limits::new().with_work_units(1);
  assert_eq!(ebml_within(&[empty, empty].concat(), &limits).outcome(), "limited");
}

/// The review of plan revision 295: the names of extensions that the walk's working memory does not hold, which it
/// leaves out, so that it can miss one that is repeated. The target takes that and what the walk finds where they fit.
#[test]
fn takes_the_names_that_the_walk_could_not_keep() {
  let extension = |length: usize| EbmlElement::master(0x4281, [EbmlElement::new(0x4283, "n".repeat(length))]);
  let document = |lengths: &[usize]| {
    let kind = [EbmlElement::new(0x4282, "webm")];
    let names: Vec<EbmlElement> = lengths.iter().map(|length| extension(*length)).collect();
    let header = EbmlElement::master(0x1A45_DFA3, [&kind[..], &names].concat());
    let segment = EbmlElement::master(0x1853_8067, []);
    [header.build().unwrap(), segment.build().unwrap()].concat()
  };
  let long = document(&[80_000, 80_000]);
  // Behind it a document whose names always fit, repeated too, and one whose own do not.
  let several = [long.clone(), document(&[9, 9]), long.clone()].concat();
  for memory in (0..=300_000).step_by(10_000) {
    let limits = Limits::new().with_working_memory(memory);
    for input in [&long, &several] {
      let reached = ebml_within(input, &limits);
      assert_ne!(reached.outcome(), "mismatch", "{memory}");
    }
  }
}

/// What the walk finds of the names is held to the header all the same: a repeated one that fits is found, and none is
/// where no name is repeated.
#[test]
fn holds_the_names_that_fit_to_what_the_walk_finds() {
  let name = |documents: &mut Documents, position: u64, length: usize| {
    documents.meet(0x4283);
    documents.name(0x4283, position, &"n".repeat(length));
  };
  let documents = |memory: u64, length: usize| {
    let mut documents = Documents::default().within(memory);
    documents.start(0);
    documents.enter_header();
    name(&mut documents, 10, length);
    name(&mut documents, 20, length);
    name(&mut documents, 30, length);
    documents.leave_header(true);
    documents.meet_segment();
    documents
  };
  let found = |position: Option<u64>| Breaches {
    repeated_extension: position,
    ..Breaches::default()
  };
  for (memory, expected) in [
    (1_000_000, [false, false, true, false]),
    // The second or the third can have been the first repeated one that was kept, or none.
    (100_000, [true, false, true, true]),
  ] {
    let documents = documents(memory, 50_000);
    let read = [None, Some(10), Some(20), Some(30)].map(|position| documents.broke(&found(position)));
    assert_eq!(read, expected, "{memory}");
  }
  let late = Breaches {
    late_read_version: Some(0),
    ..found(None)
  };
  assert!(!documents(100_000, 50_000).broke(&late));
}
