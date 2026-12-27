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

//! The two fields that name the sets of the first picture's activation (part 8b): the buffering-period message, read
//! only where section 7.4.1.2.3 places it, the first slice header's `pic_parameter_set_id`, read however the bytes
//! come, and the pool that keeps the RBSP of the sequence parameter sets for their comparison.

use super::super::Format;
use super::super::parser::Binding;
use super::builders::{
  coded_slice, delimiter, joined, message, plain_sequence, sequence_unit, slice, slice_extension, user_data,
};
use super::support::{
  Payload, baseline_picture, byte_stream, codes, details, offered, packet, prefixed, record, unit, units,
};
use crate::codecs::{Assembled, Framing};

/// A picture parameter set NAL unit `identifier` that names sequence parameter set `sequence`.
fn picture(identifier: u32, sequence: u32) -> Vec<u8> {
  unit(3, 8, &baseline_picture(identifier, sequence).trailed())
}

/// The buffering-period identifier and the picture parameter set identifier that `bytes`, a sample, name.
fn named(bytes: &[u8]) -> (Option<u32>, Option<u32>) {
  let (_, mapped) = packet(units(4), bytes);
  details(&mapped).activation().map_or((None, None), |activation| {
    (
      activation.buffering_period_sequence_parameter_set_identifier(),
      activation.picture_parameter_set_identifier(),
    )
  })
}

#[test]
fn only_the_first_message_of_the_first_sei_unit_is_read() {
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let (picture_set, first) = (picture(0, 0), slice(0));
  assert_eq!(
    named(&prefixed(4, &[&message(0), &set, &picture_set, &first])),
    (Some(0), Some(0))
  );
  // A first SEI unit of user data: the message after it, which section 7.4.1.2.3 does not allow there, is not read.
  assert_eq!(
    named(&prefixed(4, &[&user_data(), &message(0), &set, &picture_set, &first])),
    (None, Some(0))
  );
  // An access unit delimiter after the first SEI unit and a unit that may hold its access unit's primary coded picture,
  // a coded slice extension of Annexes F to I, ends that access unit and the walk, whose message stands, so that a
  // later SEI unit and the slice are not read (section 7.4.1.2.3; the maintainer's choice at the review of revision
  // 235). A byte stream's walk that read no sequence parameter set yet starts the access unit again there instead, after
  // which an SEI unit is its first.
  let extension = slice_extension();
  let ended: [&[u8]; 6] = [&message(0), &extension, &delimiter(), &set, &picture_set, &first];
  assert_eq!(named(&prefixed(4, &ended)), (Some(0), None));
  let again: [&[u8]; 7] = [
    &user_data(),
    &extension,
    &delimiter(),
    &message(0),
    &set,
    &picture_set,
    &first,
  ];
  assert_eq!(named(&prefixed(4, &again)), (None, None));
  // There, the message after the delimiter, read as the first, names set 0 before the stream read any set, which the
  // stream read from its start then shows damaged (the review of revision 234).
  for (units, malformed, expected) in [
    (&ended[..], false, (None, Some(0))),
    (&again[..], true, (Some(0), None)),
  ] {
    let stream = byte_stream(units);
    let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &stream, &[&stream], true);
    assert_eq!(ending == Some(Assembled::Malformed), malformed, "{ending:?}");
    let activation = header.activation;
    let identifier = activation.buffering_period().map(|period| period.identifier);
    assert_eq!((identifier, activation.picture), expected);
  }
  // A byte stream's slice passed over before its first sequence parameter set ends that access unit too.
  let stream = byte_stream(&[&message(0), &slice(0), &set, &picture_set, &first]);
  let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &stream, &[&stream], true);
  assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
  assert_eq!((header.slices, header.activation.buffering_period()), (1, None));
  assert_eq!(header.activation.picture, Some(0));
}

