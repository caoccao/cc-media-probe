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

//! The cases of the review of revision 233: the emulation prevention bytes that a buffering-period message's unit takes
//! hold its payload to a configuration record's set as to the walk's own, and the bits of its identifier's suffix still
//! to read hold it to each identifier that they may give, those that no set names by the subtrees of the suffix that
//! hold none; a set of the activated identifier read after the message with another RBSP damages the stream before the
//! slice's identifier; an emulation prevention byte that forces more leading zero bits than a code holds ends a byte
//! stream's slice; and the message as far as read stands beside the malformation that its own byte shows. The two cases
//! of the review of revision 234 that the maintainer wrote are here too, beside the others of that review in
//! `established`.

use super::super::suffixes::Named;
use super::super::{Binding, Format};
use super::builders::{decoder_sequence, delimiter, joined, message, plain_sequence, sequence_unit, slice};
use super::standing::received_beside_a_record;
use super::support::{baseline_picture, byte_stream, codes, details, offered, packet, prefixed, record, unit, units};
use crate::codecs::reading::Mapped;
use crate::codecs::{Assembled, Framing};
use crate::details::H264ActivationDetails;

/// The fewest bytes of `sample`, offered as a packet of its own known length, that the walk is malformed with.
fn malformed_from(sample: &[u8]) -> Option<usize> {
  (1..=sample.len()).find(|&received| {
    let whole = received == sample.len();
    let (ending, ..) = offered(units(4), Framing::Packet, sample, &[&sample[..received]], whole);
    ending == Some(Assembled::Malformed)
  })
}

/// A picture parameter set NAL unit 0 that names sequence parameter set 0.
fn picture() -> Vec<u8> {
  unit(3, 8, &baseline_picture(0, 0).trailed())
}

#[test]
fn a_record_set_holds_the_message_to_the_emulation_prevention_bytes_of_its_unit() {
  // A buffering-period message of four bytes in a unit one byte longer than its two fields, its payload and the stop
  // bit's byte, a byte that an emulation prevention byte alone can take: the identifier 0 leaves 31 bits, where set 0's
  // 24 bits of delay fields leave seven alignment bits, whose byte, above 0x03, no emulation prevention byte may come
  // before, and none may come before the stop bit's (section 7.4.1). The identifier's byte shows the message malformed
  // beside a record's set, in either binding, as beside the sample's own set.
  let message = [0x06, 0x00, 0x04, 0x80, 0x00, 0x00, 0x03, 0x01, 0x80];
  let mut sample = vec![0x00, 0x00, 0x00, 0x09];
  sample.extend(message);
  received_beside_a_record(12, &sample, 8);
  let set = sequence_unit(3, &decoder_sequence(0, 1, 12));
  let inline = prefixed(4, &[&set, &message]);
  let before = inline.len().checked_sub(sample.len()).unwrap();
  assert_eq!(malformed_from(&inline), Some(before.checked_add(8).unwrap()));
}

#[test]
fn the_bits_of_an_identifier_still_to_read_fix_the_bytes_that_hold_them() {
  // A buffering-period message of four bytes in a unit that an emulation prevention byte must take, whose first byte,
  // 0x08, leaves the identifier 15 or 16 by the next byte's first bit: set 15's 48 bits of delay fields cannot fit the
  // 23 bits after it, and the identifier 16, beside set 16's 22 bits or any set's where the sample holds no set 16,
  // makes the next byte above 0x03, after which no emulation prevention byte can come before the stop bit's byte
  // (sections 7.4.1 and 9.1): the message is malformed at its first byte. Where set 15 takes the 22 bits, the
  // identifier 15 leaves the next byte 0, and the message, of the delay fields and the bit of 1 that the bytes
  // `00 00 03 01` hold, fits.
  let message = [0x06, 0x00, 0x04, 0x08, 0x00, 0x00, 0x03, 0x01, 0x80];
  for (sets, malformed) in [
    (vec![(15, 24), (16, 11)], true),
    (vec![(15, 24)], true),
    (vec![(15, 11), (16, 24)], false),
  ] {
    let units: Vec<Vec<u8>> = sets
      .iter()
      .map(|&(identifier, length)| sequence_unit(3, &decoder_sequence(identifier, 1, length)))
      .collect();
    let mut all: Vec<&[u8]> = units.iter().map(Vec::as_slice).collect();
    all.push(&message);
    let sample = prefixed(4, &all);
    let first = sample.len().checked_sub(message.len()).unwrap().checked_add(4).unwrap();
    let expected = malformed.then_some(first);
    assert_eq!(malformed_from(&sample), expected, "{sets:?}");
  }
}

#[test]
fn a_changed_set_after_the_message_damages_the_stream_before_the_slice_identifier() {
  // A buffering-period message that activates the record's set 0, then a set 0 of another RBSP and an IDR slice: from
  // the second set's last byte on, before the slice's identifier, the stream is damaged (section 7.4.1.2.1), beside
  // either binding, however much of the slice came.
  let replaced = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let before = prefixed(4, &[&message(0), &replaced]);
  let sample = prefixed(4, &[&message(0), &replaced, &slice(0)]);
  received_beside_a_record(24, &sample, before.len());
}

