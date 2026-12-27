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

//! The cases of the reviews of revisions 231 and 232: what the bytes established stands beside a later malformation or
//! a cut, a set that zero bytes may end or go on past, a first message as far as it is read, a buffering-period
//! message's identifier among it, a slice header's field that a bit of 1 follows, and the warnings of the fields that
//! zero bytes complete where the unit is malformed both ways; a set whose two HRD structures give different lengths
//! warns and tells no length of the delay fields, only their count, wherever it lies; and a unit that section 7.4.1.2.3
//! places after another shows, where it leads the stream, that the stream began after units that it could not read,
//! and after the first VCL NAL unit of a primary coded picture, that a parameter set after it starts another access
//! unit.

use super::super::{Binding, Format, H264Header};
use super::builders::{
  coded_slice, decoder_sequence, decoders_sequence, delimiter, joined, message_with, parsed, plain_sequence,
  sequence_unit, slice, waits,
};
use super::support::{
  baseline_picture, byte_stream, codes, configuration, offered, packet, prefixed, record, unit, units,
};
use crate::Limits;
use crate::codecs::reading::{MapHeader, Mapped};
use crate::codecs::video::parameter_sets::combined;
use crate::codecs::{Assembled, Framing};
use crate::details::h264::Chroma;
use crate::input::Budget;

/// A picture parameter set NAL unit `identifier` that names sequence parameter set `sequence`.
fn picture(identifier: u32, sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, sequence).trailed())
}

#[test]
fn a_cut_set_malformed_both_ways_keeps_what_it_holds_before_its_zero_bytes() {
  // A malformed sequence parameter set that the end of the data cuts after none to three zero bytes: where the zero
  // bytes may be the set's or follow its end, both readings are malformed, and the set keeps its fields as a set that
  // three zero bytes end does (section B.2).
  let set = [0x67, 0x64, 0x00, 0x28, 0xac, 0xd9, 0x40, 0x78, 0x02, 0x26, 0x40, 0x80];
  for zeros in 0..=3 {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x01];
    bytes.extend(set);
    bytes.extend(vec![0x00; zeros]);
    for framing in [Framing::Packet, Framing::Stream] {
      let (ending, header, _) = offered(Format::ByteStream, framing, &bytes, &[&bytes], true);
      assert_eq!(ending, Some(Assembled::Malformed), "{zeros} {framing:?}");
      assert_eq!(header.sets.sequence_count, 1, "{zeros} {framing:?}");
    }
  }
}

/// Asserts that each prefix of `sample`, a packet of length-prefixed NAL units of its own known length, received beside
/// a record of either binding whose one set's NAL HRD of one buffer calls for two delay fields of `length` bits each,
/// damages the activation from `damaged` bytes on, and not before, however much of the packet came.
pub(super) fn received_beside_a_record(length: u64, sample: &[u8], damaged: usize) {
  let set = sequence_unit(3, &decoder_sequence(0, 1, length));
  let bytes = record(100, 0, 40, (&[&set], &[&picture(0, 0)]), &[]);
  let format = Format::LengthPrefixed {
    length_size: 4,
    record: Chroma::default(),
  };
  for binding in [Binding::RecordOnly, Binding::SamplesToo] {
    let (record_header, record_ending) = parsed(configuration(binding), &bytes);
    for received in 5..=sample.len() {
      let whole = received == sample.len();
      let (ending, walk, _) = offered(format, Framing::Packet, sample, &[&sample[..received]], whole);
      let ending = ending.unwrap();
      let mut budget = Budget::new(&Limits::new());
      let walked = Some((&walk, &ending));
      let (state, mapped) = combined(&record_header, &record_ending, &bytes, walked, &mut budget);
      let mapped = mapped.unwrap();
      if received < damaged {
        assert!(waits(&state), "{binding:?} {received} {state:?}");
        assert!(
          !codes(&mapped).contains(&"h264.activation_damaged"),
          "{binding:?} {received}"
        );
      } else {
        assert_eq!(state, Assembled::Malformed, "{binding:?} {received}");
        assert_eq!(codes(&mapped), ["h264.activation_damaged"], "{binding:?} {received}");
      }
    }
  }
}

#[test]
fn a_message_read_whole_stands_beside_a_cut_after_it() {
  // An SEI NAL unit that starts with a buffering-period message of no delay fields, then user data: from the message's
  // last byte on, its activation damages the stream, beside an avc1 record as beside an avc3 record.
  received_beside_a_record(
    24,
    &[0x00, 0x00, 0x00, 0x08, 0x06, 0x00, 0x01, 0xc0, 0x03, 0x01, 0xff, 0x80],
    8,
  );
}