#[test]
fn a_message_identifier_beyond_its_range_warns_and_one_past_its_payload_is_malformed() {
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let sample = prefixed(4, &[&message(40), &set, &picture(0, 0), &slice(0)]);
  let (ending, mapped) = packet(units(4), &sample);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(codes(&mapped), ["h264.identifier", "h264.candidates_missing"]);
  // payloadType 0 and payloadSize 0, before a seq_parameter_set_id of one bit.
  let empty = unit(0, 6, &[0x00, 0x00, 0xc0]);
  let (ending, _) = packet(units(4), &prefixed(4, &[&empty, &set, &picture(0, 0), &slice(0)]));
  assert_eq!(ending, Assembled::Malformed);
  // An SEI unit too short for a message's type and size is malformed at its header.
  let (ending, _) = packet(units(4), &prefixed(4, &[&unit(0, 6, &[0x80]), &set, &slice(0)]));
  assert_eq!(ending, Assembled::Malformed);
}

#[test]
fn a_slice_header_too_short_for_its_fields_is_malformed() {
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  for short in [unit(3, 5, &[]), unit(3, 5, &[0x80])] {
    let (ending, _) = packet(units(4), &prefixed(4, &[&set, &short]));
    assert_eq!(ending, Assembled::Malformed, "{short:02x?}");
  }
  // In a byte stream, the next start code ends the slice before its fields.
  let stream = byte_stream(&[&set, &picture(0, 0), &unit(3, 5, &[0x02]), &set]);
  let (ending, _) = packet(Format::ByteStream, &stream);
  assert_eq!(ending, Assembled::Malformed);
  // The review of revision 223: three codes of one bit each, then zero bits to the unit's end, whose last bit of 1, the
  // third code's, is the stop bit, which the walk does not read as pic_parameter_set_id, however the unit ends.
  let stopped = unit(2, 1, &[0xe0]);
  let stream = byte_stream(&[&set, &picture(0, 0), &stopped, &set]);
  let (ending, _) = packet(Format::ByteStream, &stream);
  assert_eq!(ending, Assembled::Malformed);
  let (ending, _) = packet(units(4), &prefixed(4, &[&set, &picture(0, 0), &stopped]));
  assert_eq!(ending, Assembled::Malformed);
  // A bit of 1 in a later byte, after zero bits, shows the field whole.
  let later = unit(2, 1, &[0xe0, 0x00, 0x80]);
  let stream = byte_stream(&[&set, &picture(0, 0), &later, &set]);
  let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &stream, &[&stream], true);
  assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
  assert_eq!(header.activation.picture, Some(0));
}

#[test]
fn a_slice_header_skips_emulation_prevention_and_refuses_what_no_unit_holds() {
  // first_mb_in_slice 4194303 takes 22 leading zero bits, so its bytes start 0x000002, which the builder escapes.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let mut payload = Payload::default();
  payload.unsigned(4_194_303).unsigned(7).unsigned(5).bits(8, 0x5a);
  let escaped = unit(3, 5, &payload.trailed());
  assert_eq!(&escaped[1..5], &[0x00, 0x00, 0x03, 0x02]);
  let sample = prefixed(4, &[&set, &picture(5, 0), &escaped]);
  let (ending, header, _) = offered(units(4), Framing::Packet, &sample, &[&sample], true);
  assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
  assert_eq!(header.activation.picture, Some(5));
  let stream = byte_stream(&[&set, &picture(5, 0), &escaped]);
  let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &stream, &[&stream], true);
  assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
  assert_eq!(header.activation.picture, Some(5));
  // Written whole: 0x000002, 0x000003 before a byte above 0x03, and 40 leading zero bits after their escapes.
  let refused: [&[u8]; 3] = [
    &[0x65, 0x00, 0x00, 0x02, 0x80],
    &[0x65, 0x00, 0x00, 0x03, 0x04, 0x80],
    &[0x65, 0x00, 0x00, 0x03, 0x00, 0x00, 0x03, 0x00, 0x80],
  ];
  for slice in refused {
    let (ending, _) = packet(units(4), &prefixed(4, &[&set, &picture(0, 0), slice]));
    assert_eq!(ending, Assembled::Malformed, "{slice:02x?}");
    let stream = byte_stream(&[&set, &picture(0, 0), slice, &set]);
    let (ending, _) = packet(Format::ByteStream, &stream);
    assert_eq!(ending, Assembled::Malformed, "{slice:02x?}");
  }
}

