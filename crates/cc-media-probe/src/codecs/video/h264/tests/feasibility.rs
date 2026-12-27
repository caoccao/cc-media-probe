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

//! The cases of the reviews of revisions 230 and 231: a byte stream that starts at a slice data partition B or C may
//! lack the sets that its first slice names; a payload whose delay bits no reading of fields of one length fits is
//! malformed beside no set; a cut byte-stream unit is malformed where it is both with the zero bytes after it and
//! without them, and its message as soon as its bytes show it, a zero byte among them; a sample's unit is malformed
//! where the emulation prevention bytes that the payload calls for, or the lack of room for one, leave it no length,
//! a buffering-period message's alignment bits among what fixes them; an identifier beyond 31 is judged beside a set
//! of it; a field's warning stands beside a later malformation; and a recovery-point message is judged beside the
//! first picture's picture parameter set without its sequence parameter set.

use super::super::{Format, H264Header};
use super::builders::{coded_slice, decoder_sequence, delimiter, plain_sequence, sequence_unit, slice};
use super::support::{baseline_picture, byte_stream, codes, offered, packet, prefixed, unit, units};
use crate::Limits;
use crate::codecs::reading::{MapHeader, deliver};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

/// A picture parameter set NAL unit `identifier` that names sequence parameter set `sequence`.
fn picture(identifier: u32, sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, sequence).trailed())
}

/// Asserts that `bytes` of `format`, read in one call of `work` units and of one unit fewer, is malformed with them and
/// not with one fewer, in both framings.
fn malformed_in(format: Format, bytes: &[u8], work: u64) {
  for framing in [Framing::Packet, Framing::Stream] {
    for (work, malformed) in [(work, true), (work.checked_sub(1).unwrap(), false)] {
      let limits = Limits::new().with_work_units(work);
      let ending = deliver::<H264Header>(format, framing, bytes, &[bytes], &limits);
      assert_eq!(
        ending == Assembled::Malformed,
        malformed,
        "{bytes:02x?} {framing:?} {work}"
      );
    }
  }
}

#[test]
fn a_byte_stream_that_starts_at_a_later_partition_may_lack_the_sets_that_its_first_slice_names() {
  // A partition A is passed over as a slice; a partition B or C follows its partition A, which came before the
  // stream's bytes (section 7.4.1.2.3): each leaves the slice's link, to a picture parameter set that the stream lacks,
  // establishing nothing, whatever the deliveries.
  let sequence = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let later = coded_slice((1, 1), 5, 0);
  for partition in [coded_slice((2, 1), 5, 0), unit(1, 3, &[0x80]), unit(1, 4, &[0x80])] {
    let bytes = byte_stream(&[&partition, &sequence, &later]);
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for pieces in [vec![bytes.as_slice()], singles] {
      let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &bytes, &pieces, true);
      let ending = ending.unwrap();
      assert!(matches!(ending, Assembled::Parsed(_)), "{partition:02x?} {ending:?}");
      let mut budget = Budget::new(&Limits::new());
      let mapped = header.build(&ending, &bytes, &mut budget, 0).unwrap();
      assert!(codes(&mapped).contains(&"h264.candidates_missing"), "{partition:02x?}");
      assert!(!codes(&mapped).contains(&"h264.activation_damaged"), "{partition:02x?}");
    }
  }
}

#[test]
fn a_cut_byte_stream_unit_is_malformed_where_it_is_with_its_zero_bytes_and_without_them() {
  // A recovery-point or buffering-period payload of one byte of 0, whose code cannot end there, or of no byte, whose
  // first field has no bit: with the zero byte the unit's, or ended before it, none can be completed (section B.2).
  for bytes in [
    &[0x00, 0x00, 0x00, 0x01, 0x06, 0x06, 0x01, 0x00][..],
    &[0x00, 0x00, 0x00, 0x01, 0x06, 0x00, 0x01, 0x00][..],
    &[0x00, 0x00, 0x00, 0x01, 0x06, 0x06, 0x00][..],
    &[0x00, 0x00, 0x00, 0x01, 0x06, 0x00, 0x00][..],
  ] {
    for framing in [Framing::Packet, Framing::Stream] {
      let ending = deliver::<H264Header>(Format::ByteStream, framing, bytes, &[bytes], &Limits::new());
      assert_eq!(ending, Assembled::Malformed, "{bytes:02x?} {framing:?}");
    }
  }
}

#[test]
fn a_byte_stream_message_is_malformed_as_soon_as_its_bytes_show_it() {
  // A recovery-point payload of ten bytes is longer than its fields at their longest: the size's byte shows it, the
  // seventh, as in a sample.
  let mut bytes = vec![0x00, 0x00, 0x00, 0x01, 0x06, 0x06, 0x0a];
  bytes.extend([0xff; 10]);
  bytes.push(0x80);
  malformed_in(Format::ByteStream, &bytes, 7);
}

#[test]
fn a_zero_byte_shows_a_byte_stream_message_malformed_where_both_readings_are() {
  // A recovery-point or buffering-period payloadSize of 0, which leaves the first field no bit, and a payload of one
  // zero byte, in which the field's code cannot end: whether the zero byte is the unit's or follows its end, before a
  // start code (section B.2), the unit is malformed, as the zero byte shows (the review of revision 231).
  for (bytes, work) in [
    (&[0x00, 0x00, 0x00, 0x01, 0x06, 0x06, 0x00, 0x80][..], 7),
    (&[0x00, 0x00, 0x00, 0x01, 0x06, 0x00, 0x00, 0x80][..], 7),
    (&[0x00, 0x00, 0x00, 0x01, 0x06, 0x06, 0x01, 0x00, 0x80][..], 8),
    (&[0x00, 0x00, 0x00, 0x01, 0x06, 0x00, 0x01, 0x00, 0x80][..], 8),
  ] {
    malformed_in(Format::ByteStream, bytes, work);
  }
}

