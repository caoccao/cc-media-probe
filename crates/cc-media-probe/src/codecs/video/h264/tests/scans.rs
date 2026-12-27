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

//! The cases of the review of revision 229: a byte stream that passed slices over may lack the sets that its first
//! slice names; a first message is malformed at the byte that leaves its syntax no continuation, whatever the unit's
//! length, and so is a byte stream's unit that the end of its packet cuts; a payload whose delay bits no reading of any
//! set sums to is malformed beside no set; a recovery-point message's forbidden fields warn; and the reading of a unit
//! that the walk scanned whole examines none of its bytes again.

use super::super::delays::{Fit, any_set_delays, fit};
use super::super::links::MessageScan;
use super::super::message::{BufferingPeriod, Message, count_bit};
use super::super::prefixed::first_message;
use super::super::{Binding, Format, H264Header};
use super::builders::{coded_slice, delimiter, joined, plain_sequence, sequence_unit, slice_extension};
use super::payloads::malformed_at;
use super::support::{baseline_picture, byte_stream, codes, offered, packet, prefixed, record, unit, units};
use crate::Limits;
use crate::codecs::reading::{MapHeader, deliver};
use crate::codecs::video::parameter_sets::rbsp::{Code, Ending, Length};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

#[test]
fn a_byte_stream_that_passed_slices_over_may_lack_the_sets_that_its_first_slice_names() {
  // A stream that starts at a slice boundary, with a slice that it passes over, then repeats its sequence parameter set
  // before a slice that names a picture parameter set that came before the stream's bytes: as one that starts a byte
  // earlier, within a unit, it is parsed and its sets give no field, whatever the deliveries.
  let sequence = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let later = coded_slice((1, 1), 5, 0);
  let whole = byte_stream(&[&later, &sequence, &later]);
  let mut within = vec![0x01];
  within.extend(&whole);
  for bytes in [whole.as_slice(), within.as_slice()] {
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for pieces in [vec![bytes], singles] {
      let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, bytes, &pieces, true);
      let ending = ending.unwrap();
      assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
      let mut budget = Budget::new(&Limits::new());
      let mapped = header.build(&ending, bytes, &mut budget, 0).unwrap();
      assert!(
        codes(&mapped).contains(&"h264.candidates_missing"),
        "{:?}",
        codes(&mapped)
      );
      assert!(!codes(&mapped).contains(&"h264.activation_damaged"));
    }
  }
}

#[test]
fn a_first_message_is_malformed_at_the_byte_that_leaves_it_no_continuation() {
  // The identifier 0 and seven zero bits, which hold no alignment bits after an odd count of delay bits, show it at
  // the payload's byte, whatever follows the message.
  malformed_at(&[0x00, 0x00, 0x00, 0x05, 0x06, 0x00, 0x01, 0x80, 0x80], 8);
  malformed_at(&[0x00, 0x00, 0x00, 0x07, 0x06, 0x00, 0x01, 0x80, 0x05, 0x00, 0x80], 8);
  // A recovery-point code of seven leading zero bits is 15 bits long once its bit of 1 shows, which leaves 17 bits of a
  // payload of four bytes, more than the flags and seven alignment bits.
  malformed_at(
    &[0x00, 0x00, 0x00, 0x08, 0x06, 0x06, 0x04, 0x01, 0x01, 0x02, 0xff, 0x80],
    8,
  );
  // A recovery-point payload of ten bytes, or one whose size goes on past an ff_byte, is longer than its fields at
  // their longest, a code of 63 bits, four of flags and seven alignment bits.
  let mut long = vec![0x00, 0x00, 0x00, 0x0e, 0x06, 0x06, 0x0a];
  long.extend([0xff; 10]);
  long.push(0x80);
  malformed_at(&long, 7);
  let mut extended = vec![0x00, 0x00, 0x02, 0x00, 0x06, 0x06, 0xff, 0x00];
  extended.extend([0xff; 507]);
  extended.push(0x80);
  malformed_at(&extended, 7);
  // A buffering-period payload of 521 bytes leaves more than 4,096 bits of delay fields and seven alignment bits after
  // an identifier of 63 bits at most; one of 520 bytes does not, until a payload of ones shows its identifier, 0.
  for (size, work) in [([0xff, 0xff, 0x0b], 9), ([0xff, 0xff, 0x0a], 10)] {
    let mut sample = vec![0x00, 0x00, 0x03, 0x00, 0x06, 0x00];
    sample.extend(size);
    sample.extend([0xff; 763]);
    malformed_at(&sample, work);
  }
  // After a message of user data that ends with two zero bytes, an emulation prevention byte leaves the unit's last two
  // bytes the stop bit's byte, which may not follow it, and another byte before it.
  malformed_at(
    &[0x00, 0x00, 0x00, 0x08, 0x06, 0x05, 0x02, 0x00, 0x00, 0x03, 0x01, 0x80],
    10,
  );
}

