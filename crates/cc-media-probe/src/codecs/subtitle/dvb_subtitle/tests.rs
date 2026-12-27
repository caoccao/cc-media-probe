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

//! The reader of a DVB subtitle stream's first segment headers on the fixtures, over packets, and on each fault of its
//! segments, and its mapping.

use super::{DvbSubtitleHeader, Format, Framed, Pages};
use crate::Limits;
use crate::codecs::reading::{Mapped, Parser, assemble, deliver, read, unstated, verify};
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::details::{CodecDetails, DvbSubtitleDetails};
use crate::input::{Budget, NoOptionalMemory};
use crate::model::{Provenance, Size};

const SEGMENTS: Format = Format {
  framed: Framed::Segments,
  pages: None,
};
const DATA_FIELD: Format = Format {
  framed: Framed::DataField,
  pages: None,
};
const PAGED: Format = Format {
  framed: Framed::Segments,
  pages: Some(Pages {
    composition: 1,
    ancillary: 2,
  }),
};

/// A segment of `kind` and `page` whose data are `data`.
fn segment(kind: u8, page: u8, data: &[u8]) -> Vec<u8> {
  let length = u16::try_from(data.len()).unwrap().to_be_bytes();
  [&[0x0f, kind, 0, page][..], &length, data].concat()
}

/// A page composition segment of `page` and `state`, without a region.
fn composition(page: u8, state: u8) -> Vec<u8> {
  segment(0x10, page, &[30, state << 2])
}

/// A display definition segment of `page` for a display of `width` by `height`.
fn definition(page: u8, width: u16, height: u16) -> Vec<u8> {
  let [wide, narrow] = width.checked_sub(1).unwrap().to_be_bytes();
  let [tall, short] = height.checked_sub(1).unwrap().to_be_bytes();
  segment(0x14, page, &[0x10, wide, narrow, tall, short])
}

fn size(width: u64, height: u64) -> Size {
  Size::new(width, height).unwrap()
}

fn details(mapped: Mapped) -> DvbSubtitleDetails {
  match mapped.details {
    CodecDetails::DvbSubtitle(details) => details,
    other => panic!("{other:?}"),
  }
}

fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

