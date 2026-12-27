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

//! The cases of the review of revision 228: a sample's walk scans its first SEI message's payload as its bytes come,
//! so that a message without room for its first field, one after which the unit leaves two bytes, and a first field
//! that the payload cannot hold are malformed at the byte that shows it; a recovery-point message holds exactly its
//! fields and alignment bits; a payload that no set's delay fields fit is malformed beside no set; a unit too short for
//! what the walk reads keeps its header's warning; a message beside its record's set is judged without a slice in both
//! bindings; and a message alone beside the counts of a walk that stopped before its first slice fits the details.

use super::super::delays::{Fit, fit};
use super::super::escaping::Pattern;
use super::super::links::MessageScan;
use super::super::message::{count_bit, ends_aligned};
use super::super::{Binding, Format, H264Header};
use super::builders::{coded_slice, decoder_sequence, joined, message, plain_sequence, sequence_unit};
use super::support::{
  baseline_picture, byte_stream, codes, configuration, details, high_sequence, packet, prefixed, record, unit, units,
};
use crate::Limits;
use crate::codecs::reading::{Fields, assemble, deliver, faulty_from, fits_status, unstated};
use crate::codecs::{Assembled, Framing};

/// A picture parameter set NAL unit `identifier` that names sequence parameter set `sequence`.
fn picture(identifier: u32, sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, sequence).trailed())
}

/// An SEI NAL unit whose buffering-period message holds its identifier, 0, alone: `06 00 01 C0 80`.
fn identifier_alone() -> Vec<u8> {
  unit(0, 6, &[0x00, 0x01, 0xc0, 0x80])
}

/// Asserts that `sample`, read in one call of `work` units and of one unit fewer, is malformed with them and not with
/// one fewer, in both framings.
pub(super) fn malformed_at(sample: &[u8], work: u64) {
  for framing in [Framing::Packet, Framing::Stream] {
    for (work, malformed) in [(work, true), (work.checked_sub(1).unwrap(), false)] {
      let limits = Limits::new().with_work_units(work);
      let ending = deliver::<H264Header>(units(4), framing, sample, &[sample], &limits);
      assert_eq!(
        ending == Assembled::Malformed,
        malformed,
        "{sample:02x?} {framing:?} {work}"
      );
    }
  }
}

#[test]
fn a_first_message_is_malformed_at_the_byte_that_shows_it() {
  // payloadType 0 leaves a unit of 4 bytes no room for the payload's byte and the stop bit's (the sixth byte);
  // payloadSize 1 leaves two bytes after the payload, too many for the stop bit's byte and too few for another message's
  // fields before it (the seventh); and the identifier's code of seven leading zero bits runs past the payload's byte
  // (the eighth).
  malformed_at(&[0x00, 0x00, 0x00, 0x04, 0x06, 0x00, 0x00, 0x80], 6);
  malformed_at(&[0x00, 0x00, 0x00, 0x06, 0x06, 0x00, 0x01, 0xc0, 0x80, 0x80], 7);
  malformed_at(&[0x00, 0x00, 0x00, 0x05, 0x06, 0x00, 0x01, 0x01, 0x80], 8);
  // The unit's length leaves room for one emulation prevention byte, which after the identifier's sixteen leading zero
  // bits would show six more, more than the three bytes left of the payload hold, and which no later byte of the
  // payload can take (section 7.4.1): the ninth byte shows it, without the emulation prevention byte.
  let escaped = [
    0x00, 0x00, 0x00, 0x0a, 0x06, 0x00, 0x05, 0x00, 0x00, 0x03, 0x00, 0x01, 0xff, 0x80,
  ];
  malformed_at(&escaped, 9);
}

