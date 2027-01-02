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

//! The packets of a `ZSTR` stream offered to its header assembler, with the `zlib` feature (`docs/design/toy-format.md`
//! section 2.4; plan Phase 3, task 16): a zlib stream that is damaged gives its packet's parser the bytes inflated
//! before the damage, and no end, as the maintainer chose at the review of plan revision 372, beside the warning
//! `toy.bad_body`; the decompressed output that a header needs; and the inflater's buffers, which the stream requires.

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFraming, ToyRepresentation};
use cc_media_probe_testkit::builder::zlib_stored;

use super::headers::{PARAMETER, diagnostics, headers, reported, setup};
use crate::completeness::{HeaderState, Part, PartReason, Reason, ReasonKind};
use crate::model::Size;
use crate::{Limit, Limits, MediaReport};

/// The file of a stream of compressed packets, number 1, and the packets of `payloads`, each a packet's payload after
/// its stream number, and a title after them, in memory under `limits`.
fn compressed(payloads: &[Vec<u8>], limits: &Limits) -> MediaReport {
  let mut elements = vec![ToyElement::compressed_stream(
    1,
    ToyFraming::Packet,
    ToyRepresentation::OneByteLengths,
    *b"TCOD",
  )];
  elements.extend(payloads.iter().map(|payload| ToyElement::packet(1, payload)));
  elements.push(ToyElement::title("After"));
  reported(elements, limits)
}

/// A zlib stream of `data` whose Adler-32 is wrong.
pub(super) fn wrong_checksum(data: &[u8]) -> Vec<u8> {
  let mut stream = zlib_stored(data);
  if let Some(last) = stream.last_mut() {
    *last ^= 1;
  }
  stream
}

#[test]
fn parses_a_header_from_the_inflated_bytes_of_each_packet() {
  let report = compressed(&[zlib_stored(&setup(1)), zlib_stored(&PARAMETER)], &Limits::new());
  assert_eq!(headers(&report), [(HeaderState::Parsed, None)]);
  assert_eq!(report.streams()[0].video().unwrap().coded_size(), Size::new(320, 240));
  assert_eq!(report.usage().decompressed_output(), 12);
  assert!(report.completeness().is_complete());
}

/// The prefix of a zlib stream of `data` that breaks off after the first `count` bytes of it, which one stored block
/// holds behind the 2 bytes of the stream's header and the 5 of its own (RFC 1950 section 2.2; RFC 1951 section 3.2.4).
fn broken_off(data: &[u8], count: usize) -> Vec<u8> {
  zlib_stored(data)[..count.checked_add(7).unwrap()].to_vec()
}

#[test]
fn reads_the_bytes_of_a_damaged_packet_before_the_damage_and_goes_on_in_the_next() {
  // A packet whose checksum is wrong breaks off after its setup, which stands for the next packet. Each damaged packet
  // is a bad body.
  let boundary = compressed(&[wrong_checksum(&setup(1)), zlib_stored(&PARAMETER)], &Limits::new());
  assert_eq!(headers(&boundary), [(HeaderState::Parsed, None)]);
  // A build for fuzzing has miniz_oxide skip the Adler-32, so that random input gets past it: there the checksum is no
  // damage, and the header is parsed all the same.
  let checksum = if cfg!(fuzzing) {
    Vec::new()
  } else {
    vec![("toy.bad_body".to_owned(), Some(27), None)]
  };
  assert_eq!(diagnostics(&boundary), checksum);
  // Bytes after the zlib stream are damage too, where the stream still waits once it ended; a stream whose header the
  // packet's bytes completed never reads them.
  let trailing = compressed(
    &[[zlib_stored(&setup(1)), vec![0]].concat(), zlib_stored(&PARAMETER)],
    &Limits::new(),
  );
  assert_eq!(headers(&trailing), [(HeaderState::Parsed, None)]);
  assert_eq!(diagnostics(&trailing), [("toy.bad_body".to_owned(), Some(27), None)]);
  let unread = compressed(&[[zlib_stored(&setup(0)), vec![0]].concat()], &Limits::new());
  assert_eq!(headers(&unread), [(HeaderState::Parsed, None)]);
  assert_eq!(diagnostics(&unread), []);
}

