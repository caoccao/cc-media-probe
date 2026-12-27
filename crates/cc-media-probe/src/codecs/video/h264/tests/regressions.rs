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

//! The cases of the review of revision 214: scaling lists that fill a set to its stop bit, the work of a byte stream
//! however its bytes come, a record's set of the wrong type found at its header, an extension passed over unexamined,
//! and the warnings of every set read, whatever the candidates; and those of the review of revision 215 that its
//! readers' rules and warnings answer: the byte sequences that a byte stream may not hold, a set whose bytes end
//! malformed after its fields, each warning once, and the warnings of the sets counted and not kept.

use super::super::{Binding, Format, H264Header};
use super::support::{
  Payload, baseline_picture, byte_stream, codes, colored_sequence, configuration, details, high_sequence, packet,
  picture_of, prefixed, record, sequence_of, unit, units, work,
};
use crate::Limits;
use crate::codecs::reading::{deliver, fixture};
use crate::codecs::video::parameter_sets::rbsp::Ending;
use crate::codecs::{Assembled, Framing};

#[test]
fn scaling_lists_that_fill_a_set_to_its_stop_bit_are_read() {
  let mut sequence = Payload::default();
  sequence
    .bits(8, 100)
    .bits(8, 0)
    .bits(8, 40)
    .unsigned(0)
    .unsigned(1)
    .unsigned(0)
    .unsigned(0);
  sequence.flag(false).flag(true);
  // Every list present, each ended at once by a `delta_scale` of −8, then the fewest bits of the rest.
  for _ in 0..8 {
    sequence.flag(true).signed(-8);
  }
  sequence
    .unsigned(0)
    .unsigned(2)
    .unsigned(0)
    .flag(false)
    .unsigned(0)
    .unsigned(0);
  sequence.flag(true).flag(true).flag(false).flag(false);
  let (fields, result) = sequence_of(&unit(1, 7, &sequence.trailed()), Ending::Whole);
  assert_eq!(result, Ok(()));
  assert_eq!(fields.sequence_scaling_list_present_flags, Some(0xff));
  let mut picture = baseline_picture(0, 0);
  picture.flag(false).flag(true);
  for _ in 0..6 {
    picture.flag(true).signed(-8);
  }
  picture.signed(0);
  let (fields, result) = picture_of(&unit(1, 8, &picture.trailed()), Ending::Whole, |_| Some(false));
  assert_eq!(result, Ok(()));
  assert_eq!(fields.picture_scaling_list_present_flags, Some(0x3f));
}

#[test]
fn a_byte_stream_costs_the_same_work_however_its_bytes_come() {
  let bytes = fixture("h264/byte-stream");
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  for framing in [Framing::Packet, Framing::Stream] {
    let whole = work(Format::ByteStream, framing, &bytes, &[&bytes]);
    assert_eq!(
      work(Format::ByteStream, framing, &bytes, &singles),
      whole,
      "{framing:?}"
    );
  }
}

#[test]
fn a_record_set_of_another_type_is_malformed_at_its_header() {
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let swapped = record(100, 0, 40, (&[&picture], &[&sequence]), &[]);
  // The header is the record's ninth byte: nine work units show the fault.
  let limits = Limits::new().with_work_units(9);
  let format = configuration(Binding::RecordOnly);
  for framing in [Framing::Packet, Framing::Stream] {
    assert_eq!(
      deliver::<H264Header>(format, framing, &swapped, &[&swapped], &limits),
      Assembled::Malformed
    );
  }
}

#[test]
fn an_extension_is_passed_over_unexamined_after_its_header() {
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let mut extended = vec![0xfd, 0xf8, 0xf8, 1, 0, 20, 0x6d];
  extended.extend([0x55; 19]);
  let without = record(100, 0, 40, (&[&sequence], &[&picture]), &[0xfd, 0xf8, 0xf8, 0]);
  let with = record(100, 0, 40, (&[&sequence], &[&picture]), &extended);
  let format = configuration(Binding::RecordOnly);
  for framing in [Framing::Packet, Framing::Stream] {
    // Its length and its header alone are examined.
    let extra = work(format, framing, &with, &[&with]).checked_sub(work(format, framing, &without, &[&without]));
    assert_eq!(extra, Some(3), "{framing:?}");
  }
  let (ending, _) = packet(format, &with);
  assert!(matches!(ending, Assembled::Parsed(_)));
}

/// A High profile sequence parameter set of level `level`, with the fewest bits of every field after it.
fn fewest_high(level: u64) -> Vec<u8> {
  let mut payload = Payload::default();
  payload
    .bits(8, 100)
    .bits(8, 0)
    .bits(8, level)
    .unsigned(0)
    .unsigned(1)
    .unsigned(0)
    .unsigned(0);
  payload
    .flag(false)
    .flag(false)
    .unsigned(0)
    .unsigned(2)
    .unsigned(0)
    .flag(false)
    .unsigned(0)
    .unsigned(0);
  payload.flag(true).flag(true).flag(false).flag(false);
  unit(3, 7, &payload.trailed())
}