#[test]
fn a_buffering_period_identifier_read_stands_beside_a_cut_payload() {
  // A buffering-period message whose identifier 0 leaves 15 bits of its payload, too few for the set's 48 bits of delay
  // fields, and one whose identifier 1 names no set: from the identifier's byte on, before the payload is read whole,
  // the activation damages the stream (plan section 7.4, "Malformed").
  received_beside_a_record(24, &[0x00, 0x00, 0x00, 0x06, 0x06, 0x00, 0x02, 0xff, 0xff, 0x80], 8);
  let mut named = vec![0x00, 0x00, 0x00, 0x0b, 0x06, 0x00, 0x07, 0x5f];
  named.extend([0xff; 6]);
  named.push(0x80);
  received_beside_a_record(24, &named, 8);
}

#[test]
fn a_zero_byte_that_completes_an_identifier_warns_where_the_unit_is_malformed_both_ways() {
  // A buffering-period message whose identifier, 39, ends within a zero byte, after which the payload holds no
  // alignment bits: the unit is malformed both where the zero byte is its own and where it ended before it, and the
  // identifier beyond 31 warns (section D.2.2), in a byte stream as in a sample.
  let message = [0x06, 0x00, 0x02, 0x05, 0x00, 0x80];
  for (format, bytes) in [
    (units(4), prefixed(4, &[&message])),
    (Format::ByteStream, byte_stream(&[&message])),
  ] {
    let (ending, mapped) = packet(format, &bytes);
    assert_eq!(ending, Assembled::Malformed, "{format:?}");
    assert!(
      codes(&mapped).contains(&"h264.identifier"),
      "{format:?} {:?}",
      codes(&mapped)
    );
  }
}

#[test]
fn a_message_read_whole_stands_beside_a_malformed_unit() {
  // A message that ends after its identifier, before a stop bit within its byte, that names a record's set without HRD
  // parameters: the unit is malformed, and the message read whole warns as beside a set of the sample (section D.2.2).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let bytes = record(100, 0, 40, (&[&set], &[&picture(0, 0)]), &[]);
  let sample = prefixed(4, &[&unit(0, 6, &[0x00, 0x01, 0xc0, 0x40])]);
  let (state, mapped) = joined(Binding::SamplesToo, &bytes, Some(&sample));
  assert_eq!(state, Assembled::Malformed);
  assert!(
    codes(&mapped).contains(&"h264.buffering_period_unexpected"),
    "{:?}",
    codes(&mapped)
  );
}

#[test]
fn a_set_whose_decoders_give_different_lengths_warns_and_tells_no_delay_fields() {
  // NAL HRD parameters of two buffers of 32-bit fields and VCL HRD parameters of one of 3-bit fields, which section
  // E.2.2 calls for of one length: the set does not tell the length of the delay fields, which section D.2.2 gives as
  // that of the one value, so that its six fields take one of its two lengths, 192 or 18 bits in all, and no other
  // count, in the sample, in a byte stream and beside the record alike.
  let set = sequence_unit(3, &decoders_sequence(0, (2, 32), Some((1, 3))));
  let (named, first) = (picture(0, 0), slice(0));
  for (delays, malformed) in [
    (0, true),
    (4, true),
    (6, true),
    (128, true),
    (134, true),
    (196, true),
    (18, false),
    (192, false),
  ] {
    let buffering = message_with(0, delays);
    let all = [set.as_slice(), &named, &buffering, &first];
    let bytes = record(100, 0, 40, (&[&set], &[&named]), &[]);
    let judge = |place: &str, (state, mapped): (Assembled<H264Header, ()>, Mapped)| {
      assert_eq!(state == Assembled::Malformed, malformed, "{delays} {place} {state:?}");
      assert!(codes(&mapped).contains(&"h264.delay_lengths"), "{delays} {place}");
    };
    judge(
      "record",
      joined(Binding::SamplesToo, &bytes, Some(&prefixed(4, &[&buffering, &first]))),
    );
    judge("sample", packet(units(4), &prefixed(4, &all)));
    judge("stream", packet(Format::ByteStream, &byte_stream(&all)));
  }
}

#[test]
fn a_slice_field_that_a_bit_of_one_follows_stands_beside_a_later_malformation() {
  // An IDR slice's slice_type 0, a P slice, which a third bit of 1 shows to hold before the unit ends without a bit of
  // 1 after pic_parameter_set_id, warns; one that the stop bit may end does not, in both representations.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let named = picture(0, 0);
  for (last, warns) in [(0xe0, true), (0xc0, false)] {
    let first = [0x65, last];
    let sample = prefixed(4, &[&set, &named, &first]);
    let stream = byte_stream(&[&set, &named, &first, &delimiter()]);
    for (format, bytes) in [(units(4), sample), (Format::ByteStream, stream)] {
      let (ending, mapped) = packet(format, &bytes);
      assert_eq!(ending, Assembled::Malformed, "{last:02x} {format:?}");
      assert_eq!(
        codes(&mapped).contains(&"h264.slice_type"),
        warns,
        "{last:02x} {format:?}"
      );
    }
  }
}