#[test]
fn a_buffering_period_message_whose_alignment_bits_leave_no_place_for_an_emulation_prevention_byte_is_malformed() {
  // Sequence parameter set 0, whose NAL HRD of one buffer of 12-bit fields calls for 24 bits of delay fields, then a
  // message that names it in a unit a byte longer than its payload and stop bit: once read, its identifier fixes the
  // payload's last byte, 0x40 or 0xc0, before which no emulation prevention byte can come, nor before the stop bit's
  // byte, so that the identifier's byte shows that the unit's length holds none (sections 7.4.1 and D.1.1; the review
  // of revision 231).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 12));
  let mut bytes = prefixed(4, &[&set]);
  let at = bytes.len().checked_add(8).unwrap();
  bytes.extend([
    0x00, 0x00, 0x00, 0x09, 0x06, 0x00, 0x04, 0x80, 0x00, 0x00, 0x03, 0x40, 0x80,
  ]);
  malformed_in(units(4), &bytes, u64::try_from(at).unwrap());
}

#[test]
fn a_sample_unit_is_malformed_where_its_emulation_prevention_bytes_leave_it_no_length() {
  // A recovery-point payload of seven bytes takes a code of 22 leading zero bits at least, which calls for an emulation
  // prevention byte that the unit's length leaves no room for; one of three bytes cannot hold such a byte, which alone
  // would leave the two bytes after it the stop bit's byte (section 7.4.1): the size's byte shows both.
  malformed_in(
    units(4),
    &[
      0x00, 0x00, 0x00, 0x0b, 0x06, 0x06, 0x07, 0x00, 0x00, 0x02, 0xff, 0xff, 0xff, 0xff, 0x80,
    ],
    7,
  );
  malformed_in(
    units(4),
    &[0x00, 0x00, 0x00, 0x08, 0x06, 0x06, 0x03, 0x02, 0xff, 0x90, 0x80, 0x80],
    7,
  );
}

#[test]
fn an_identifier_beyond_31_is_judged_beside_a_set_of_it() {
  // Sequence parameter set 32, beyond the range, whose NAL HRD of one buffer calls for 48 bits of delay fields, and a
  // message that names it with no delay fields: malformed as the walk reads it, whether the slice follows the message
  // or a delimiter comes between them.
  let set = sequence_unit(3, &decoder_sequence(32, 1, 24));
  let message = unit(0, 6, &[0x00, 0x02, 0x04, 0x30, 0x80]);
  let named = picture(0, 32);
  for all in [
    vec![&set, &named, &message, &slice(0)],
    vec![&set, &named, &message, &delimiter(), &slice(0)],
  ] {
    let units: Vec<&[u8]> = all.iter().map(|unit| unit.as_slice()).collect();
    let (ending, mapped) = packet(Format::ByteStream, &byte_stream(&units));
    assert_eq!(ending, Assembled::Malformed);
    assert!(codes(&mapped).contains(&"h264.identifier"));
  }
}

#[test]
fn a_field_warning_stands_beside_a_later_malformation() {
  // Beside a set without HRD parameters: changing_slice_group_idc 3, before a stop bit within its byte or alignment
  // bits of zeros, and a message that ends after its identifier, before a stop bit within its byte, warn and are
  // malformed, in both representations (plan section 7.4).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  for (payload, code) in [
    (&[0x06, 0x01, 0x9c, 0x40][..], "h264.recovery_point"),
    (&[0x06, 0x01, 0x98, 0x80][..], "h264.recovery_point"),
    (&[0x00, 0x01, 0xc0, 0x40][..], "h264.buffering_period_unexpected"),
  ] {
    let message = unit(0, 6, payload);
    let (sample, stream) = (
      prefixed(4, &[&set, &message]),
      byte_stream(&[&set, &message, &delimiter()]),
    );
    for (format, bytes) in [(units(4), sample), (Format::ByteStream, stream)] {
      let (ending, mapped) = packet(format, &bytes);
      assert_eq!(ending, Assembled::Malformed, "{payload:02x?} {format:?}");
      assert!(
        codes(&mapped).contains(&code),
        "{payload:02x?} {format:?} {:?}",
        codes(&mapped)
      );
    }
  }
}

#[test]
fn a_recovery_point_message_is_judged_beside_the_first_picture_set_without_its_sequence_set() {
  // changing_slice_group_idc 1 before a slice whose picture parameter set holds one slice group, which names sequence
  // parameter set 0, that the sample lacks, or that it read as its 33rd and did not keep (section D.2.8).
  let recovery = unit(0, 6, &[0x06, 0x01, 0x8c, 0x80]);
  let (named, later) = (picture(0, 0), coded_slice((1, 1), 5, 0));
  let other = sequence_unit(3, &plain_sequence(1, 100, 40, 120));
  let omitted = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let mut kept: Vec<&[u8]> = vec![&other; 32];
  kept.push(&omitted);
  for sets in [vec![other.as_slice()], kept] {
    let mut all = sets;
    all.extend([named.as_slice(), &recovery, &later]);
    let (_, mapped) = packet(units(4), &prefixed(4, &all));
    assert!(codes(&mapped).contains(&"h264.recovery_point"), "{:?}", codes(&mapped));
  }
}