#[test]
fn every_set_read_is_checked_for_forbidden_values_whatever_the_candidates() {
  // Level 99 names no level of the High profile.
  let sequence = fewest_high(99);
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  // A binding whose samples may hold sets gives no field, and the record's set still warns, as does the record's own
  // level, which it declares.
  let bytes = record(100, 0, 99, (&[&sequence], &[&picture]), &[]);
  let (_, mapped) = packet(configuration(Binding::SamplesToo), &bytes);
  assert_eq!(
    codes(&mapped),
    ["h264_configuration.level", "h264.level", "h264.candidates_missing"]
  );
  // A picture parameter set malformed after the set leaves the set's warning.
  let broken = unit(3, 8, &[0x80]);
  let bytes = record(100, 0, 99, (&[&sequence], &[&broken]), &[]);
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264_configuration.level", "h264.level"]);
}

/// A sequence and a picture parameter set and the first slice of an IDR picture.
fn sets_and_slice() -> [Vec<u8>; 3] {
  [
    unit(3, 7, &high_sequence(0).trailed()),
    unit(3, 8, &baseline_picture(0, 0).trailed()),
    unit(3, 5, &[0x88, 0x84, 0x00]),
  ]
}

#[test]
fn a_byte_stream_refuses_bytes_after_a_unit_end_and_an_escape_before_a_byte_above_3() {
  let [sequence, picture, slice] = sets_and_slice();
  let delimiter = unit(0, 9, &[0x10]);
  let rest = byte_stream(&[&sequence, &picture, &slice]);
  // 0x000000 ends a unit, after which only zero bytes come before the next start code, whatever the unit.
  for first in [&delimiter, &sequence] {
    let mut bytes = byte_stream(&[first]);
    bytes.extend([0, 0, 0, 0x05]);
    bytes.extend(&rest);
    assert_eq!(packet(Format::ByteStream, &bytes).0, Assembled::Malformed);
  }
  // A unit passed over may hold 0x00000301, and not 0x00000304.
  for (last, expected) in [(0x01, true), (0x04, false)] {
    let information = [0x06, 0x05, 0x00, 0x00, 0x03, last, 0x80];
    let bytes = byte_stream(&[&information, &sequence, &picture, &slice]);
    let (ending, _) = packet(Format::ByteStream, &bytes);
    assert_eq!(matches!(ending, Assembled::Parsed(_)), expected, "{last}");
    assert_eq!(ending == Assembled::Malformed, !expected, "{last}");
  }
}

#[test]
fn a_set_whose_bytes_end_malformed_keeps_its_fields_and_warnings() {
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  for after in [&[0x00][..], &[0x00, 0x00, 0x02]] {
    let mut sequence = fewest_high(99);
    sequence.extend(after);
    let bytes = record(100, 0, 99, (&[&sequence], &[&picture]), &[]);
    let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
    assert_eq!(ending, Assembled::Malformed, "{after:02x?}");
    let set = &details(&mapped).sequence_parameter_sets()[0];
    assert_eq!(set.profile_indication(), Some(100));
    assert_eq!(set.level_indication(), Some(99));
    assert_eq!(codes(&mapped), ["h264_configuration.level", "h264.level"]);
  }
  // In a byte stream, 0x000002 after a set leaves it malformed after its fields.
  let mut bytes = byte_stream(&[&fewest_high(99)]);
  bytes.extend([0, 0, 2]);
  let (ending, mapped) = packet(Format::ByteStream, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(
    details(&mapped).sequence_parameter_sets()[0].level_indication(),
    Some(99)
  );
  assert_eq!(codes(&mapped), ["h264.level"]);
}

#[test]
fn a_reserved_color_of_the_sole_candidate_warns_once() {
  // colour_primaries 3 is reserved (ITU-T H.273, Table 2).
  let sequence = unit(3, 7, &colored_sequence(0, 3).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let bytes = record(100, 0, 40, (&[&sequence, &sequence], &[&picture]), &[]);
  let (ending, mapped) = packet(configuration(Binding::RecordOnly), &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert!(mapped.video.coded_size.is_some());
  assert_eq!(codes(&mapped), ["color.reserved_code_point"]);
}

#[test]
fn the_sets_counted_and_not_kept_keep_their_warnings() {
  let [sequence, picture, slice] = sets_and_slice();
  let level = fewest_high(99);
  let unreferenced = unit(0, 8, &baseline_picture(1, 0).trailed());
  let mut parts: Vec<&[u8]> = vec![&sequence; 32];
  parts.push(&level);
  parts.extend(vec![&picture[..]; 32]);
  parts.extend([&unreferenced[..], &slice[..]]);
  let (ending, mapped) = packet(units(4), &prefixed(4, &parts));
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(
    codes(&mapped),
    [
      "h264.reference_indication",
      "h264.level",
      "h264.omitted_parameter_sets",
      "h264.candidates_missing"
    ]
  );
}