#[test]
fn the_rest_after_the_message_is_judged_once_no_emulation_prevention_byte_can_come_before_it() {
  // A buffering-period message of one byte: a unit of five bytes after the header leaves two after it, malformed at
  // every length of the identifier's code; four or six leave the stop bit's byte alone, or room for another message's
  // fields before it.
  let mut scan = MessageScan::default();
  for byte in [0x00, 0x01] {
    assert_eq!(scan.read(byte), Ok(true));
  }
  let unit = |length| {
    scan
      .rests()
      .any(|rest| scan.unit_fits(Some(&rest), Pattern::default(), 0, length))
  };
  assert_eq!([4, 5, 6].map(unit), [true, false, true]);
  // User data of three bytes, whose bytes may hold an emulation prevention byte, which would leave the stop bit's byte
  // alone after it: the rest is judged once the bytes still to read cannot.
  let mut scan = MessageScan::default();
  for byte in [0x05, 0x03, 0x00, 0x00] {
    assert_eq!(scan.read(byte), Ok(true));
    assert!(scan.fits(7), "{byte}");
  }
  assert_eq!(scan.read(0x03), Ok(true));
  assert!(scan.fits(7) && !scan.fits(8));
  assert_eq!(scan.read(0x01), Ok(true));
  assert!(scan.done() && !scan.fits(8));
}

#[test]
fn a_recovery_point_message_holds_exactly_its_fields_and_alignment_bits() {
  // recovery_frame_cnt, exact_match_flag, broken_link_flag and changing_slice_group_idc, then the alignment bits
  // (sections D.1.1 and D.1.8): one byte holds them; a code of eight leading zero bits, which the payload's byte cannot
  // hold, a payload a byte longer than its fields and alignment bits, and alignment bits of zeros are malformed, in
  // both representations, before a picture that is not IDR beside a set without HRD parameters.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (named, later) = (picture(0, 0), coded_slice((1, 2), 5, 0));
  for (payload, holds) in [
    (&[0x06, 0x01, 0xc4, 0x80][..], true),
    (&[0x06, 0x01, 0x00, 0x80][..], false),
    (&[0x06, 0x02, 0xc4, 0x00, 0x80][..], false),
    (&[0x06, 0x01, 0xc0, 0x80][..], false),
  ] {
    let recovery = unit(0, 6, payload);
    let all: [&[u8]; 4] = [&set, &named, &recovery, &later];
    for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
      let (ending, _) = packet(format, &bytes);
      assert_eq!(
        matches!(ending, Assembled::Parsed(_)),
        holds,
        "{payload:02x?} {format:?}"
      );
      assert_eq!(ending == Assembled::Malformed, !holds, "{payload:02x?} {format:?}");
    }
  }
  // The code's leading zero bits show it at the payload's byte, before the stop bit's.
  malformed_at(&[0x00, 0x00, 0x00, 0x05, 0x06, 0x06, 0x01, 0x00, 0x80], 8);
}

