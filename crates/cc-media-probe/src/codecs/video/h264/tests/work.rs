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

//! The cases of the review of revision 215 that bound the reader's work and its endings: a byte stream's held set
//! outside the allowance, a slice passed over that the details keep, an extension cut whatever the deliveries, counts
//! that the record's end cannot hold, and the header byte that a wait keeps charged.

use super::super::{Binding, Format, H264Header};
use super::support::{
  baseline_picture, byte_stream, configuration, details, high_sequence, offered, prefixed, record, unit, units, work,
};
use crate::Limits;
use crate::codecs::reading::{MapHeader, Parser, assemble, deliver, fits_status, fixture};
use crate::codecs::{Assembled, Context, Framing, HeaderParser, Outcome};
use crate::input::Budget;

#[test]
fn a_byte_stream_read_a_byte_at_a_time_needs_the_work_of_one_call() {
  let bytes = fixture("h264/byte-stream");
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  for framing in [Framing::Packet, Framing::Stream] {
    let cost = work(Format::ByteStream, framing, &bytes, &[&bytes]);
    let limits = Limits::new().with_work_units(cost);
    let whole = deliver::<H264Header>(Format::ByteStream, framing, &bytes, &[&bytes], &limits);
    assert!(matches!(whole, Assembled::Parsed(_)), "{framing:?}");
    assert_eq!(
      deliver::<H264Header>(Format::ByteStream, framing, &bytes, &singles, &limits),
      whole,
      "{framing:?}"
    );
  }
}

#[test]
fn a_slice_passed_over_counts_as_a_field_when_the_work_runs_out() {
  let slice = unit(1, 1, &[0x9a, 0x00, 0x80]);
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let bytes = byte_stream(&[&slice, &sequence]);
  // The work reaches past the slice into the set, which it does not end.
  let limits = Limits::new().with_work_units(12);
  let (ending, header) = assemble::<H264Header>(Format::ByteStream, Framing::Stream, &bytes, &[&bytes], &limits);
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  let mapped = header
    .mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  assert_eq!(details(&mapped).slices_passed_over(), Some(1));
  assert!(fits_status(&mapped.details, &ending.status()));
}

#[test]
fn an_extension_that_the_end_cuts_ends_alike_however_its_bytes_come() {
  let bytes = [
    0x01, 0x64, 0x00, 0x28, 0xff, 0xe0, 0x00, 0xfd, 0xf8, 0xf8, 0x01, 0x00, 0x02, 0x6d,
  ];
  let format = configuration(Binding::RecordOnly);
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  for framing in [Framing::Packet, Framing::Stream] {
    // One call that sees the end, as the fuzz target makes, beside an assembler that a stream's end reaches only after
    // its last byte.
    let context = Context {
      packet_length: (framing == Framing::Packet).then_some(bytes.len()),
      last: false,
    };
    let whole = Parser::<H264Header>::parse((framing, format), context, &bytes, H264Header::default(), true);
    assert!(matches!(whole.outcome, Outcome::Malformed), "{framing:?}");
    for pieces in [&[&bytes[..]][..], &singles] {
      let (ending, fields, _) = offered(format, framing, &bytes, pieces, true);
      assert_eq!(ending, Some(Assembled::Malformed), "{framing:?}");
      assert_eq!(fields, whole.established, "{framing:?}");
    }
  }
}

#[test]
fn a_count_that_the_record_cannot_hold_is_malformed_where_it_is_read() {
  let format = configuration(Binding::RecordOnly);
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  // 31 sequence parameter sets in 10 bytes; 255 picture parameter sets after none; 200 extensions after the lists.
  let sequences = [0x01, 0x64, 0x00, 0x28, 0xff, 0xff, 0x00, 0x06, 0x67, 0x64];
  let pictures = record(66, 0, 30, (&[], &[]), &[]);
  let mut pictures = pictures[..6].to_vec();
  pictures.extend([0xff, 0x00, 0x04, 0x68]);
  let extensions = record(
    100,
    0,
    40,
    (&[&sequence], &[&picture]),
    &[0xfd, 0xf8, 0xf8, 0xc8, 0x00, 0x02],
  );
  for (bytes, read) in [(&sequences[..], 6), (&pictures, 7), (&extensions, extensions.len() - 2)] {
    // A packet's known length shows the fault with the work of the bytes through the count; a stream learns its end
    // only on a call that the work leaves whole (plan section 7.4, "Bound on repeated work").
    let limits = Limits::new().with_work_units(u64::try_from(read).unwrap());
    assert_eq!(
      deliver::<H264Header>(format, Framing::Packet, bytes, &[bytes], &limits),
      Assembled::Malformed,
      "{bytes:02x?}"
    );
    for framing in [Framing::Packet, Framing::Stream] {
      let pieces: Vec<&[u8]> = bytes.chunks(1).collect();
      assert_eq!(
        deliver::<H264Header>(format, framing, bytes, &pieces, &Limits::new()),
        Assembled::Malformed,
        "{bytes:02x?} {framing:?}"
      );
    }
  }
  // A stream whose second declared set the end leaves out reads neither set, however its bytes come.
  let mut short = record(100, 0, 40, (&[&sequence, &sequence], &[]), &[]);
  short.truncate(6 + 2 + sequence.len() + 3);
  let singles: Vec<&[u8]> = short.chunks(1).collect();
  let whole = assemble::<H264Header>(format, Framing::Stream, &short, &[&short], &Limits::new());
  assert_eq!(whole.0, Assembled::Malformed);
  assert_eq!(whole.1.record_sequences, 0);
  assert_eq!(
    assemble::<H264Header>(format, Framing::Stream, &short, &singles, &Limits::new()),
    whole
  );
}

#[test]
fn a_set_that_waits_for_its_bytes_keeps_its_header_byte_charged() {
  let sequence = unit(3, 7, &high_sequence(0).trailed());
  let bytes = record(100, 0, 40, (&[&sequence], &[]), &[]);
  // The record's six fixed bytes, the set's length and its header are examined before it waits for the rest.
  let format = configuration(Binding::RecordOnly);
  assert_eq!(offered(format, Framing::Packet, &bytes, &[&bytes[..12]], false).2, 9);
  let sample = prefixed(4, &[&sequence]);
  assert_eq!(offered(units(4), Framing::Packet, &sample, &[&sample[..8]], false).2, 5);
}
