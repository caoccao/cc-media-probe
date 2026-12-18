/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The cases of the reviews of revisions 218 and 219: a wait keeps every field read before it, so that more room for the
//! header never turns a parsed header into a limit, every delivery costs the work of one call, a unit's header byte
//! judged before a wait is neither examined nor judged again, and the bytes after a record need only their length.

use super::super::unit::Kind;
use super::super::{Binding, Format, H264Header};
use super::support::{configuration, units, work};
use crate::Limits;
use crate::codecs::reading::{Fields, Parser, assemble, deliver, fixture, unstated_work};
use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
use crate::details::h264::Decimal;

/// The record of the fixture with the High-profile extension after its lists, 4:2:0 at 8 bits without an extension set:
/// 45 bytes.
fn extended() -> Vec<u8> {
  let mut bytes = fixture("h264/configuration-record");
  bytes.extend([0xfd, 0xf8, 0xf8, 0x00]);
  bytes
}

/// The work units of `pieces` of a packet of `format` whose length comes with its last piece.
fn unstated(format: Format, pieces: &[&[u8]]) -> u64 {
  unstated_work::<H264Header>(format, pieces, None).1
}

/// Asserts that `bytes` of `format` cost the work units of one call whatever the deliveries: every split in two and one
/// byte at a time, in each framing and in a packet whose length comes with its last piece (plan section 7.4, "Bound on
/// repeated work").
fn costs_one_call(format: Format, bytes: &[u8]) {
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  for framing in [Framing::Packet, Framing::Stream] {
    let whole = work(format, framing, bytes, &[bytes]);
    for at in 1..bytes.len() {
      let (head, tail) = bytes.split_at(at);
      assert_eq!(work(format, framing, bytes, &[head, tail]), whole, "{framing:?} {at}");
    }
    assert_eq!(work(format, framing, bytes, &singles), whole, "{framing:?}");
  }
  let whole = unstated(format, &[bytes]);
  for at in 1..bytes.len() {
    let (head, tail) = bytes.split_at(at);
    assert_eq!(unstated(format, &[head, tail]), whole, "{at}");
  }
  assert_eq!(unstated(format, &singles), whole);
}

#[test]
fn more_room_for_the_header_never_turns_a_parsed_header_into_a_limit() {
  let bytes = extended();
  let format = configuration(Binding::RecordOnly);
  let split = [&bytes[..8], &bytes[8..]];
  let room = |bytes: usize| {
    Limits::new().with_header_bytes_per_stream(u64::try_from(H264Header::CHARGE.checked_add(bytes).unwrap()).unwrap())
  };
  for framing in [Framing::Packet, Framing::Stream] {
    let mut parsed = false;
    for bytes_held in 1..=bytes.len().checked_mul(2).unwrap() {
      let ending = deliver::<H264Header>(format, framing, &bytes, &split, &room(bytes_held));
      let now = matches!(ending, Assembled::Parsed(_));
      assert!(now || !parsed, "{framing:?} {bytes_held} {ending:?}");
      parsed = now;
    }
    assert!(parsed, "{framing:?}");
  }
  // The rooms of the review: a stream whose room ends within the extension keeps the lists read and waits there.
  for bytes_held in 33..=37 {
    let ending = deliver::<H264Header>(format, Framing::Stream, &bytes, &split, &room(bytes_held));
    assert!(matches!(ending, Assembled::Parsed(_)), "{bytes_held} {ending:?}");
  }
}

#[test]
fn every_delivery_costs_the_work_of_one_call() {
  let record = configuration(Binding::RecordOnly);
  // The fixed fields alone, whose wait after the version keeps it.
  let fixed = [0x01, 0x64, 0x00, 0x28, 0xff, 0xe0, 0x00];
  assert_eq!(unstated(record, &fixed.chunks(1).collect::<Vec<_>>()), 7);
  costs_one_call(record, &fixed);
  costs_one_call(record, &extended());
  costs_one_call(record, &fixture("h264/configuration-record"));
  // Two sequence parameter set extensions, passed over.
  costs_one_call(
    record,
    &[
      0x01, 0x64, 0x00, 0x28, 0xff, 0xe0, 0x00, 0xfd, 0xf8, 0xf8, 0x02, 0x00, 0x03, 0x6d, 0x11, 0x40, 0x00, 0x02, 0x6d,
      0xd0,
    ],
  );
  costs_one_call(units(4), &fixture("h264/sample"));
  costs_one_call(Format::ByteStream, &fixture("h264/byte-stream"));
}

