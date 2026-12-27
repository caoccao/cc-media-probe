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

//! The cases of the reviews of revisions 218, 219, 223, 224 and 226: a wait keeps every field read before it, so that
//! more room for the header never turns a parsed header into a limit, every delivery costs the work of one call, a
//! unit's header byte judged before a wait is neither examined nor judged again, nor read again by the reading of its
//! set, a slice's bytes read before a wait are not read again, the first fields of a slice need no byte after them, a
//! slice too short for them and an SEI message too long for its unit are malformed at the byte that shows it, and the
//! bytes after a record need only their length.

use super::super::unit::Kind;
use super::super::{Binding, Format, H264Header};
use super::support::{
  baseline_picture, byte_stream, configuration, high_sequence, prefixed, reserved, resumed, unit, units, work,
};
use crate::Limits;
use crate::codecs::reading::{Fields, Parser, assemble, deliver, fixture, unstated_work};
use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
use crate::details::parameter_sets::Decimal;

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
fn a_first_byte_of_a_length_that_shows_the_unit_beyond_the_end_is_no_limits_to_hide() {
  // The review of revision 247 of plan Phase 4, task 9: the high byte of the length of a record's sequence parameter
  // set, and the first two of the four of a sample's first unit, each of a unit that runs past the known end.
  let record = (
    configuration(Binding::RecordOnly),
    fixture("h264/configuration-record"),
    6,
  );
  let sample = fixture("h264/sample");
  for (format, mut bytes, place) in [record, (units(4), sample.clone(), 0), (units(4), sample, 1)] {
    bytes[place] = 0x7f;
    let room = |bytes: usize| {
      let held = H264Header::CHARGE.checked_add(bytes).unwrap();
      Limits::new().with_header_bytes_per_stream(u64::try_from(held).unwrap())
    };
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for pieces in [&[bytes.as_slice()][..], &singles] {
      let run = |limits: &Limits| deliver::<H264Header>(format, Framing::Packet, &bytes, pieces, limits);
      let held = place.checked_add(1).unwrap();
      assert_eq!(run(&room(held)), Assembled::Malformed, "{place}");
      let work = Limits::new().with_work_units(u64::try_from(held).unwrap());
      assert_eq!(run(&work), Assembled::Malformed, "{place}");
      assert!(matches!(run(&room(place)), Assembled::Ended { .. }), "{place}");
    }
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
  // The first slice of an IDR picture, whose header byte, the fifth, a stream judges before it waits for its end, and
  // whose header's first fields, in the three bytes after it, part 8b reads.
  let sample = [0x00, 0x00, 0x00, 0x04, 0x65, 0x88, 0x84, 0x00];
  let limits = Limits::new().with_work_units(8);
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
  let unknown = Context {
    packet_length: None,
    last: false,
  };
  let first = Parser::<H264Header>::parse_buffered(input, unknown, &sample[..5], 5, reserved(units(4)), false);
  assert!(matches!(first.outcome, Outcome::NeedsMoreBytes { .. }));
  let judged = first.continuation.judged.map(|unit_header| unit_header.kind);
  assert_eq!((first.examined, judged), (5, Some(Kind::FirstSlice)));
  let mut refused = sample;
  // forbidden_zero_bit set
  refused[4] = 0xe5;
  let known = Context {
    packet_length: Some(8),
    last: false,
  };
  let second = Parser::<H264Header>::parse_buffered(input, known, &refused, 8, resumed(first), true);
  assert!(matches!(second.outcome, Outcome::Parsed(_)));
  // The slice header's first fields, in the bytes after the header byte, which part 8b reads to the bit of 1 after
  // them, in the second: the last byte is not read (the review of revision 223).
  assert_eq!(second.examined, 2);
}

#[test]
fn a_long_slice_needs_only_the_bytes_of_its_first_fields() {
  // The review of revision 223: a slice of 256 bytes whose header's first fields, and the bit of 1 after them, are in
  // the two bytes after its header byte, which, with its length and its header byte, are all that the walk examines.
  let mut slice = vec![0x65, 0x88, 0x84];
  slice.resize(256, 0x5a);
  let mut sample = u32::try_from(slice.len()).unwrap().to_be_bytes().to_vec();
  sample.extend(&slice);
  assert_eq!(work(units(4), Framing::Packet, &sample, &[&sample]), 7);
  let limits = Limits::new().with_work_units(7);
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<H264Header>(units(4), framing, &sample, &[&sample], &limits);
    assert!(matches!(ending, Assembled::Parsed(_)), "{framing:?} {ending:?}");
  }
  costs_one_call(units(4), &sample);
}

