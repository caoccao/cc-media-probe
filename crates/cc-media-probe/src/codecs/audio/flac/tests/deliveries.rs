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

//! The FLAC codec header through the header assembler under limits that hold it tightly, in every delivery: a
//! stream's totals count from the bytes that a call finishes, a call is due at each streaminfo field's end, so every
//! delivery keeps the same fields, and a stream passes over the bodies that the header does not need, as the review
//! of plan Phase 4, task 1, asked.

use super::support::{PACKETS, STREAM, ample, assembled, block, comment, limit_of, room, streaminfo, whole_packet};
use crate::Limit;
use crate::codecs::{Assembled, Outcome};

#[test]
fn a_stream_whose_room_holds_the_streaminfo_alone_goes_on_after_it() {
  // Once the streaminfo is finished, the next block needs only its own bytes, which the room holds.
  let mut bytes = streaminfo(false);
  bytes.extend(block(1, true, &[0; 8]));
  let Outcome::Parsed(whole) = whole_packet(PACKETS, &bytes).outcome else {
    panic!()
  };
  for piece in [1, 7, 38, 50] {
    let (ending, _) = assembled(&room(38), STREAM, &[&bytes], piece);
    assert_eq!(ending, Some(Assembled::Parsed(whole)), "{piece}");
  }
}

#[test]
fn every_delivery_keeps_the_same_streaminfo_fields_where_the_room_cuts_the_block() {
  let bytes = streaminfo(true);
  for held in 1..38 {
    for input in [PACKETS, STREAM] {
      let (_, at_once) = assembled(&room(held), input, &[&bytes], held);
      for piece in 1..held {
        let (ending, established) = assembled(&room(held), input, &[&bytes], piece);
        let limit = ending.as_ref().and_then(limit_of);
        assert_eq!(limit, Some(Limit::HeaderBytesPerStream), "{held} {piece} {input:?}");
        assert_eq!(established, at_once, "{held} {piece} {input:?}");
      }
    }
  }
  // Room for 18 bytes keeps the fields through the bits per sample, the sample rate among them, one byte at a time.
  let (_, established) = assembled(&room(18), STREAM, &[&bytes], 1);
  assert_eq!(established.values.sample_rate, Some(44_100));
  assert_eq!(established.values.bits_per_sample_minus_one, Some(15));
  assert_eq!(established.values.total_interchannel_samples, None);
}

#[test]
fn a_stream_passes_over_a_body_larger_than_its_room_and_reads_the_comment_after_it() {
  let mut bytes = streaminfo(false);
  bytes.extend(block(1, false, &[0; 180]));
  bytes.extend(comment(true, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]));
  let Outcome::Parsed(whole) = whole_packet(PACKETS, &bytes).outcome else {
    panic!()
  };
  assert_eq!(whole.values.channel_mask, Some(3));
  for piece in [1, 7, 64, 100] {
    let (ending, _) = assembled(&room(100), STREAM, &[&bytes], piece);
    assert_eq!(ending, Some(Assembled::Parsed(whole)), "{piece}");
  }
  // A packet is offered again from its start, so it holds what it passes over, and the same room ends it with the
  // limit named, keeping the streaminfo.
  let (ending, established) = assembled(&room(100), PACKETS, &[&bytes], 64);
  assert_eq!(ending.as_ref().and_then(limit_of), Some(Limit::HeaderBytesPerStream));
  assert_eq!(established.values.sample_rate, Some(44_100));
  // A stream that ends inside the body keeps its fields and the bytes still to pass over.
  let (ending, established) = assembled(&ample(), STREAM, &[&bytes[..38 + 4 + 90]], 16);
  assert!(
    matches!(ending, Some(Assembled::Ended { fields: true, .. })),
    "{ending:?}"
  );
  assert_eq!(established.passing, 90);
}

#[test]
fn bytes_passed_over_cost_no_work_and_leave_the_units_to_the_bytes_after_them() {
  // A stream of 54 bytes, the streaminfo, a padding block of 8 bytes and an empty last block, examines 46 bytes.
  let mut bytes = streaminfo(false);
  bytes.extend(block(1, false, &[0; 8]));
  bytes.extend(block(1, true, &[]));
  let whole = whole_packet(PACKETS, &bytes);
  assert_eq!(whole.examined, 46);
  let Outcome::Parsed(header) = whole.outcome else {
    panic!()
  };
  for piece in [46, 50, 54] {
    let (ending, _) = assembled(&ample().with_work_units(46), STREAM, &[&bytes], piece);
    assert_eq!(ending, Some(Assembled::Parsed(header)), "{piece}");
  }
  // One unit fewer ends with the work units named.
  let (ending, _) = assembled(&ample().with_work_units(45), STREAM, &[&bytes], 54);
  assert_eq!(ending.as_ref().and_then(limit_of), Some(Limit::WorkUnits));
}