#[test]
fn a_header_byte_judged_before_a_wait_is_examined_once() {
  // The first slice of an IDR picture, whose header byte, the fifth, a stream judges before it waits for its end.
  let sample = [0x00, 0x00, 0x00, 0x04, 0x65, 0x88, 0x84, 0x00];
  let limits = Limits::new().with_work_units(5);
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<H264Header>(units(4), framing, &sample, &[&sample[..5], &sample[5..]], &limits);
    assert!(matches!(ending, Assembled::Parsed(_)), "{framing:?} {ending:?}");
  }
  costs_one_call(units(4), &sample);
}

#[test]
fn a_header_byte_judged_before_a_wait_is_neither_read_nor_judged_again() {
  // The review of revision 219: the call after the wait takes the unit's kind from the continuation and passes over its
  // header byte unexamined, so that a byte there that its check would refuse decides nothing.
  let sample = [0x00, 0x00, 0x00, 0x04, 0x65, 0x88, 0x84, 0x00];
  let input = (Framing::Packet, units(4));
  let unknown = Context { packet_length: None };
  let first =
    Parser::<H264Header>::parse_buffered(input, unknown, &sample[..5], 5, H264Header::initial(units(4)), false);
  assert!(matches!(first.outcome, Outcome::NeedsMoreBytes { .. }));
  assert_eq!((first.examined, first.continuation.judged), (5, Some(Kind::FirstSlice)));
  let mut refused = sample;
  // forbidden_zero_bit set
  refused[4] = 0xe5;
  let known = Context { packet_length: Some(8) };
  let second = Parser::<H264Header>::parse_buffered(input, known, &refused, 8, first.continuation, true);
  assert!(matches!(second.outcome, Outcome::Parsed(_)));
  assert_eq!(second.examined, 0);
}

#[test]
fn the_bytes_after_the_record_need_only_their_length() {
  // The review of revision 219: two bytes after a record of profile 100, after its extension, and after a record of
  // profile 66, whose bytes after its lists are its remainder, cost no work, however its bytes come.
  let format = configuration(Binding::RecordOnly);
  let extended = [
    0x01, 0x64, 0x00, 0x28, 0xff, 0xe0, 0x00, 0xfd, 0xf8, 0xf8, 0x00, 0xaa, 0xbb,
  ];
  let baseline = [0x01, 0x42, 0x00, 0x1e, 0xff, 0xe0, 0x00, 0xaa, 0xbb];
  for (bytes, fields) in [(&extended[..], 11), (&baseline[..], 7)] {
    let limits = Limits::new().with_work_units(fields);
    let mut deliveries = vec![bytes.chunks(1).collect::<Vec<_>>()];
    deliveries.extend((0..=bytes.len()).map(|at| vec![&bytes[..at], &bytes[at..]]));
    for pieces in &deliveries {
      let at = pieces[0].len();
      for framing in [Framing::Packet, Framing::Stream] {
        let (ending, header) = assemble::<H264Header>(format, framing, bytes, pieces, &limits);
        assert!(matches!(ending, Assembled::Parsed(_)), "{framing:?} {at} {ending:?}");
        assert_eq!(header.record.unread_bytes, Some(Decimal(2)), "{framing:?} {at}");
      }
      let (ending, header) = crate::codecs::reading::unstated::<H264Header>(format, pieces, &limits);
      assert!(matches!(ending, Some(Assembled::Parsed(_))), "{at} {ending:?}");
      assert_eq!(header.record.unread_bytes, Some(Decimal(2)), "{at}");
    }
    costs_one_call(format, bytes);
  }
}

#[test]
fn a_malformed_record_whose_length_comes_later_costs_what_the_calls_before_it_examined() {
  // The review of revision 219: a record whose sequence parameter set's length, 26, runs past its nine bytes is
  // malformed at its length where the packet states its length, and once the length comes otherwise, after the calls
  // before it examined the length too (plan section 7.4, "Bound on repeated work").
  let bytes = [0x01, 0x64, 0x00, 0x28, 0xff, 0xe1, 0x00, 0x1a, 0x67];
  let format = configuration(Binding::RecordOnly);
  assert_eq!(work(format, Framing::Packet, &bytes, &[&bytes]), 6);
  let late = unstated_work::<H264Header>(format, &[&bytes[..8], &bytes[8..]], None);
  assert_eq!(late, (Some(Assembled::Malformed), 8));
}