#[test]
fn the_byte_stream_does_not_need_the_slice_identifier_to_prove_a_changed_set() {
  // The review of revision 234: a byte stream read from its start, whose message activates set 0, then a set 0 of
  // another RBSP and a slice that the end of the data cuts before its identifier: malformed, and damaged, from the
  // second set on (section 7.4.1.2.1).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let replacement = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let bytes = byte_stream(&[&set, &picture(), &message(0), &replacement, &[0x65, 0x88]]);
  let (ending, mapped) = packet(Format::ByteStream, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  assert_eq!(noted(&mapped), Some(0));
}

#[test]
fn a_delimiter_cannot_discard_the_damage_of_a_message_beside_its_record() {
  // The review of revision 234: a message that names set 1, which the record lacks, then a delimiter, which ends an
  // access unit without a primary coded picture and is malformed, the message standing beside it, damaged, beside the
  // record of either binding (definition 3.1; section 7.4.1.2.3; the maintainer's choice at that review).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let bytes = record(100, 0, 40, (&[&set], &[&picture()]), &[]);
  let sample = prefixed(4, &[&message(1), &delimiter(), &slice(0)]);
  for binding in [Binding::RecordOnly, Binding::SamplesToo] {
    let (ending, mapped) = joined(binding, &bytes, Some(&sample));
    assert_eq!(ending, Assembled::Malformed);
    assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
    assert_eq!(noted(&mapped), Some(1));
  }
}

#[test]
fn an_emulation_prevention_byte_beyond_a_code_ends_a_slice_in_both_representations() {
  // A slice whose first_mb_in_slice, 63, leaves 27 leading zero bits of slice_type before an emulation prevention byte,
  // which forces six more on the next byte, beyond the 31 that a code holds (section 9.1): malformed at that byte,
  // whatever its unit's length, in a sample and in a byte stream.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let first = [0x65, 0x02, 0x00, 0x00, 0x03, 0x00, 0x00, 0x03];
  for (format, bytes) in [
    (units(4), prefixed(4, &[&set, &picture(), &first])),
    (Format::ByteStream, byte_stream(&[&set, &picture(), &first])),
  ] {
    assert_eq!(packet(format, &bytes).0, Assembled::Malformed, "{format:?}");
  }
}

/// The identifier of the buffering-period message that the activation of `mapped` holds.
pub(super) fn noted(mapped: &Mapped) -> Option<u32> {
  details(mapped)
    .activation()
    .and_then(H264ActivationDetails::buffering_period_sequence_parameter_set_identifier)
}

#[test]
fn a_message_noted_as_far_as_read_stands_beside_the_malformation_of_its_byte() {
  // The identifier 39, which a zero byte completes, after which no alignment bits end the payload, and the identifier
  // 0, whose seven bits after it cannot hold set 0's 48 bits of delay fields: the activation keeps the identifier beside
  // the malformation that its byte shows, in a byte stream as in a sample, and beside the sample's own set as beside a
  // record's (plan section 7.4, "Malformed").
  let zero = [0x06, 0x00, 0x02, 0x05, 0x00, 0x80];
  for (format, bytes) in [
    (units(4), prefixed(4, &[&zero])),
    (Format::ByteStream, byte_stream(&[&zero])),
  ] {
    let (ending, mapped) = packet(format, &bytes);
    assert_eq!((ending, noted(&mapped)), (Assembled::Malformed, Some(39)), "{format:?}");
  }
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let alone = unit(0, 6, &[0x00, 0x01, 0xc0, 0x80]);
  let (ending, mapped) = packet(units(4), &prefixed(4, &[&set, &alone]));
  assert_eq!((ending, noted(&mapped)), (Assembled::Malformed, Some(0)));
  let bytes = record(100, 0, 40, (&[&set], &[&picture()]), &[]);
  let (state, mapped) = joined(Binding::SamplesToo, &bytes, Some(&prefixed(4, &[&alone])));
  assert_eq!((state, noted(&mapped)), (Assembled::Malformed, Some(0)));
}

/// The patterns of a suffix of `width` bits whose values none of `named` is, as count and value.
fn unnamed(width: u64, named: &[u64]) -> Vec<(u64, u64)> {
  let named = named.iter().fold(Named::default(), |named, &value| named.with(value));
  named
    .unnamed(width)
    .map(|pattern| (pattern.count, pattern.value))
    .collect()
}

#[test]
fn the_values_that_no_set_names_are_the_subtrees_beside_the_named() {
  // No value named leaves the whole suffix free; the values 0 and 1 of two bits leave those after the first bit 1, 2
  // and 3, given once; the value 2 of three bits leaves 4 to 7, then 0 and 1, then 3; every value of one bit named
  // leaves none (section 9.1).
  assert_eq!(unnamed(5, &[]), [(0, 0)]);
  assert_eq!(unnamed(2, &[0, 1]), [(1, 1)]);
  assert_eq!(unnamed(3, &[2]), [(1, 1), (2, 0), (3, 3)]);
  assert_eq!(unnamed(1, &[1, 0]), []);
}