#[test]
fn a_payload_that_no_set_fits_is_malformed_beside_no_set() {
  // Whatever the set, the delay fields are two of equal length for each buffer, an even count of bits, 4,096 at most
  // (sections D.1.2 and E.2.2): the identifier 0 and seven zero bits, whose last bits hold no bit of 1 for the alignment
  // bits, fit none, in a sample and a byte stream of the message alone, and beside a record whose set the walk lacks,
  // whose set without HRD parameters the message, noted as far as read, does not fit either (the review of revision
  // 233).
  let spoiled = unit(0, 6, &[0x00, 0x01, 0x80, 0x80]);
  for (format, bytes) in [
    (units(4), prefixed(4, &[&spoiled])),
    (Format::ByteStream, byte_stream(&[&spoiled])),
  ] {
    assert_eq!(packet(format, &bytes).0, Assembled::Malformed, "{format:?}");
  }
  let plain = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let bytes = record(100, 0, 40, (&[&plain], &[&picture(0, 0)]), &[]);
  let (state, mapped) = joined(Binding::SamplesToo, &bytes, Some(&prefixed(4, &[&spoiled])));
  assert_eq!(state, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
  // The fit beside no known set: the identifier alone, 48 bits of fields with their alignment bits, and the most fields
  // hold; a bit more than the most, and the seven zero bits, do not.
  for (room, tail, expected) in [
    (7, Some(0x40), Fit::Holds),
    (55, Some(0x40), Fit::Holds),
    (4_103, None, Fit::Holds),
    (4_104, None, Fit::Malformed),
    (7, Some(0x00), Fit::Malformed),
  ] {
    let alignments = (0..=7)
      .filter(|&count| tail.is_none_or(|tail| ends_aligned(tail, count)))
      .fold(0, |alignments, count| alignments | count_bit(count));
    assert_eq!(fit(None, room, alignments), expected, "{room} {tail:?}");
  }
}

#[test]
fn a_unit_too_short_for_what_the_walk_reads_is_no_limits_to_hide() {
  // The same units in a packet whose length comes late, of which the header storage holds no byte after their header
  // byte, the fifth: the byte shows them malformed, with its warning (the review of revision 252 of plan Phase 4, task
  // 9).
  for sample in [
    &[0x00, 0x00, 0x00, 0x03, 0x66, 0x00, 0x80][..],
    &[0x00, 0x00, 0x00, 0x02, 0x07, 0x42],
  ] {
    let whole = assemble::<H264Header>(units(4), Framing::Packet, sample, &[sample], &Limits::new());
    assert_eq!(whole.0, Assembled::Malformed);
    assert_eq!(whole.1.sets.warnings.findings().count(), 1);
    let singles: Vec<&[u8]> = sample.chunks(1).collect();
    for pieces in [&[sample][..], &[&sample[..5], &sample[5..]], &singles] {
      for held in 5..=sample.len() {
        let storage = u64::try_from(H264Header::CHARGE.checked_add(held).unwrap()).unwrap();
        let limits = Limits::new().with_header_bytes_per_stream(storage);
        let (ending, fields) = unstated::<H264Header>(units(4), pieces, &limits);
        assert_eq!(
          (ending.unwrap(), fields),
          whole,
          "{sample:02x?} {} {held}",
          pieces.len()
        );
      }
    }
  }
}

#[test]
fn no_wait_for_the_rest_hides_a_fault_that_the_bytes_show() {
  // A record of 31 sequence parameter sets, the first malformed within its fields, by the three bytes of 0 that no NAL
  // unit holds, or of another type, or after one that is read, before the bytes that the others take at their fewest;
  // and a sample whose first message's payloadSize runs past its unit, before that unit's end (the review of revision
  // 253 of plan Phase 4, task 9).
  let set = unit(3, 7, &high_sequence(0).trailed());
  let forbidden = [0x67, 100, 0, 40, 0, 0, 0, 0, 0, 0x80];
  let mistyped = [0x68, 100, 0, 40, 0, 0, 0, 0, 0, 0x80];
  let format = configuration(Binding::RecordOnly);
  let cases: [(&[&[u8]], usize); 3] = [
    (&[&forbidden], 18),
    (&[&mistyped], 9),
    (&[&set, &mistyped], 8 + set.len() + 3),
  ];
  for (first, read) in cases {
    let mut sets: Vec<&[u8]> = first.to_vec();
    sets.resize(31, &set);
    faulty_from::<H264Header>(format, &record(100, 0, 40, (&sets, &[]), &[]), read);
  }
  let mut sample = vec![0, 0, 0, 100, 6, 0, 250];
  sample.resize(140, 0x55);
  faulty_from::<H264Header>(units(4), &sample, 7);
}

#[test]
fn a_unit_too_short_for_what_the_walk_reads_keeps_its_header_warning() {
  // An SEI NAL unit of header 0x66, of nal_ref_idc 3, and a sequence parameter set of header 0x07, of nal_ref_idc 0, each
  // shorter than the fewest bytes of what the walk reads of it, lie within the sample: the header's warning stays beside
  // the malformation, whatever the framing and the deliveries (section 7.4.1). One whose length runs past the sample's
  // end warns of nothing.
  let limits = Limits::new()
    .with_header_bytes_per_stream(u64::MAX)
    .with_work_units(u64::MAX);
  for (sample, warned) in [
    (&[0x00, 0x00, 0x00, 0x03, 0x66, 0x00, 0x80][..], 1),
    (&[0x00, 0x00, 0x00, 0x02, 0x07, 0x42][..], 1),
    (&[0x00, 0x00, 0x00, 0x05, 0x66, 0x00, 0x80][..], 0),
  ] {
    let mut input = vec![2, 1, 0, 0, 0, 0];
    input.extend(sample);
    assert_eq!(crate::fuzzing_entry_points::h264_codec(&input).outcome(), "malformed");
    let singles: Vec<&[u8]> = sample.chunks(1).collect();
    for framing in [Framing::Packet, Framing::Stream] {
      let (ending, single) = assemble::<H264Header>(units(4), framing, sample, &singles, &limits);
      let (_, whole) = assemble::<H264Header>(units(4), framing, sample, &[sample], &limits);
      assert_eq!(ending, Assembled::Malformed, "{framing:?}");
      assert_eq!(single, whole, "{framing:?}");
      assert_eq!(
        single.sets.warnings.findings().count(),
        warned,
        "{sample:02x?} {framing:?}"
      );
    }
  }
  let (ending, mapped) = packet(units(4), &[0x00, 0x00, 0x00, 0x03, 0x66, 0x00, 0x80]);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.reference_indication"]);
}

#[test]
fn a_message_beside_its_record_set_is_judged_without_a_slice_in_both_bindings() {
  // A sample of the message alone, whose payload of the identifier alone cannot hold the 48 bits of delay fields that
  // the record's set calls for (section D.1.2), or that names a set that neither the record nor the sample before it
  // holds (section 7.4.1.2.1): the record and the sample, read from its start, hold every set before the message, so
  // that the stream is damaged whether or not the samples may hold sets.
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let bytes = record(100, 0, 40, (&[&set], &[&picture(0, 0)]), &[]);
  for binding in [Binding::RecordOnly, Binding::SamplesToo] {
    for buffering in [identifier_alone(), message(1)] {
      let (state, mapped) = joined(binding, &bytes, Some(&prefixed(4, &[&buffering])));
      assert_eq!(state, Assembled::Malformed, "{binding:?}");
      assert_eq!(codes(&mapped), ["h264.activation_damaged"], "{binding:?}");
    }
  }
  // A byte stream's walk before its first slice may yet pass the message's access unit over, whose sets came before the
  // stream's bytes: a message that names a set that the stream lacks establishes nothing there.
  let (ending, mapped) = packet(Format::ByteStream, &byte_stream(&[&message(1)]));
  assert_ne!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn a_message_alone_beside_counts_above_0_fits_the_details() {
  // 33 sequence and 33 picture parameter sets, of which the walk keeps 32 of each and counts one, then the message, and
  // no slice: the details give both counts beside the message's identifier alone, which the walk that stopped before
  // its first slice read, in both representations.
  let sequences: Vec<Vec<u8>> = (0..33_u32)
    .map(|index| sequence_unit(3, &plain_sequence(index.checked_rem(32).unwrap(), 100, 40, 120)))
    .collect();
  let pictures: Vec<Vec<u8>> = (0..33).map(|index| picture(index, 0)).collect();
  let buffering = message(0);
  let mut all: Vec<&[u8]> = sequences.iter().chain(&pictures).map(Vec::as_slice).collect();
  all.push(&buffering);
  for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
    let (ending, mapped) = packet(format, &bytes);
    let details = details(&mapped);
    let counts = (
      details.omitted_sequence_parameter_sets(),
      details.omitted_picture_parameter_sets(),
    );
    assert_eq!(counts, (Some(1), Some(1)), "{format:?}");
    let activation = details.activation().unwrap();
    assert_eq!(activation.picture_parameter_set_identifier(), None, "{format:?}");
    assert_eq!(activation.buffering_period_sequence_parameter_set_identifier(), Some(0));
    assert!(fits_status(&mapped.details, &ending.status()), "{format:?} {ending:?}");
  }
}
