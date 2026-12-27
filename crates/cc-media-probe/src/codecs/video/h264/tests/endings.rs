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

//! The cases of the review of revision 216: a packet whose end cut a set leaves the next packet its own walk, record
//! entries shorter than their units or held behind a limit, a record too short for version 1, an escape before a byte
//! above 0x03 within a held set, the end of the data before the first slice, the warnings of the fields read before a
//! cut, and the slices passed over written only where any was.

use super::super::{Binding, Format, H264Header};
use super::support::{
  Payload, baseline_picture, byte_stream, codes, configuration, details, high_sequence, offered, packet, record,
  reserved, unit,
};
use crate::Limits;
use crate::codecs::reading::{Fields, MapHeader, Parser, assemble, deliver, unstated};
use crate::codecs::{Assembled, Assembler, Context, Framing, HeaderParser, Outcome};
use crate::completeness::{Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory};

/// The ending of two packets of a byte stream, the first offered in `pieces` and the second whole, then the input's
/// end, with the fields that the assembler established.
fn two_packets(pieces: &[&[u8]], second: &[u8]) -> (Option<Assembled<H264Header, ()>>, H264Header) {
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = Assembler::<Parser<H264Header>>::new((Framing::Packet, Format::ByteStream));
  assert!(assembler.start_packet(&mut budget, Some(pieces.concat().len())));
  for (index, piece) in pieces.iter().enumerate() {
    let last = index.checked_add(1).unwrap() == pieces.len();
    if !assembler.offer(&mut budget, &mut NoOptionalMemory, piece, last) {
      break;
    }
  }
  assert!(assembler.start_packet(&mut budget, Some(second.len())));
  assembler.offer(&mut budget, &mut NoOptionalMemory, second, true);
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (assembler.ending().cloned(), assembler.into_established())
}

#[test]
fn a_set_that_a_packet_end_cuts_leaves_the_next_packet_its_own_walk() {
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let slice = unit(3, 5, &[0x88, 0x84, 0x00]);
  let delimiter = unit(0, 9, &[0x10]);
  let mut first = byte_stream(&[&sequence]);
  first.truncate(first.len().checked_sub(6).unwrap());
  // The second packet's units lie elsewhere than the first's, which a place kept from the first would misread.
  let second = byte_stream(&[&delimiter, &sequence, &picture, &slice]);
  let singles: Vec<&[u8]> = first.chunks(1).collect();
  for pieces in [&[first.as_slice()][..], &singles] {
    let (ending, header) = two_packets(pieces, &second);
    assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
    assert_eq!((header.sets.sequence_count, header.sets.picture_count), (1, 1));
  }
}

#[test]
fn an_extension_shorter_than_its_unit_is_malformed_whatever_follows_it() {
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  // One sequence parameter set extension of its header alone, then bytes that the remainder would count.
  let after = [0xfd, 0xf8, 0xf8, 0x01, 0x00, 0x01, 0x6d, 0xaa, 0xbb];
  let bytes = record(100, 0, 40, (&[&sequence], &[&picture]), &after);
  let format = configuration(Binding::RecordOnly);
  for framing in [Framing::Packet, Framing::Stream] {
    let ending = deliver::<H264Header>(format, framing, &bytes, &[&bytes], &Limits::new());
    assert_eq!(ending, Assembled::Malformed, "{framing:?}");
  }
}

#[test]
fn a_length_that_shows_its_entry_malformed_does_not_wait_for_the_entries_after_it() {
  // 31 sequence parameter sets, the first of length 0; and one of 2 sets whose length cannot hold its unit, each under
  // a limit that holds the bytes given but not the fewest of the entries declared.
  let empty = [0x01, 0x64, 0x00, 0x28, 0xff, 0xff, 0x00, 0x00, 0x67];
  let short = [
    0x01, 0x64, 0x00, 0x28, 0xff, 0xe2, 0x00, 0x05, 0x67, 0x64, 0x00, 0x28, 0xac,
  ];
  let limits =
    Limits::new().with_header_bytes_per_stream(u64::try_from(H264Header::CHARGE.checked_add(16).unwrap()).unwrap());
  let format = configuration(Binding::RecordOnly);
  for bytes in [&empty[..], &short] {
    let streamed = deliver::<H264Header>(format, Framing::Stream, bytes, &[bytes], &limits);
    assert_eq!(streamed, Assembled::Malformed, "{bytes:02x?}");
    // A packet whose length comes with its last piece decides alike.
    let (ending, _) = unstated::<H264Header>(format, &[bytes], &limits);
    assert_eq!(ending, Some(Assembled::Malformed), "{bytes:02x?}");
  }
}

#[test]
fn a_record_too_short_for_version_1_is_malformed_at_its_version() {
  let format = configuration(Binding::RecordOnly);
  let limits = Limits::new().with_work_units(1);
  for bytes in [
    &[0x01, 0x64, 0x00, 0x28, 0xff][..],
    &[0x01, 0x64, 0x00, 0x28, 0xff, 0xe0],
  ] {
    let (ending, header) = assemble::<H264Header>(format, Framing::Packet, bytes, &[bytes], &limits);
    assert_eq!(ending, Assembled::Malformed, "{bytes:02x?}");
    assert_eq!(header.record.configuration_version, Some(1));
    assert_eq!(header.record.profile_indication, None);
  }
  // A stream, whose end its last call alone knows, waits for the seven bytes before any field after the version, so
  // that one byte at a time keeps what one call that sees the end keeps (the fuzz target's input of revision 217).
  let bytes = [0x01, 0xf5, 0x00, 0x7f, 0xff, 0xff];
  let format = configuration(Binding::SamplesToo);
  let input = (Framing::Stream, format);
  let whole = Parser::<H264Header>::parse(input, Context::default(), &bytes, H264Header::default(), true);
  assert_eq!(whole.outcome, Outcome::Malformed);
  assert_eq!(whole.established.record.profile_indication, None);
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  for pieces in [&[&bytes[..]][..], &singles] {
    let (ending, fields, _) = offered(format, Framing::Stream, &bytes, pieces, true);
    assert_eq!(ending, Some(Assembled::Malformed));
    assert_eq!(fields, whole.established);
  }
}