#[test]
fn a_first_message_that_does_not_fit_its_unit_is_malformed() {
  // The review of revision 223: a buffering-period message of 50 bytes in a unit that holds one, a message whose unit
  // holds 0x000002 after it, and user data of 16 bytes in a unit that holds one, in both representations; and that of
  // revision 224: a message whose one byte after it holds no trailing bits, 0x40 and 0x81, without the room that
  // another message's type and size take; and that of revision 225: a message followed by room for another, whose stop
  // bit, in 0x40 or 0x81, starts no byte, as it does after messages of whole bytes.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let long = unit(0, 6, &[0x00, 0x32, 0xc0, 0x80]);
  // Written whole, since the builder would escape 0x000002 as 0x00000302.
  let spoiled = vec![0x06, 0x00, 0x01, 0xc0, 0x80, 0x00, 0x00, 0x02];
  let other = unit(0, 6, &[0x05, 0x10, 0xaa, 0x80]);
  let early = unit(0, 6, &[0x00, 0x01, 0xc0, 0x40]);
  let late = unit(0, 6, &[0x00, 0x01, 0xc0, 0x81]);
  let unaligned = unit(0, 6, &[0x00, 0x01, 0xc0, 0x03, 0x00, 0x40]);
  let within = unit(0, 6, &[0x00, 0x01, 0xc0, 0x03, 0x00, 0x81]);
  for first in [&long, &spoiled, &other, &early, &late, &unaligned, &within] {
    let (ending, _) = packet(units(4), &prefixed(4, &[first, &set, &picture(0, 0), &slice(0)]));
    assert_eq!(ending, Assembled::Malformed, "{first:02x?}");
    let stream = byte_stream(&[first, &set, &picture(0, 0), &slice(0)]);
    let (ending, _) = packet(Format::ByteStream, &stream);
    assert_eq!(ending, Assembled::Malformed, "{first:02x?}");
  }
  // A unit that ends with a zero byte is spoiled too, where its length shows it.
  let trailing = unit(0, 6, &[0x00, 0x01, 0xc0, 0x80, 0x00]);
  let (ending, _) = packet(units(4), &prefixed(4, &[&trailing, &set, &picture(0, 0), &slice(0)]));
  assert_eq!(ending, Assembled::Malformed);
  // Another message, of user data with no byte, leaves the first one's identifier read.
  let followed = unit(0, 6, &[0x00, 0x01, 0xc0, 0x05, 0x00, 0x80]);
  let sample = prefixed(4, &[&followed, &set, &picture(0, 0), &slice(0)]);
  assert_eq!(named(&sample), (Some(0), Some(0)));
}

#[test]
fn a_slice_header_reads_alike_however_its_bytes_come() {
  // pic_parameter_set_id 300 takes 17 bits, so the slice header's three fields take four bytes.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let mut payload = Payload::default();
  payload.unsigned(0).unsigned(7).unsigned(300).bits(8, 0x5a);
  let late = unit(3, 5, &payload.trailed());
  let stream = byte_stream(&[&set, &picture(0, 0), &late]);
  let whole = offered(Format::ByteStream, Framing::Stream, &stream, &[&stream], true);
  let singles: Vec<&[u8]> = stream.chunks(1).collect();
  let single = offered(Format::ByteStream, Framing::Stream, &stream, &singles, true);
  assert_eq!(whole.0, single.0);
  assert_eq!(whole.1.activation, single.1.activation);
  assert_eq!(whole.1.activation.picture, Some(300));
  // A stream that ends within the fields waits for bytes that cannot come.
  let cut = &stream[..stream.len().checked_sub(4).unwrap()];
  let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, cut, &[cut], true);
  assert!(matches!(ending, Some(Assembled::Ended { .. })), "{ending:?}");
  assert_eq!(header.activation.picture, None);
}