/// The units that section 7.4.1.2.3 places after the first VCL NAL unit of the primary coded picture of their access
/// unit, other than a partition A: a partition B and C, a slice of an auxiliary coded picture, the ends of a sequence
/// and of the stream, filler data, and units of types 0 and 24.
fn after_picture() -> [Vec<u8>; 8] {
  [
    unit(1, 3, &[0x80]),
    unit(1, 4, &[0x80]),
    unit(1, 19, &[0x80]),
    unit(0, 10, &[]),
    unit(0, 11, &[]),
    unit(0, 12, &[0xff, 0x80]),
    unit(0, 0, &[0x80]),
    unit(0, 24, &[0x80]),
  ]
}

#[test]
fn a_unit_placed_after_another_shows_where_it_leads_the_stream_that_it_began_after_its_sets() {
  // A unit that section 7.4.1.2.3 places after another, of its access unit or its set, then set 0 and a non-IDR slice
  // that names picture parameter set 0, which the stream lacks: where it leads the stream, the stream began after units
  // that it could not read, the picture parameter set perhaps among them, and the link establishes nothing; after an
  // access unit delimiter or a set, the unit that it follows lies within the stream, which the link damages then,
  // unless a partition B or C follows the set, which may hold the access unit's picture, so that the second set starts
  // another access unit and ends the walk there, partially parsed by design (the maintainer's choice at the review of
  // revision 238 of plan Phase 4, task 8); after a delimiter the walk read no set before it, and starts again there,
  // while a sequence parameter set extension there is malformed at its header, since it is not the next unit after a
  // sequence parameter set (section 7.4.1.2.3; the maintainer's choice at the review of revision 240). After the end of
  // the stream the set begins another bitstream, read from its start, wherever that end lies.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let first = coded_slice((1, 2), 0, 0);
  let mut placed = after_picture().to_vec();
  placed.push(unit(3, 13, &[0x80]));
  for leading in placed {
    for before in [None, Some(delimiter()), Some(set.clone())] {
      let units: Vec<&[u8]> = before
        .iter()
        .map(Vec::as_slice)
        .chain([leading.as_slice(), &set, &first])
        .collect();
      let bytes = byte_stream(&units);
      let (ending, mapped) = packet(Format::ByteStream, &bytes);
      let partition = matches!(leading.first().map(|byte| byte & 0x1f), Some(3 | 4));
      let extension = leading.first().map(|byte| byte & 0x1f) == Some(13);
      let ended = leading.first().map(|byte| byte & 0x1f) == Some(11);
      if before.is_none() && !ended {
        assert!(matches!(ending, Assembled::Parsed(_)), "{leading:02x?} {ending:?}");
        assert_eq!(codes(&mapped), ["h264.candidates_missing"], "{leading:02x?}");
      } else if extension && before.as_ref() != Some(&set) {
        assert_eq!(ending, Assembled::Malformed, "{before:02x?}");
        assert_eq!(codes(&mapped), [] as [&str; 0], "{before:02x?}");
      } else if partition && before.as_ref() == Some(&set) {
        assert_eq!(ending, Assembled::PartiallyParsedByDesign(()), "{leading:02x?}");
        assert_eq!(codes(&mapped), ["h264.candidates_missing"], "{leading:02x?}");
      } else {
        assert_eq!(ending, Assembled::Malformed, "{leading:02x?} {before:02x?}");
        assert_eq!(
          codes(&mapped),
          ["h264.activation_damaged"],
          "{leading:02x?} {before:02x?}"
        );
      }
    }
  }
}

#[test]
fn a_parameter_set_after_a_later_partition_starts_another_access_unit() {
  // A partition A, or a unit that section 7.4.1.2.3 places after the first VCL NAL unit of the primary coded picture,
  // then a set whose NAL HRD parameters call for a buffering-period message, a picture parameter set and an IDR slice:
  // the set starts the slice's access unit, read from its start (section 7.4.1.2.3), which lacks the message, whatever
  // unit came first and whatever the deliveries; after a sequence parameter set extension, which a set comes right
  // before, the stream began within the slice's access unit, which is not judged.
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let (named, first) = (picture(0, 0), slice(0));
  let extension = unit(3, 13, &[0x80]);
  let bytes = byte_stream(&[&extension, &set, &named, &first]);
  let (ending, mapped) = packet(Format::ByteStream, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert!(codes(&mapped).is_empty(), "{:?}", codes(&mapped));
  let mut partitions = after_picture().to_vec();
  partitions.push(coded_slice((2, 1), 5, 0));
  for partition in partitions {
    let bytes = byte_stream(&[&partition, &set, &named, &first]);
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for pieces in [vec![bytes.as_slice()], singles] {
      let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &bytes, &pieces, true);
      let ending = ending.unwrap();
      assert!(matches!(ending, Assembled::Parsed(_)), "{partition:02x?} {ending:?}");
      let mut budget = Budget::new(&Limits::new());
      let mapped = H264Header::build(&header, &ending, &bytes, &mut budget, 0).unwrap();
      assert!(
        codes(&mapped).contains(&"h264.buffering_period_missing"),
        "{partition:02x?} {:?}",
        codes(&mapped)
      );
    }
  }
}