/// How a stream of `packets` ends, and its header.
fn packets(format: Format, packets: &[Vec<u8>]) -> (Assembled<DvbSubtitleHeader, ()>, DvbSubtitleHeader) {
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = Assembler::<Parser<DvbSubtitleHeader>>::new((Framing::Packet, format));
  for packet in packets {
    if assembler.start_packet(&mut budget, Some(packet.len())) {
      assembler.offer(&mut budget, &mut NoOptionalMemory, packet, true);
    }
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (assembler.ending().unwrap().clone(), assembler.into_established())
}

#[test]
fn reads_a_display_with_a_window_and_the_page_after_it() {
  let mapped = verify::<DvbSubtitleHeader>(SEGMENTS, "dvb-subtitle/segments");
  let canvas = Some((size(1_920, 1_080), Provenance::Bitstream));
  assert_eq!(mapped.subtitle.canvas_size, canvas);
  let details = details(mapped);
  assert_eq!(
    (
      details.display_definition_version_number(),
      details.display_window_flag(),
      details.display_width(),
      details.display_height()
    ),
    (Some(2), Some(true), Some(1_919), Some(1_079))
  );
  assert_eq!(
    [
      details.display_window_horizontal_position_minimum(),
      details.display_window_horizontal_position_maximum(),
      details.display_window_vertical_position_minimum(),
      details.display_window_vertical_position_maximum(),
    ],
    [Some(600), Some(1_319), Some(504), Some(1_079)]
  );
  assert_eq!(details.composition_page_identifier(), Some(1));
  assert_eq!(
    (
      details.page_time_out(),
      details.page_version_number(),
      details.page_state()
    ),
    (Some(30), Some(1), Some(2))
  );
}

#[test]
fn a_page_without_a_display_definition_has_the_default_display() {
  let mapped = verify::<DvbSubtitleHeader>(DATA_FIELD, "dvb-subtitle/data-field");
  let canvas = Some((size(720, 576), Provenance::Declared));
  assert_eq!(mapped.subtitle.canvas_size, canvas);
  assert_eq!(details(mapped).display_window_flag(), None);
  // A display definition stands for its own display set alone, which the end segment ends.
  let ended = [definition(1, 1_280, 720), segment(0x80, 1, &[]), composition(1, 1)].concat();
  assert_eq!(
    read::<DvbSubtitleHeader>(SEGMENTS, &ended).1.subtitle.canvas_size,
    canvas
  );
}

#[test]
fn the_pages_that_the_container_names_tell_the_service_apart() {
  let mapped = verify::<DvbSubtitleHeader>(PAGED, "dvb-subtitle/other-page");
  let canvas = Some((size(1_280, 720), Provenance::Bitstream));
  assert_eq!(mapped.subtitle.canvas_size, canvas);
  assert_eq!(details(mapped).composition_page_identifier(), Some(1));
  // A display definition of another service is not this one's, and neither is a page that shares its data alone.
  let other = [definition(3, 1_280, 720), composition(2, 1), composition(1, 1)].concat();
  let (_, mapped) = read::<DvbSubtitleHeader>(PAGED, &other);
  assert_eq!(
    mapped.subtitle.canvas_size,
    Some((size(720, 576), Provenance::Declared))
  );
  assert_eq!(details(mapped).composition_page_identifier(), Some(1));
}

#[test]
fn a_display_definition_stands_for_the_composition_of_the_next_packet() {
  let (ending, header) = packets(SEGMENTS, &[definition(1, 1_280, 720), composition(1, 2)]);
  assert_eq!(ending, Assembled::Parsed(header));
  assert_eq!(
    (header.values.0.display_width, header.values.0.page_state),
    (Some(1_279), Some(2))
  );
  // In a PES packet's data field too, whose end marker ends the first packet's segments, whatever follows it.
  let field = |segments: Vec<u8>, after: &[u8]| [&[0x20, 0][..], &segments, &[0xff], after].concat();
  let (ending, header) = packets(
    DATA_FIELD,
    &[
      field(definition(1, 1_280, 720), &[0x0f, 0x10]),
      field(composition(1, 2), &[]),
    ],
  );
  assert_eq!(ending, Assembled::Parsed(header));
  assert_eq!(header.values.0.display_height, Some(719));
  // One that its packet cut does not, and neither does anything else of a packet without a composition.
  let cut = definition(1, 1_280, 720)[..9].to_vec();
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = Assembler::<Parser<DvbSubtitleHeader>>::new((Framing::Packet, SEGMENTS));
  assert!(assembler.start_packet(&mut budget, None));
  assembler.offer(&mut budget, &mut NoOptionalMemory, &cut, false);
  assert!(assembler.start_packet(&mut budget, Some(8)));
  assembler.offer(&mut budget, &mut NoOptionalMemory, &composition(1, 1), true);
  assert!(
    matches!(assembler.ending(), Some(Assembled::Parsed(header)) if header.values.0.display_window_flag.is_none())
  );
  let (ending, header) = packets(SEGMENTS, &[segment(0x12, 1, &[1; 6])]);
  assert!(matches!(ending, Assembled::Ended { fields: false, .. }));
  assert_eq!(header, DvbSubtitleHeader::default());
  let (ending, header) = packets(SEGMENTS, &[definition(1, 1_280, 720)]);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }));
  assert_eq!(header.values.0.display_width, Some(1_279));
}