#[test]
fn a_byte_stream_slice_held_over_a_wait_is_neither_judged_nor_read_again() {
  // The review of revision 223: the call after the wait takes the held slice's kind from the continuation and reads on
  // from the byte after those that it read, so that changed bytes before it decide nothing: read again, a header byte
  // with forbidden_zero_bit set would be malformed, and 0xa0 would make pic_parameter_set_id 15.
  let set = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let stream = byte_stream(&[&set, &picture, &unit(3, 5, &[0x88, 0x84, 0x5a])]);
  let input = (Framing::Packet, Format::ByteStream);
  let cut = stream.len().checked_sub(2).unwrap();
  let unknown = Context {
    packet_length: None,
    last: false,
  };
  let initial = reserved(Format::ByteStream);
  let first = Parser::<H264Header>::parse_buffered(input, unknown, &stream[..cut], cut, initial, false);
  assert!(matches!(first.outcome, Outcome::NeedsMoreBytes { .. }));
  let judged = first.continuation.judged.map(|unit_header| unit_header.kind);
  assert_eq!(judged, Some(Kind::FirstSlice));
  let mut changed = stream.clone();
  changed[cut.checked_sub(2).unwrap()] = 0xe5;
  changed[cut.checked_sub(1).unwrap()] = 0xa0;
  let known = Context {
    packet_length: Some(stream.len()),
    last: false,
  };
  let second = Parser::<H264Header>::parse_buffered(input, known, &changed, stream.len(), resumed(first), true);
  let Outcome::Parsed(header) = second.outcome else {
    panic!("{:?}", second.outcome);
  };
  assert_eq!(header.activation.picture, Some(0));
  assert_eq!(second.examined, 1);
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

#[test]
fn a_slice_too_short_for_its_first_fields_is_malformed_at_the_byte_that_shows_it() {
  // The review of revision 224: the slice's first byte of payload, 0x00, leaves eight leading zero bits of
  // first_mb_in_slice, whose code, the two codes after it and the bit of 1 after them then take 12 bits at their
  // fewest, more than the one byte that the length of 3 leaves: six bytes show it, without the seventh.
  let sample = [0x00, 0x00, 0x00, 0x03, 0x65, 0x00, 0xff];
  let limits = Limits::new().with_work_units(6);
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<H264Header>(units(4), framing, &sample, &[&sample], &limits);
    assert_eq!(ending, Assembled::Malformed, "{framing:?}");
  }
  costs_one_call(units(4), &sample);
}

#[test]
fn a_parameter_set_header_judged_before_a_wait_is_not_read_again() {
  // The review of revision 224: the call after the wait reads the set from its payload after the header byte that the
  // first call judged, whose nal_ref_idc it keeps, so that a byte there with forbidden_zero_bit set decides nothing, in
  // a sample and in a byte stream that holds the set over the wait.
  let set = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let first_slice = unit(3, 5, &[0x88, 0x84, 0x5a]);
  let all: [&[u8]; 3] = [&set, &picture, &first_slice];
  // The set's header byte, behind a four-byte length or a four-byte start code, and the bytes of the first call.
  for (format, bytes, cut) in [
    (units(4), prefixed(4, &all), 5),
    (Format::ByteStream, byte_stream(&all), 8),
  ] {
    let input = (Framing::Packet, format);
    let unknown = Context {
      packet_length: None,
      last: false,
    };
    let first = Parser::<H264Header>::parse_buffered(input, unknown, &bytes[..cut], cut, reserved(format), false);
    assert!(matches!(first.outcome, Outcome::NeedsMoreBytes { .. }), "{format:?}");
    let judged = first.continuation.judged.map(|unit_header| unit_header.kind);
    assert_eq!(judged, Some(Kind::SequenceParameterSet), "{format:?}");
    let mut refused = bytes.clone();
    // forbidden_zero_bit set, and nal_ref_idc 0
    refused[4] = 0x87;
    let known = Context {
      packet_length: Some(bytes.len()),
      last: false,
    };
    let second = Parser::<H264Header>::parse_buffered(input, known, &refused, bytes.len(), resumed(first), true);
    assert!(
      matches!(second.outcome, Outcome::Parsed(_)),
      "{format:?} {:?}",
      second.outcome
    );
    let header = second.established;
    let kept = header.sets.sequences()[0].network_abstraction_layer_reference_indication;
    assert_eq!((kept, header.activation.picture), (Some(3), Some(0)), "{format:?}");
  }
}