#[test]
fn a_set_whose_rbsp_does_not_fit_the_pool_is_omitted_with_every_set_after_it() {
  // pic_order_cnt_type 1 with 1600 offset_for_ref_frame values of 43 bits each: about 8.6 KiB of RBSP.
  let mut long = Payload::default();
  long
    .bits(8, 77)
    .bits(8, 0)
    .bits(8, 40)
    .unsigned(0)
    .unsigned(0)
    .unsigned(1);
  long.flag(false).signed(0).signed(0).unsigned(1600);
  for _ in 0..1600 {
    long.signed(1 << 20);
  }
  long
    .unsigned(4)
    .flag(false)
    .unsigned(119)
    .unsigned(67)
    .flag(true)
    .flag(true)
    .flag(false)
    .flag(false);
  let large = sequence_unit(3, &long);
  let small = sequence_unit(3, &plain_sequence(1, 100, 40, 120));
  let stream = byte_stream(&[&large, &small, &picture(0, 0), &slice(0)]);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  let details = details(&mapped);
  assert_eq!(details.sequence_parameter_sets().len(), 0);
  assert_eq!(details.omitted_sequence_parameter_sets(), Some(2));
  // The slice's chain ends at a set read and not kept, which establishes nothing.
  assert_eq!(
    codes(&mapped),
    ["h264.omitted_parameter_sets", "h264.candidates_missing"]
  );
  // The review of revision 224: the warning gives the pool's reason beside that of the 32 sets of a kind.
  let (_, _, warning) = mapped.findings[0].description();
  assert!(warning.contains("the pool of 8 KiB"), "{warning}");
}

#[test]
fn the_damage_names_the_identifiers_of_the_sets_read() {
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let far = unit(3, 8, &baseline_picture(300, 0).trailed());
  let stream = byte_stream(&[&set, &picture(2, 0), &far, &slice(5)]);
  let (ending, mapped) = packet(Format::ByteStream, &stream);
  assert_eq!(ending, Assembled::Malformed);
  let (_, _, message) = mapped
    .findings
    .iter()
    .find(|finding| finding.description().1 == "h264.activation_damaged")
    .unwrap()
    .description();
  assert!(
    message.ends_with("; sequence parameter sets read: 0; picture parameter sets read: 2, 300"),
    "{message}"
  );
}

#[test]
fn the_damage_names_the_same_identifiers_whichever_holds_the_sets() {
  // The review of revision 262: 32 picture parameter sets of identifier 0 kept, then nine beyond 255, of which eight
  // have a place, the first read, wherever the record's sets end.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let far = (256..=264).rev().map(|identifier| picture(identifier, 0));
  let sets: Vec<Vec<u8>> = std::iter::repeat_n(picture(0, 0), 32).chain(far).collect();
  let sets: Vec<&[u8]> = sets.iter().map(Vec::as_slice).collect();
  let first = slice(70);
  for held in [0, 1, 5, 31, 32, 36] {
    let (recorded, own) = sets.split_at(held);
    let record = record(100, 0, 40, (&[&set], recorded), &[]);
    let sample = prefixed(4, &[own, &[&first]].concat());
    let (state, mapped) = joined(Binding::SamplesToo, &record, Some(&sample));
    assert_eq!(state, Assembled::Malformed, "{held}");
    let messages: Vec<_> = mapped.findings.iter().map(|finding| finding.description().2).collect();
    let names = "picture parameter sets read: 0, 257, 258, 259, 260, 261, 262, 263, 264, others beyond 255";
    assert!(
      messages.iter().any(|message| message.ends_with(names)),
      "{held}: {messages:?}"
    );
  }
}