#[test]
fn a_unit_that_damage_breaks_off_is_no_malformed_one_and_a_later_packet_can_give_the_header() {
  // A zlib stream that the packet's end cuts after each byte of a setup of one parameter and its parameters. No byte
  // contradicts the codec, so the damage alone is warned of, where a plain packet of the same bytes is malformed. With
  // no later packet the header is the one that the damage hides, malformed for it where no setup was read and parsed in
  // part behind one, whose size the report has. The next packet gives the whole header, or the parameters of a setup
  // read before the damage (the maintainer's choice at the review of plan revision 372).
  let header = [setup(1), PARAMETER.to_vec()].concat();
  let damaged = Reason::of_kind(ReasonKind::DamagedStructure);
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  let bad_body = vec![("toy.bad_body".to_owned(), Some(27), None)];
  for count in 0..header.len() {
    let broken = broken_off(&header, count);
    let setup_read = count >= setup(1).len();
    let alone = compressed(std::slice::from_ref(&broken), &Limits::new());
    let (state, size) = if setup_read {
      let size = Size::new(320, 240);
      (
        (HeaderState::PartiallyParsedForLackOfBytes, Some(truncated.clone())),
        size,
      )
    } else {
      ((HeaderState::Malformed, Some(damaged.clone())), None)
    };
    assert_eq!(headers(&alone), [state], "{count}");
    assert_eq!(alone.streams()[0].video().unwrap().coded_size(), size, "{count}");
    assert_eq!(diagnostics(&alone), bad_body, "{count}");
    let next = if setup_read { PARAMETER.to_vec() } else { header.clone() };
    let found = compressed(&[broken, zlib_stored(&next)], &Limits::new());
    assert_eq!(headers(&found), [(HeaderState::Parsed, None)], "{count}");
    assert!(found.completeness().is_complete(), "{count}");
    assert_eq!(diagnostics(&found), bad_body, "{count}");
  }
  let plain = reported(
    vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, &header[..3]),
    ],
    &Limits::new(),
  );
  assert_eq!(headers(&plain), [(HeaderState::Malformed, Some(damaged))]);
  assert_eq!(diagnostics(&plain).len(), 1);
}

#[test]
fn ends_the_stream_where_the_decompressed_output_leaves_its_header_unread() {
  let report = compressed(&[zlib_stored(&setup(0))], &Limits::new().with_decompressed_output(4));
  assert_eq!(
    headers(&report),
    [(
      HeaderState::NotFoundWithinBudget,
      Some(Reason::exhausted(Limit::DecompressedOutput))
    )]
  );
  let record = report.completeness().record();
  assert_eq!(record.first_stopped(&Limit::DecompressedOutput), Some(&Part::Headers));
  assert_eq!(report.usage().decompressed_output(), 4);
}

#[test]
fn ends_the_stream_where_its_inflater_does_not_fit_and_walks_on() {
  // The inflater's state and its window of 32 KiB are buffers that the stream requires: a working memory that holds
  // the walk and not them ends the stream alone, and the title after the packet is kept.
  let payload = [zlib_stored(&setup(0))];
  let peak = compressed(&payload, &Limits::new()).usage().peak_working_memory();
  let report = compressed(&payload, &Limits::new().with_working_memory(peak - 32_768));
  assert_eq!(
    headers(&report),
    [(
      HeaderState::NotFoundWithinBudget,
      Some(Reason::exhausted(Limit::WorkingMemory))
    )]
  );
  assert_eq!(report.tag_sets()[0].tags().len(), 1);
}

/// The bits of a DEFLATE stream (RFC 1951 section 3.1.1): data elements packed from their least significant bit, and
/// Huffman codes from their most significant.
#[derive(Default)]
struct Bits {
  bytes: Vec<u8>,
  used: u32,
}

impl Bits {
  fn bit(&mut self, bit: u32) {
    if self.used.is_multiple_of(8) {
      self.bytes.push(0);
    }
    *self.bytes.last_mut().unwrap() |= u8::try_from(bit).unwrap() << (self.used % 8);
    self.used = self.used.wrapping_add(1);
  }

  fn value(&mut self, value: u32, count: u32) {
    for index in 0..count {
      self.bit((value >> index) & 1);
    }
  }

  fn code(&mut self, code: u32, count: u32) {
    for index in (0..count).rev() {
      self.bit((code >> index) & 1);
    }
  }

  /// A literal byte in the fixed Huffman codes (RFC 1951 section 3.2.6).
  fn literal(&mut self, byte: u8) {
    if byte < 144 {
      self.code(0x30 + u32::from(byte), 8);
    } else {
      // 0x190 to 0x1ff for 144 to 255
      self.code(u32::from(byte) + 0x100, 9);
    }
  }
}

