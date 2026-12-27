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

//! The reader of a PGS stream's first composition on the fixtures and on each fault of its segments, and its mapping.

use super::{Format, PgsHeader};
use crate::Limits;
use crate::codecs::reading::{Mapped, assemble, deliver, faulty_from, offered, read, unstated, verify};
use crate::codecs::{Assembled, Framing};
use crate::details::{CodecDetails, PgsDetails};
use crate::model::{Provenance, Size};

/// A segment of `kind` whose data are `data`.
fn segment(kind: u8, data: &[u8]) -> Vec<u8> {
  let size = u16::try_from(data.len()).unwrap().to_be_bytes();
  [&[kind][..], &size, data].concat()
}

/// The data of a composition of 1920 by 1080, of `state` and `update`, whose `count` objects take `objects` bytes.
fn composition(state: u8, update: u8, count: u8, objects: usize) -> Vec<u8> {
  let fixed = [7, 0x80, 4, 0x38, 0x10, 1, 0xae, state, update, 5, count];
  [&fixed[..], &vec![0; objects]].concat()
}

fn details(mapped: Mapped) -> PgsDetails {
  match mapped.details {
    CodecDetails::Pgs(details) => details,
    other => panic!("{other:?}"),
  }
}

fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

#[test]
fn reads_the_first_composition_of_each_representation() {
  for (format, name) in [(Format::Segments, "pgs/segments"), (Format::File, "pgs/file-segments")] {
    let mapped = verify::<PgsHeader>(format, name);
    let canvas = (Size::new(1_920, 1_080).unwrap(), Provenance::Bitstream);
    assert_eq!(mapped.subtitle.canvas_size, Some(canvas), "{name}");
    assert_eq!(mapped.subtitle.text_encoding, None);
    let details = details(mapped);
    assert_eq!(
      (details.video_width(), details.video_height()),
      (Some(1_920), Some(1_080))
    );
    assert_eq!(
      (details.frame_rate_code(), details.composition_number()),
      (Some(0x10), Some(430))
    );
    assert_eq!(
      (details.composition_state(), details.palette_update_flag()),
      (Some(0x80), Some(0))
    );
    assert_eq!(
      (details.palette_identifier(), details.composition_object_count()),
      (Some(0), Some(1))
    );
  }
}

#[test]
fn passes_the_segments_before_the_composition_over() {
  let composed = segment(0x16, &composition(0, 0, 0, 0));
  let before = [segment(0x15, &[9; 400]), segment(0x14, &[]), segment(0x80, &[])].concat();
  let bytes = [&before[..], &composed].concat();
  assert!(matches!(
    read::<PgsHeader>(Format::Segments, &bytes).0,
    Assembled::Parsed(_)
  ));
  // The segments passed over take no work beyond their headers, and in a stream no storage.
  for framing in [Framing::Packet, Framing::Stream] {
    let length = (framing == Framing::Packet).then_some(bytes.len());
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for pieces in [&[&bytes[..]][..], &singles] {
      let (ending, _, work) = offered::<PgsHeader>(Format::Segments, framing, length, pieces, &Limits::new());
      assert!(matches!(ending, Some(Assembled::Parsed(_))), "{framing:?}");
      assert!(work < 100, "{work}");
    }
  }
}

#[test]
fn a_packet_without_a_composition_leaves_the_header_to_a_later_one() {
  let bytes = segment(0x15, &[1; 8]);
  for packet in [&bytes[..], &[]] {
    let (ending, header) = assemble::<PgsHeader>(Format::Segments, Framing::Packet, packet, &[packet], &Limits::new());
    assert!(matches!(ending, Assembled::Ended { fields: false, .. }), "{ending:?}");
    assert_eq!(header.values, PgsHeader::default().values);
  }
  // A stream that ends between two segments lacks bytes.
  let stream = deliver::<PgsHeader>(Format::Segments, Framing::Stream, &bytes, &[&bytes], &Limits::new());
  assert!(matches!(stream, Assembled::Ended { fields: false, .. }));
}

#[test]
fn each_fault_of_a_segment_is_malformed_where_it_stands() {
  let past = [&[0x15][..], &[0, 9], &[0; 8]].concat();
  for (format, bytes, place) in [
    // A type that the description does not list, a file without its magic number and a segment past the packet's end.
    (Format::Segments, segment(0x81, &[0; 4]), 1),
    (Format::File, [b"PX", &[0; 20][..]].concat(), 2),
    (Format::Segments, past, 3),
    // An end segment that holds data, a composition too short for its fields, and object counts that its size denies.
    (Format::Segments, segment(0x80, &[0; 2]), 3),
    (Format::Segments, segment(0x16, &[0; 10]), 3),
    (Format::Segments, segment(0x16, &composition(0, 0, 2, 15)), 14),
    (Format::Segments, segment(0x16, &composition(0, 0, 1, 17)), 14),
    // Objects that end within one: each takes 8 bytes, or 16.
    (Format::Segments, segment(0x16, &composition(0, 0, 1, 9)), 14),
    (Format::Segments, segment(0x16, &composition(0, 0, 1, 12)), 14),
    (Format::Segments, segment(0x16, &composition(0, 0, 2, 20)), 14),
  ] {
    let packet = read::<PgsHeader>(format, &bytes).0;
    assert_eq!(packet, Assembled::Malformed, "{bytes:?}");
    let unknown = unstated::<PgsHeader>(format, &[&bytes], &Limits::new()).0;
    assert_eq!(unknown, Some(Assembled::Malformed));
    if place < 3 {
      assert!(faulty_from::<PgsHeader>(format, &bytes, place) > 0);
    }
  }
  // One cropped object, and one that is not, fill their composition, and so do both together.
  for (count, objects) in [(1, 8), (1, 16), (2, 24)] {
    let bytes = segment(0x16, &composition(0, 0, count, objects));
    assert!(matches!(
      read::<PgsHeader>(Format::Segments, &bytes).0,
      Assembled::Parsed(_)
    ));
  }
}

#[test]
fn warns_of_values_that_the_description_does_not_list() {
  let mapped = |data: &[u8]| read::<PgsHeader>(Format::Segments, &segment(0x16, data)).1;
  assert_eq!(codes(&mapped(&composition(0x40, 0x80, 0, 0))), [""; 0]);
  assert_eq!(codes(&mapped(&composition(0x20, 0, 0, 0))), ["pgs.composition_state"]);
  assert_eq!(codes(&mapped(&composition(0, 1, 0, 0))), ["pgs.palette_update_flag"]);
  let mut flat = composition(0, 0, 0, 0);
  flat[2..4].fill(0);
  let flat = mapped(&flat);
  assert_eq!(codes(&flat), ["pgs.video_size"]);
  assert_eq!(flat.subtitle.canvas_size, None);
  assert_eq!(details(flat).video_height(), Some(0));
}