#[test]
fn each_fault_of_a_segment_is_malformed_where_it_stands() {
  let mut past = segment(0x13, 1, &[0; 4]);
  past.pop();
  for (format, bytes) in [
    // No synchronization byte, another data identifier, another subtitle stream, and a segment past its packet.
    (SEGMENTS, vec![0x0e; 8]),
    (DATA_FIELD, [&[0x21, 0][..], &composition(1, 1)].concat()),
    (DATA_FIELD, [&[0x20, 1][..], &composition(1, 1)].concat()),
    (SEGMENTS, past),
    // A display definition too short for its display, or for the window that it announces, and a page without a state.
    (SEGMENTS, segment(0x14, 1, &[0; 4])),
    (SEGMENTS, segment(0x14, 1, &[8, 0, 9, 0, 9, 0, 0])),
    (SEGMENTS, segment(0x10, 1, &[30])),
  ] {
    assert_eq!(
      read::<DvbSubtitleHeader>(format, &bytes).0,
      Assembled::Malformed,
      "{bytes:?}"
    );
    let unknown = unstated::<DvbSubtitleHeader>(format, &[&bytes], &Limits::new()).0;
    assert_eq!(unknown, Some(Assembled::Malformed), "{bytes:?}");
  }
  // The end marker of a data field ends a stream without a composition, which no other packet can follow.
  let ended = [0x20, 0, 0xff];
  let stream = deliver::<DvbSubtitleHeader>(DATA_FIELD, Framing::Stream, &ended, &[&ended], &Limits::new());
  assert_eq!(stream, Assembled::Malformed);
}

#[test]
fn a_segment_past_the_end_leaves_the_fields_before_it_however_the_bytes_come() {
  let first = definition(1, 1_280, 720);
  // A second definition and an end of display set segment, each of more bytes than the stream holds, and a definition
  // too short for its display.
  for last in [
    &[0x0f, 0x14, 0, 1, 0xff, 0x3f, 0xff][..],
    &[0x0f, 0x80, 0, 1, 0, 9],
    &[0x0f, 0x14, 0, 1, 0, 3],
  ] {
    let bytes = [&first[..], last].concat();
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for framing in [Framing::Packet, Framing::Stream] {
      for pieces in [&[&bytes[..]][..], &singles] {
        let (ending, header) = assemble::<DvbSubtitleHeader>(SEGMENTS, framing, &bytes, pieces, &Limits::new());
        assert_eq!(ending, Assembled::Malformed, "{last:?} {framing:?}");
        assert_eq!(header.values.0.display_width, Some(1_279), "{last:?} {framing:?}");
      }
    }
  }
}

#[test]
fn a_segment_longer_than_its_fields_is_read_as_far_as_they_go() {
  let mut longer = definition(1, 1_280, 720);
  longer[5] = 9;
  longer.extend([1, 2, 3, 4]);
  let bytes = [longer, composition(1, 1)].concat();
  let (ending, mapped) = read::<DvbSubtitleHeader>(SEGMENTS, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(
    mapped.subtitle.canvas_size,
    Some((size(1_280, 720), Provenance::Bitstream))
  );
}

#[test]
fn warns_of_values_that_the_specification_does_not_allow() {
  let mapped = |segments: &[Vec<u8>]| read::<DvbSubtitleHeader>(SEGMENTS, &segments.concat()).1;
  assert_eq!(codes(&mapped(&[composition(1, 3)])), ["dvb_subtitle.page_state"]);
  let large = mapped(&[definition(1, 4_097, 720), composition(1, 1)]);
  assert_eq!(codes(&large), ["dvb_subtitle.display_size"]);
  assert_eq!(large.subtitle.canvas_size, None);
  assert_eq!(details(large).display_width(), Some(4_096));
  let largest = mapped(&[definition(1, 4_096, 4_096), composition(1, 1)]);
  assert_eq!(
    largest.subtitle.canvas_size,
    Some((size(4_096, 4_096), Provenance::Bitstream))
  );
  // A window that ends before it starts, and one that passes the display.
  for window in [[0, 9, 0, 8, 0, 0, 0, 1], [0, 0, 0, 1, 0, 0, 2, 0]] {
    let data = [&[8, 0, 99, 0, 99][..], &window].concat();
    let windowed = mapped(&[segment(0x14, 1, &data), composition(1, 1)]);
    assert_eq!(codes(&windowed), ["dvb_subtitle.display_window"]);
    assert_eq!(
      windowed.subtitle.canvas_size,
      Some((size(100, 100), Provenance::Bitstream))
    );
  }
}