#[test]
fn a_byte_stream_unit_cut_by_its_packet_is_judged_as_its_bytes_come() {
  // A recovery-point payload of 16 bits whose first byte shows a code of 15 bits, which leaves no room for the flags:
  // the end of the packet that cuts the unit does not hide it, in either framing.
  let bytes = [0x00, 0x00, 0x00, 0x01, 0x06, 0x06, 0x02, 0x01];
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<H264Header>(Format::ByteStream, framing, &bytes, &[&bytes], &Limits::new());
    assert_eq!(ending, Assembled::Malformed, "{framing:?}");
  }
}

#[test]
fn delay_bits_that_no_reading_sums_to_are_malformed_beside_no_set() {
  // Half the delay bits is the bits of a field, 1 to 32, which the points of the set's VUI share, times their buffers,
  // 1 to 64 in all, with 24 for a point of an HRD that an application signals, or 24 or 48 alone, or none (section
  // E.2.2; the review of revision 230): 923 of the halves 0 to 2,048 are, the first that is not 67, and 2,047 is not.
  let halves = any_set_delays();
  assert_eq!(halves.iter().filter(|&&read| read).count(), 923);
  assert_eq!(halves.iter().position(|&read| !read), Some(67));
  // Last bits of 0x7f or 0x01 hold no alignment bits or the one bit of 1.
  let last_bit = count_bit(0) | count_bit(1);
  assert_eq!(fit(None, 4_095, last_bit), Fit::Malformed);
  assert_eq!(fit(None, 4_097, last_bit), Fit::Holds);
  // A payload of 512 bytes of ones: the identifier 0 leaves 4,095 bits, whose last bit of 1 leaves 4,094 bits of delay
  // fields, which no reading holds, beside no set, in a byte stream and in a sample beside its record.
  let mut payload = vec![0x00, 0xff, 0xff, 0x02];
  payload.extend([0xff; 512]);
  payload.push(0x80);
  let ones = unit(0, 6, &payload);
  let (ending, _) = packet(Format::ByteStream, &byte_stream(&[&ones]));
  assert_eq!(ending, Assembled::Malformed);
  let plain = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let bytes = record(100, 0, 40, (&[&plain], &[&picture]), &[]);
  let (state, _) = joined(Binding::SamplesToo, &bytes, Some(&prefixed(4, &[&ones])));
  assert_eq!(state, Assembled::Malformed);
  // A payload of 17 bytes of ones: the identifier 0 and the last bit of 1 leave 134 bits of delay fields, of half 67,
  // prime, beyond 64 buffers, and 43 beside an HRD that an application signals, prime too.
  let mut payload = vec![0x00, 0x11];
  payload.extend([0xff; 17]);
  payload.push(0x80);
  let ones = unit(0, 6, &payload);
  for (format, bytes) in [
    (Format::ByteStream, byte_stream(&[&ones, &delimiter()])),
    (units(4), prefixed(4, &[&ones])),
  ] {
    assert_eq!(packet(format, &bytes).0, Assembled::Malformed, "{format:?}");
  }
}