#[test]
fn a_delimiter_whose_length_runs_past_the_sample_leaves_the_activation_however_its_bytes_come() {
  // The fuzz run of revision 223: the access unit's first SEI unit, read, then an access unit delimiter whose length
  // runs past the stream's end, which one call finds at the length and a delivery of a byte at a time only later.
  let mut sample = prefixed(4, &[&user_data()]);
  sample.extend([0x00, 0x00, 0x10, 0x00, 0x09, 0x10]);
  let mut input = vec![2, 1, 0, 0, 0, 0];
  input.extend(&sample);
  assert_eq!(crate::fuzzing_entry_points::h264_codec(&input).outcome(), "malformed");
  let whole = offered(units(4), Framing::Stream, &sample, &[&sample], true);
  let singles: Vec<&[u8]> = sample.chunks(1).collect();
  let single = offered(units(4), Framing::Stream, &sample, &singles, true);
  assert_eq!(
    (whole.0, single.0),
    (Some(Assembled::Malformed), Some(Assembled::Malformed))
  );
  assert!(whole.1.activation.supplemental_read() && single.1.activation.supplemental_read());
  assert_eq!(whole.1, single.1);
}

#[test]
fn forbidden_values_of_the_units_read_give_warnings() {
  // The review of revision 224: slice_type 10, a P slice of an IDR picture, an IDR picture's nal_ref_idc of 0 and an
  // SEI NAL unit's other than 0, each read and kept as stated, in both representations (sections 7.4.1 and 7.4.3).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let mut referenced = message(0);
  // nal_ref_idc 3
  referenced[0] = 0x66;
  let cases = [
    (vec![coded_slice((1, 2), 10, 0)], "h264.slice_type"),
    (vec![coded_slice((5, 3), 0, 0)], "h264.slice_type"),
    (vec![coded_slice((5, 0), 7, 0)], "h264.reference_indication"),
    (vec![referenced, slice(0)], "h264.reference_indication"),
  ];
  let picture_unit = picture(0, 0);
  for (units_after, code) in &cases {
    let mut all: Vec<&[u8]> = vec![&set, &picture_unit];
    all.extend(units_after.iter().map(Vec::as_slice));
    for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(matches!(ending, Assembled::Parsed(_)), "{code} {ending:?}");
      assert_eq!(codes(&mapped), [*code]);
    }
  }
  // A P slice of a picture that is not IDR, whose nal_ref_idc may be 0, and an SEI NAL unit's nal_ref_idc of 0.
  let (_, mapped) = packet(
    units(4),
    &prefixed(4, &[&set, &picture(0, 0), &message(0), &coded_slice((1, 0), 5, 0)]),
  );
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn the_reference_indication_of_every_header_examined_is_judged() {
  // The review of revision 225: a second SEI NAL unit, passed over, of header 0x66, and an access unit delimiter of
  // header 0x69 give the warning as the units that the walk reads do, in both representations (section 7.4.1).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let mut second = user_data();
  second[0] = 0x66;
  let mut referenced_delimiter = delimiter();
  referenced_delimiter[0] = 0x69;
  let (buffering, named, first_slice) = (message(0), picture(0, 0), slice(0));
  let streams: [[&[u8]; 5]; 2] = [
    [&set, &named, &buffering, &second, &first_slice],
    [&referenced_delimiter, &set, &named, &buffering, &first_slice],
  ];
  for all in &streams {
    for (format, bytes) in [(units(4), prefixed(4, all)), (Format::ByteStream, byte_stream(all))] {
      let (ending, mapped) = packet(format, &bytes);
      assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
      assert_eq!(codes(&mapped), ["h264.reference_indication"]);
    }
  }
}

#[test]
fn a_slice_type_read_from_the_stop_bit_gives_no_warning() {
  // The review of revision 225: 0xc0 holds first_mb_in_slice and then the stop bit, which would read as slice_type 0,
  // a P slice of an IDR picture; the slice, whose end the delimiter after it shows in a byte stream, is malformed, and
  // its fields, which never held, give no warning.
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let cut = unit(3, 5, &[0xc0]);
  let all: [&[u8]; 4] = [&set, &picture(0, 0), &cut, &delimiter()];
  for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
    let (ending, mapped) = packet(format, &bytes);
    assert_eq!(ending, Assembled::Malformed, "{format:?}");
    assert_eq!(codes(&mapped), Vec::<&str>::new(), "{format:?}");
  }
}
