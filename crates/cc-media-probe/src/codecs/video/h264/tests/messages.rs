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

//! The cases of the review of revision 227: a buffering-period or recovery-point message without payload bytes is
//! malformed at its size, an SEI NAL unit malformed at its first message's size keeps its header's warning where it
//! lies within the sample, however its bytes come, the reading of the unit takes the first message's fields from the
//! scan that read them, and a byte stream that began within a unit may lack the sets that its first slice names.

use super::super::links::MessageScan;
use super::super::message::{BufferingPeriod, Message, RecoveryPoint, count_bit};
use super::super::prefixed::first_message;
use super::super::{Format, H264Header};
use super::builders::{plain_sequence, sequence_unit, slice};
use super::support::{baseline_picture, byte_stream, codes, offered, packet, prefixed, unit, units};
use crate::Limits;
use crate::codecs::reading::{MapHeader, assemble, deliver};
use crate::codecs::video::parameter_sets::rbsp::{Ending, Halt};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

#[test]
fn a_buffering_period_or_recovery_point_without_payload_bytes_is_malformed_at_its_size() {
  // A payloadSize of 0 leaves a buffering-period message no bit for its seq_parameter_set_id, and a recovery-point
  // message none for its recovery_frame_cnt (sections D.1.2 and D.1.8): the seventh byte shows it in both framings,
  // without the eighth, and the sixth does not. A message of another type may be empty.
  for kind in [0x00, 0x06] {
    let sample = [0x00, 0x00, 0x00, 0x07, 0x06, kind, 0x00, 0x12, 0x34, 0x56, 0x80];
    for framing in [Framing::Packet, Framing::Stream] {
      for (work, malformed) in [(7, true), (6, false)] {
        let limits = Limits::new().with_work_units(work);
        let ending = deliver::<H264Header>(units(4), framing, &sample, &[&sample], &limits);
        assert_eq!(ending == Assembled::Malformed, malformed, "{kind} {framing:?} {work}");
      }
    }
  }
  let empty = unit(0, 6, &[0x01, 0x00, 0x80]);
  let sequence = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let (ending, mapped) = packet(units(4), &prefixed(4, &[&sequence, &picture, &empty, &slice(0)]));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), Vec::<&str>::new());
}

#[test]
fn an_sei_unit_malformed_at_its_first_message_size_keeps_its_header_warning() {
  // An SEI NAL unit of header 0x66, of nal_ref_idc 3, whose first message's payloadSize of 50 runs past its stated 7
  // bytes, lies within the sample: its header's warning stays beside the malformation, whatever the framing and the
  // deliveries (section 7.4.1). One whose length runs past the sample's end warns of nothing, as the walk's other
  // units do, since one call finds it at the length, before the header byte.
  let limits = Limits::new()
    .with_header_bytes_per_stream(u64::MAX)
    .with_work_units(u64::MAX);
  let within = [0x00, 0x00, 0x00, 0x07, 0x66, 0x00, 0x32, 0xc0, 0x80, 0x80, 0x80];
  let beyond = [0x00, 0x00, 0x00, 0x0b, 0x66, 0x00, 0x32, 0xc0, 0x80, 0x80, 0x80];
  for (sample, warned) in [(within, 1), (beyond, 0)] {
    let mut input = vec![2, 1, 0, 0, 0, 0];
    input.extend(sample);
    assert_eq!(crate::fuzzing_entry_points::h264_codec(&input).outcome(), "malformed");
    let singles: Vec<&[u8]> = sample.chunks(1).collect();
    for framing in [Framing::Packet, Framing::Stream] {
      let (ending, single) = assemble::<H264Header>(units(4), framing, &sample, &singles, &limits);
      let (_, whole) = assemble::<H264Header>(units(4), framing, &sample, &[&sample], &limits);
      assert_eq!(ending, Assembled::Malformed, "{framing:?}");
      assert_eq!(single, whole, "{framing:?}");
      assert_eq!(single.sets.warnings.findings().count(), warned, "{framing:?}");
    }
  }
  let (ending, mapped) = packet(units(4), &within);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["h264.reference_indication"]);
}