#[test]
fn offers_a_compressed_packet_with_no_length_until_its_inflate_ends() {
  // A zlib stream of 21 bytes whose one block of fixed Huffman codes inflates to a setup of 100 parameters and the
  // parameters, all zero, 210 bytes, the last 199 of them a match at distance 1 (RFC 1951 section 3.2.6). The
  // packet's compressed length would make the parameters unit run past the packet, which the parser calls malformed
  // at its kind byte; the length of its inflated bytes is unknown until the inflate ends, as the maintainer's approval
  // of plan revision 116 asked.
  let mut bits = Bits::default();
  bits.value(1, 1);
  bits.value(1, 2);
  for byte in [1, 6, 1, 64, 0, 240, 100, 0, 2, 200, 0] {
    bits.literal(byte);
  }
  // length 199: code 283 with the extra 4; distance 1: code 0; the end of the block: code 256
  bits.code(0xc3, 8);
  bits.value(4, 5);
  bits.code(0, 5);
  bits.code(0, 7);
  let inflated = [&[1, 6, 1, 64, 0, 240, 100, 0, 2, 200][..], &[0; 200]].concat();
  let stream = [
    &[0x78, 0x01][..],
    &bits.bytes,
    &cc_media_probe_testkit::builder::adler32(&inflated).to_be_bytes(),
  ]
  .concat();
  assert_eq!(stream.len(), 21);
  let report = compressed(&[stream], &Limits::new());
  assert_eq!(headers(&report), [(HeaderState::Parsed, None)]);
  assert_eq!(report.usage().decompressed_output(), 210);
}

#[test]
fn lets_the_end_of_a_compressed_packet_answer_a_parser_that_asks_beyond_the_limit() {
  // Under a per-stream header limit of 16 bytes, the setup and the continuation's 8 fill it exactly: the parser then
  // asks for the kind byte of a next unit, which the end of the packet's inflate answers, and the parameters come in
  // the next packet (the first finding of the review of plan revision 117).
  let limits = Limits::new().with_header_bytes_per_stream(16);
  let report = compressed(&[zlib_stored(&setup(1)), zlib_stored(&PARAMETER)], &limits);
  assert_eq!(headers(&report), [(HeaderState::Parsed, None)]);
  assert!(report.completeness().is_complete());
}

#[test]
fn tells_the_parser_a_compressed_packet_s_end_and_length_with_its_last_bytes() {
  // The step that ends a packet's zlib stream gives its output with the packet's end, so the setup's call is its
  // packet's only one: 16 work units hold the four elements, the setup's 8 bytes and the parameters' 4, where a second
  // call at the end would examine the setup again (the second finding of the review of plan revision 118).
  let report = compressed(
    &[zlib_stored(&setup(1)), zlib_stored(&PARAMETER)],
    &Limits::new().with_work_units(16),
  );
  assert_eq!(headers(&report), [(HeaderState::Parsed, None)]);
  assert_eq!(report.usage().work_units(), 16);
  // A packet of 7 bytes, too short for a setup, is malformed at its kind byte, as a plain one is, where the limit
  // holds them. Where the limit holds 1 byte, the next shows that more follow, and the limit ends the stream: only the
  // packet's end, beyond the limit, would tell its length, as the maintainer chose at that review.
  let short = &setup(0)[..7];
  let malformed = [(
    HeaderState::Malformed,
    Some(Reason::of_kind(ReasonKind::DamagedStructure)),
  )];
  let limits = |limit| Limits::new().with_header_bytes_per_stream(limit);
  for limit in [9, 16] {
    let elements = vec![
      ToyElement::toy_stream(1, ToyFraming::Packet),
      ToyElement::packet(1, short),
    ];
    assert_eq!(headers(&reported(elements, &limits(limit))), malformed);
  }
  assert_eq!(headers(&compressed(&[zlib_stored(short)], &limits(16))), malformed);
  let cut = compressed(&[zlib_stored(short)], &limits(9));
  assert_eq!(
    headers(&cut),
    [(
      HeaderState::NotFoundWithinBudget,
      Some(Reason::exhausted(Limit::HeaderBytesPerStream))
    )]
  );
  assert_eq!(cut.usage().decompressed_output(), 2);
}