#[test]
fn an_escape_before_a_byte_above_3_spoils_a_held_set_at_once() {
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let mut bytes = byte_stream(&[&picture]);
  bytes.extend([0x00, 0x00, 0x03, 0x04, 0x10]);
  let input = (Framing::Stream, Format::ByteStream);
  let start = reserved(Format::ByteStream);
  let result = Parser::<H264Header>::parse(input, Context::default(), &bytes, start, false);
  assert_eq!(result.outcome, Outcome::Malformed);
  assert_eq!(result.established.sets.picture_count, 1);
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, &bytes, &singles, false);
  assert_eq!(ending, Some(Assembled::Malformed));
  assert_eq!(header, result.established);
}

#[test]
fn the_end_before_the_first_slice_keeps_the_sets_read_and_the_slices_counted() {
  let slice = unit(1, 1, &[0x9a, 0x00, 0x80]);
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let delimiter = unit(0, 9, &[0x10]);
  let bytes = byte_stream(&[&slice, &sequence]);
  let mut started = bytes.clone();
  started.extend([0, 0, 0, 1]);
  let after = byte_stream(&[&slice, &sequence, &delimiter]);
  for stream in [&bytes, &started, &after] {
    let singles: Vec<&[u8]> = stream.chunks(1).collect();
    for pieces in [&[stream.as_slice()][..], &singles] {
      let (ending, header) =
        assemble::<H264Header>(Format::ByteStream, Framing::Stream, stream, pieces, &Limits::new());
      assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
      assert_eq!((header.sets.sequence_count, header.slices), (1, 1));
    }
  }
  // A packet, whose first slice before any set holds no header, keeps its sets alike, and the slices only where any
  // was passed over.
  let sets = byte_stream(&[&delimiter, &sequence]);
  let (ending, mapped) = packet(Format::ByteStream, &sets);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  assert_eq!(details(&mapped).sequence_parameter_sets().len(), 1);
  assert_eq!(details(&mapped).slices_passed_over(), None);
  let whole = byte_stream(&[&sequence, &unit(3, 8, &baseline_picture(0, 0).trailed()), &slice]);
  let (ending, mapped) = packet(Format::ByteStream, &whole);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(details(&mapped).slices_passed_over(), None);
  assert_eq!(details(&mapped).omitted_sequence_parameter_sets(), Some(0));
}

/// The start of a High profile sequence parameter set of 1920 by 1080 frames, through `direct_8x8_inference_flag`.
fn frames() -> Payload {
  let mut payload = Payload::default();
  payload.bits(8, 100).bits(8, 0).bits(8, 40).unsigned(0);
  payload.unsigned(1).unsigned(0).unsigned(0).flag(false).flag(false);
  payload.unsigned(0).unsigned(0).unsigned(2);
  payload
    .unsigned(4)
    .flag(false)
    .unsigned(119)
    .unsigned(67)
    .flag(true)
    .flag(true);
  payload
}

/// The codes of the findings of a byte stream that ends within the sequence parameter set `set`, a unit that its
/// last `cut` bytes leave.
fn cut_codes(set: &Payload, cut: usize) -> Vec<&'static str> {
  let mut sequence = unit(3, 7, &set.bare());
  sequence.truncate(sequence.len().checked_sub(cut).unwrap());
  let bytes = byte_stream(&[&sequence]);
  let (ending, header) = assemble::<H264Header>(Format::ByteStream, Framing::Stream, &bytes, &[&bytes], &Limits::new());
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  let mapped = header
    .mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  codes(&mapped)
}

#[test]
fn a_value_read_warns_though_the_set_ends_before_the_fields_after_it() {
  // bit_depth_luma_minus8 8, before bit_depth_chroma_minus8
  let mut depth = Payload::default();
  depth
    .bits(8, 100)
    .bits(8, 0)
    .bits(8, 40)
    .unsigned(0)
    .unsigned(1)
    .unsigned(8);
  assert_eq!(cut_codes(&depth, 0), ["h264.bit_depth"]);
  // frame_crop_left_offset 1000, past the 1920 samples of the width, before the other offsets
  let mut cropping = frames();
  cropping.flag(true).unsigned(1000);
  assert_eq!(cut_codes(&cropping, 0), ["h264.cropping"]);
  // colour_primaries 3, reserved, before transfer_characteristics
  let mut color = frames();
  color.flag(false).flag(true).flag(false).flag(false);
  color.flag(true).bits(3, 5).flag(false).flag(true).bits(8, 3);
  assert_eq!(cut_codes(&color, 0), ["color.reserved_code_point"]);
  // num_units_in_tick 0, then a time_scale that the end cuts
  let mut timing = frames();
  timing
    .flag(false)
    .flag(true)
    .flag(false)
    .flag(false)
    .flag(false)
    .flag(false);
  timing.flag(true).bits(32, 0).bits(32, u64::from(u32::MAX));
  assert_eq!(cut_codes(&timing, 3), ["h264.timing"]);
}