#[test]
fn a_recovery_point_message_whose_fields_no_set_allows_warns() {
  // Before a picture that is not IDR, beside a set of 16 frame numbers and a picture parameter set of one slice group:
  // changing_slice_group_idc 3, beyond 2, and 1, which calls for two slice groups, and recovery_frame_cnt 16 warn;
  // recovery_frame_cnt 15 and changing_slice_group_idc 0 do not (sections 7.4.2.1.1 and D.2.8).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (named, later) = (unit(3, 8, &baseline_picture(0, 0).trailed()), coded_slice((1, 2), 5, 0));
  for (payload, warned) in [
    (&[0x06, 0x01, 0x9c, 0x80][..], true),
    (&[0x06, 0x01, 0x8c, 0x80][..], true),
    (&[0x06, 0x02, 0x08, 0x84, 0x80][..], true),
    (&[0x06, 0x02, 0x08, 0x04, 0x80][..], false),
    (&[0x06, 0x01, 0xc4, 0x80][..], false),
  ] {
    let recovery = unit(0, 6, payload);
    let all: [&[u8]; 4] = [&set, &named, &recovery, &later];
    for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(
        matches!(ending, Assembled::Parsed(_)),
        "{payload:02x?} {format:?} {ending:?}"
      );
      let expected: &[&str] = if warned { &["h264.recovery_point"] } else { &[] };
      assert_eq!(codes(&mapped), expected, "{payload:02x?} {format:?}");
    }
  }
  // As the walk reads it, beside no set: in an access unit that a delimiter ends after a coded slice extension of
  // Annexes F to I, which ends the walk, the message standing beside no slice (the maintainer's choice at the review of
  // revision 235), recovery_frame_cnt 65,536, at the most frame numbers of any set, and changing_slice_group_idc 3
  // warn; 65,535 does not.
  for (payload, warned) in [
    (&[0x06, 0x05, 0x00, 0x00, 0x80, 0x00, 0x84, 0x80][..], true),
    (&[0x06, 0x01, 0x9c, 0x80][..], true),
    (&[0x06, 0x05, 0x00, 0x00, 0x80, 0x00, 0x04, 0x80][..], false),
  ] {
    let recovery = unit(0, 6, payload);
    let all: [&[u8]; 4] = [&recovery, &slice_extension(), &delimiter(), &set];
    let (_, mapped) = packet(units(4), &prefixed(4, &all));
    assert_eq!(
      codes(&mapped).contains(&"h264.recovery_point"),
      warned,
      "{payload:02x?}"
    );
  }
}

#[test]
fn the_reading_of_a_unit_scanned_whole_examines_none_of_its_bytes_again() {
  // A sample's walk scanned the message and the stop bit's byte: the reading takes the message and the unit's end from
  // the scan, so that payload bytes of zeros, which would spoil the unit, are not examined.
  let mut scan = MessageScan::default();
  for byte in [0x00, 0x01, 0xc0, 0x80] {
    scan.read(byte).unwrap();
  }
  let period = BufferingPeriod {
    identifier: 0,
    room: 7,
    alignments: count_bit(0) | count_bit(7),
  };
  let read = first_message(&[0x00; 4], Ending::Whole, &mut scan, |_, _| Ok(()));
  assert_eq!(read, Ok(Message::BufferingPeriod(period)));
}

#[test]
fn the_lengths_of_a_code_bound_its_values() {
  // Before any bit, a code takes 1 to 63 bits, 0 to 2^32 − 2; after 0, 0, 1 and 1, one more bit, 5 or 6 (section 9.1).
  let lengths: Vec<Length> = Code::default().lengths().collect();
  assert_eq!(lengths.len(), 32);
  assert_eq!(
    (lengths.first().copied(), lengths.last().copied()),
    (
      Some(Length {
        bits: 1,
        leading: Some(0),
        suffix: 0,
        lowest: 0,
        highest: 0
      }),
      Some(Length {
        bits: 63,
        leading: Some(31),
        suffix: 31,
        lowest: 0x7fff_ffff,
        highest: 0xffff_fffe
      })
    )
  );
  let mut code = Code::default();
  for bit in [false, false, true, true] {
    assert_eq!(code.bit(bit), Ok(None));
  }
  let lengths: Vec<Length> = code.lengths().collect();
  assert_eq!(
    lengths,
    [Length {
      bits: 1,
      leading: None,
      suffix: 1,
      lowest: 5,
      highest: 6
    }]
  );
}

#[test]
fn a_last_payload_byte_after_an_emulation_prevention_byte_holds_two_alignment_bits_at_most() {
  // A buffering-period payload of four bytes whose last follows an emulation prevention byte, which forces its first
  // six bits to zeros: the identifier 0 leaves 31 bits after it, whose alignment bits the last two bits alone can hold
  // (sections 7.4.1 and D.1.1).
  let mut scan = MessageScan::default();
  for byte in [0x00, 0x04, 0x80, 0x00, 0x00, 0x03] {
    assert_eq!(scan.read(byte), Ok(true));
  }
  let rests: Vec<(u64, u32, u32, u64)> = scan
    .rests()
    .map(|rest| (rest.room, rest.lowest, rest.highest, rest.alignment))
    .collect();
  assert_eq!(rests, [(31, 0, 0, 2)]);
}