/// The first message of `payload`, scanned on from `scan`, judging no identifier.
fn read(payload: &[u8], ending: Ending, scan: MessageScan) -> Result<Message, Halt> {
  let mut scan = scan;
  first_message(payload, ending, &mut scan, |_, _| Ok(()))
}

#[test]
fn the_reading_takes_the_first_message_fields_from_the_scan_that_read_them() {
  // A sample's walk scanned payloadType 0, payloadSize 1 and the payload; the reading passes over their bytes, so that
  // a unit whose bytes there would say user data reads the scan's buffering-period message: the identifier 0 and the
  // seven bits after it, 0b1000000, its alignment bits.
  let payload = [0x05, 0x01, 0xc4, 0x80];
  let mut scan = MessageScan::default();
  for byte in [0x00, 0x01, 0xc0] {
    scan.read(byte).unwrap();
  }
  let period = BufferingPeriod {
    identifier: 0,
    room: 7,
    alignments: count_bit(0) | count_bit(7),
  };
  assert_eq!(
    read(&payload, Ending::Whole, scan),
    Ok(Message::BufferingPeriod(period))
  );
  // A byte stream's unit, which no scan read, is scanned by its reading: user data, then a recovery-point message.
  assert_eq!(
    read(&payload, Ending::Whole, MessageScan::default()),
    Ok(Message::Other)
  );
  assert_eq!(
    read(&[0x06, 0x01, 0xc4, 0x80], Ending::Whole, MessageScan::default()),
    Ok(Message::RecoveryPoint(RecoveryPoint {
      recovery_frame_count: Some(0),
      changing_slice_group_indication: Some(0),
    }))
  );
  // A unit that ends within the two fields is malformed, or, cut by the end of a stream, tells nothing; a payload cut
  // before its last bits tells its length alone, and one cut before the identifier nothing.
  assert_eq!(
    read(&[0xff], Ending::Whole, MessageScan::default()),
    Err(Halt::Malformed)
  );
  assert_eq!(read(&[0xff], Ending::Cut, MessageScan::default()), Err(Halt::Ended));
  let cut = BufferingPeriod {
    identifier: 0,
    room: 55,
    alignments: u8::MAX,
  };
  assert_eq!(
    read(&[0x00, 0x07, 0x80], Ending::Cut, MessageScan::default()),
    Ok(Message::BufferingPeriod(cut))
  );
  assert_eq!(
    read(&[0x00, 0x07, 0x00], Ending::Cut, MessageScan::default()),
    Err(Halt::Ended)
  );
}

#[test]
fn a_byte_stream_that_began_within_a_unit_may_lack_the_sets_that_its_first_slice_names() {
  // A stream that starts within a picture parameter set, after its start code and header, then repeats its sequence
  // parameter set before a slice that names the picture parameter set: the set may come before the stream's first byte,
  // so that the slice's link, which resolves to nothing, establishes nothing, and the stream is not damaged. The whole
  // stream parses with its primary set.
  let sequence = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let picture = unit(3, 8, &baseline_picture(0, 0).trailed());
  let whole = byte_stream(&[&picture, &sequence, &slice(0)]);
  let within = whole.get(5..).unwrap();
  for (bytes, expected) in [
    (whole.as_slice(), Vec::new()),
    (within, vec!["h264.candidates_missing"]),
  ] {
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for pieces in [vec![bytes], singles] {
      let (ending, header, _) = offered(Format::ByteStream, Framing::Stream, bytes, &pieces, true);
      let ending = ending.unwrap();
      assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
      let mut budget = Budget::new(&Limits::new());
      let mapped = header.build(&ending, bytes, &mut budget, 0).unwrap();
      assert_eq!(codes(&mapped), expected);
    }
  }
}