#[test]
fn a_slice_too_short_after_an_emulation_prevention_byte_is_malformed_at_that_byte() {
  // The review of revision 225: after 0x000003, the next byte, 0x00 to 0x03, starts with six zero bits, which leave
  // first_mb_in_slice 22 leading zero bits at least, so that it, the two codes after it and the bit of 1 take 32 bits
  // at their fewest, more than the three bytes that the length of 7 leaves: eight bytes show it, without the ninth.
  let sample = [0x00, 0x00, 0x00, 0x07, 0x65, 0x00, 0x00, 0x03, 0x02, 0xff, 0xff];
  let limits = Limits::new().with_work_units(8);
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<H264Header>(units(4), framing, &sample, &[&sample], &limits);
    assert_eq!(ending, Assembled::Malformed, "{framing:?}");
  }
  costs_one_call(units(4), &sample);
}

#[test]
fn an_sei_message_too_long_for_its_unit_is_malformed_at_its_size() {
  // The review of revision 226: the first message's payloadSize of 50 leaves the unit's stated 7 bytes, of which its
  // header and the message's payloadType and payloadSize take three, too few for the message and the byte of the stop
  // bit: seven bytes show it, without the eighth, and six do not.
  let sample = [0x00, 0x00, 0x00, 0x07, 0x06, 0x00, 0x32, 0xc0, 0x80, 0x80, 0x80];
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<H264Header>(
      units(4),
      framing,
      &sample,
      &[&sample],
      &Limits::new().with_work_units(7),
    );
    assert_eq!(ending, Assembled::Malformed, "{framing:?}");
    let ending = deliver::<H264Header>(
      units(4),
      framing,
      &sample,
      &[&sample],
      &Limits::new().with_work_units(6),
    );
    assert!(matches!(ending, Assembled::Ended { .. }), "{framing:?} {ending:?}");
  }
  costs_one_call(units(4), &sample);
  // The fixture's SEI NAL unit, whose payloadType and payloadSize are scanned before it is held whole, and whose
  // messages hold emulation prevention bytes, costs the work of one call too.
  costs_one_call(units(4), &fixture("h264/access-unit"));
}

#[test]
fn a_header_whose_unit_runs_past_the_sample_warns_of_nothing_however_its_bytes_come() {
  // The fuzz run of revision 226: an IDR slice of nal_ref_idc 0, and an access unit delimiter of nal_ref_idc 3, whose
  // length runs past the stream's end, which one call finds at the length, before the header byte, and a delivery of a
  // byte at a time only after it; the header's nal_ref_idc counts once its unit lies within the sample, so that both
  // establish the same, without the warning.
  let limits = Limits::new()
    .with_header_bytes_per_stream(u64::MAX)
    .with_work_units(u64::MAX);
  for header in [0x05, 0x69] {
    let sample = [0x00, 0x1b, 0x25, 0x1f, header, 0x10];
    let mut input = vec![2, 1, 0, 0, 0, 0];
    input.extend(sample);
    assert_eq!(
      crate::fuzzing_entry_points::h264_codec(&input).outcome(),
      "malformed",
      "{header:#x}"
    );
    let singles: Vec<&[u8]> = sample.chunks(1).collect();
    let (ending, single) =
      crate::codecs::reading::assemble::<H264Header>(units(4), Framing::Stream, &sample, &singles, &limits);
    let (_, whole) =
      crate::codecs::reading::assemble::<H264Header>(units(4), Framing::Stream, &sample, &[&sample], &limits);
    assert_eq!(ending, Assembled::Malformed, "{header:#x}");
    assert_eq!(single, whole, "{header:#x}");
    assert_eq!(single.sets.warnings.findings().count(), 0, "{header:#x}");
  }
}