#[test]
fn inflates_at_most_a_piece_of_a_packet_beyond_what_its_stream_takes() {
  // A header of 8 bytes and 20,000 bytes of padding inflate from a few dozen bytes: a step of the inflater gives a
  // stream's assembler at most a piece of 4 KiB, so the stream that its first piece completes leaves the rest of the
  // decompressed output to the next stream's header (the third finding of the review of plan revision 117).
  let long = miniz_oxide::deflate::compress_to_vec_zlib(&[setup(0), vec![0; 20_000]].concat(), 9);
  let stream =
    |number| ToyElement::compressed_stream(number, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD");
  let elements = vec![
    stream(1),
    stream(2),
    ToyElement::packet(1, &long),
    ToyElement::packet(2, &zlib_stored(&setup(0))),
  ];
  let report = reported(elements, &Limits::new().with_decompressed_output(4_104));
  assert_eq!(
    headers(&report),
    [(HeaderState::Parsed, None), (HeaderState::Parsed, None)]
  );
  assert_eq!(report.usage().decompressed_output(), 4_104);
}

#[test]
fn warns_of_damage_that_the_inflate_reaches_before_the_stream_s_header() {
  // The step that ends a zlib stream with a byte after it gives its output, and the damage is a bad body unless those
  // bytes gave the stream its header: here a kind byte that no unit has makes the header malformed, with a warning of
  // its own, since the bytes before the damage show it, and a payload ends a packet before the header's next (the
  // second finding of the review of plan revision 118).
  let damaged = |unit: &[u8]| [zlib_stored(unit), vec![0]].concat();
  let malformed = compressed(&[damaged(&[3])], &Limits::new());
  assert_eq!(
    headers(&malformed),
    [(
      HeaderState::Malformed,
      Some(Reason::of_kind(ReasonKind::DamagedStructure))
    )]
  );
  assert_eq!(
    diagnostics(&malformed),
    [
      ("toy.bad_body".to_owned(), Some(27), None),
      ("toy.malformed_header".to_owned(), Some(27), Some(0)),
    ]
  );
  let payload = compressed(&[damaged(&[0, 0]), zlib_stored(&setup(0))], &Limits::new());
  assert_eq!(headers(&payload), [(HeaderState::Parsed, None)]);
  assert_eq!(diagnostics(&payload), [("toy.bad_body".to_owned(), Some(27), None)]);
}

#[test]
fn inflates_no_more_of_a_packet_than_its_stream_can_take_and_a_byte_that_shows_more_follow() {
  // A per-stream header limit of 9 bytes leaves the stream 1 byte beside the continuation: the kind byte of a payload
  // that fills a packet of 22 bytes ends the packet's part of the header, and the 28 bytes of decompressed output left
  // keep all four declarations of 7 bytes after it (the third finding of the review of plan revision 118).
  let payload = [&[0, 20][..], &[9; 20]].concat();
  let declarations =
    (2..6).map(|number| ToyElement::compressed_declarations(&[ToyElement::toy_stream(number, ToyFraming::Packet)]));
  let mut elements = vec![
    ToyElement::compressed_stream(1, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD"),
    ToyElement::packet(1, &zlib_stored(&payload)),
  ];
  elements.extend(declarations);
  let limits = Limits::new()
    .with_header_bytes_per_stream(9)
    .with_decompressed_output(29);
  let report = reported(elements, &limits);
  assert_eq!(report.streams().len(), 5);
  assert_eq!(report.usage().decompressed_output(), 29);
  // Where the stream can take no more, a step gives 1 byte, which shows that the packet goes on: a setup that fills a
  // limit of 16 bytes, with a payload after it in its packet, costs 9 bytes of the packet's 30.
  let report = compressed(
    &[zlib_stored(&[setup(1), payload].concat())],
    &Limits::new().with_header_bytes_per_stream(16),
  );
  assert_eq!(
    headers(&report),
    [(
      HeaderState::PartiallyParsedForLackOfBytes,
      Some(Reason::exhausted(Limit::HeaderBytesPerStream))
    )]
  );
  assert_eq!(report.usage().decompressed_output(), 9);
}

#[test]
fn inflates_nothing_for_a_stream_whose_limit_holds_no_byte_beside_its_continuation() {
  // A per-stream header limit of 0, or of the continuation's 8 bytes, holds no byte of a header: the packet is not
  // inflated, and the 28 bytes of decompressed output keep all four declarations of 7 bytes after it (the fourth
  // finding of the review of plan revision 117).
  let declarations =
    (2..6).map(|number| ToyElement::compressed_declarations(&[ToyElement::toy_stream(number, ToyFraming::Packet)]));
  let mut elements = vec![
    ToyElement::compressed_stream(1, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD"),
    ToyElement::packet(1, &zlib_stored(&setup(0))),
  ];
  elements.extend(declarations);
  for limit in [0, 8] {
    let limits = Limits::new()
      .with_header_bytes_per_stream(limit)
      .with_decompressed_output(28);
    let report = reported(elements.clone(), &limits);
    assert_eq!(report.streams().len(), 5);
    assert_eq!(
      headers(&report)[0],
      (
        HeaderState::NotFoundWithinBudget,
        Some(Reason::exhausted(Limit::HeaderBytesPerStream))
      )
    );
    assert_eq!(report.usage().decompressed_output(), 28);
  }
  // Each stream that its first packet ends is recorded there, in the order of the packets rather than of the streams.
  let elements = vec![
    ToyElement::toy_stream(1, ToyFraming::Packet),
    ToyElement::compressed_stream(2, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD"),
    ToyElement::packet(2, &zlib_stored(&setup(0))),
    ToyElement::packet(1, &setup(0)),
  ];
  let report = reported(elements, &Limits::new().with_header_bytes_per_stream(0));
  let streams: Vec<_> = report.completeness().reasons().iter().map(PartReason::stream).collect();
  assert_eq!(streams, [Some(1), Some(0)]);
}
