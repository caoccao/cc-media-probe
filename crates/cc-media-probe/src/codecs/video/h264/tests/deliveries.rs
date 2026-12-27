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

//! The cases of the review of revision 236: a byte stream's sequence parameter set held after the buffering-period
//! message is judged only in a call that the work allowance cut, so that the walk ends alike however the bytes come, a
//! byte at a time among them, without reading the set again at each wait; a set of the message's identifier that the
//! storage cannot keep is compared with the activated set as the walk reads it; and a limit within the first set after
//! a message that named a set before any shows the damage that the end of the data there shows (section 7.4.1.2.1;
//! plan section 7.4, "Malformed" and "Bound on repeated work"; the maintainer's choice at that review). The review of
//! revision 240 adds that a call that the work units cut to the bytes that the last call was given keeps what the
//! bytes held let it establish, so that a warning stands however the bytes came.

use super::super::{Format, H264Header};
use super::boundaries::limited;
use super::builders::{coded_slice, decoder_sequence, message, plain_sequence, sequence_unit, slice};
use super::exact::noted;
use super::support::{
  Payload, baseline_picture, byte_stream, codes, delivered, offered, packet, prefixed, unit, units,
};
use crate::Limits;
use crate::codecs::reading::MapHeader;
use crate::codecs::{Assembled, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;

/// A picture parameter set NAL unit 0 that names sequence parameter set 0.
fn picture() -> Vec<u8> {
  unit(3, 8, &baseline_picture(0, 0).trailed())
}

/// The payload of a Main profile sequence parameter set `identifier` of 120 by 68 macroblocks whose picture order
/// count cycle holds `frames` offsets of 0, a bit each, so that the set is as long as they are many (section
/// 7.3.2.1.1).
pub(super) fn long_sequence(identifier: u32, frames: u32) -> Payload {
  let mut payload = Payload::default();
  payload.bits(8, 77).bits(8, 0).bits(8, 40).unsigned(identifier);
  // log2_max_frame_num_minus4, pic_order_cnt_type 1, delta_pic_order_always_zero_flag, offset_for_non_ref_pic,
  // offset_for_top_to_bottom_field and num_ref_frames_in_pic_order_cnt_cycle, then each offset_for_ref_frame
  payload
    .unsigned(0)
    .unsigned(1)
    .flag(false)
    .signed(0)
    .signed(0)
    .unsigned(frames);
  for _ in 0..frames {
    payload.signed(0);
  }
  // max_num_ref_frames, gaps_in_frame_num_value_allowed_flag, the size, frame_mbs_only_flag,
  // direct_8x8_inference_flag, then no cropping and no VUI
  payload
    .unsigned(4)
    .flag(false)
    .unsigned(119)
    .unsigned(67)
    .flag(true)
    .flag(true);
  payload.flag(false).flag(false);
  payload
}

/// The ending and the fields of `bytes`, a byte stream offered whole as a stream, after asserting that every other
/// delivery of it ends alike with the same fields, in both framings: split in two at each place of `splits`, and a byte
/// at a time.
fn alike(bytes: &[u8], splits: &[usize]) -> (Option<Assembled<H264Header, ()>>, H264Header) {
  let mut whole = None;
  for framing in [Framing::Packet, Framing::Stream] {
    let (ending, header, _) = offered(Format::ByteStream, framing, bytes, &[bytes], true);
    let mut deliveries: Vec<Vec<&[u8]>> = splits
      .iter()
      .map(|&split| {
        let (first, second) = bytes.split_at(split);
        vec![first, second]
      })
      .collect();
    deliveries.push(bytes.chunks(1).collect());
    for pieces in &deliveries {
      let (delivered, fields, _) = offered(Format::ByteStream, framing, bytes, pieces, true);
      assert!(
        delivered == ending && fields == header,
        "{framing:?} {} pieces from {}: {delivered:?}",
        pieces.len(),
        pieces[0].len()
      );
    }
    whole = Some((ending, header));
  }
  whole.unwrap()
}

#[test]
fn a_changed_set_after_the_message_ends_the_walk_alike_however_the_bytes_come() {
  // Set 0, 120 macroblocks wide, whose HRD parameters the message's delay fields fit, picture parameter set 0, a
  // message that activates set 0, then a set 0 of another RBSP, 100 macroblocks wide, and a slice: the stream is
  // malformed and damaged, the second set kept whole with its height, wherever a delivery splits it and a byte at a
  // time, in both framings, where judging the set at each wait kept a split after its 50th byte without its height.
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let replacement = sequence_unit(3, &plain_sequence(0, 100, 40, 100));
  let bytes = byte_stream(&[&set, &picture(), &message(0), &replacement, &slice(0)]);
  let splits: Vec<usize> = (1..bytes.len()).collect();
  let (ending, header) = alike(&bytes, &splits);
  assert_eq!(ending, Some(Assembled::Malformed));
  let replaced = header.sets.sequences()[1];
  assert_eq!(
    (
      replaced.picture_width_in_macroblocks_minus_one,
      replaced.picture_height_in_map_units_minus_one
    ),
    (Some(99), Some(67))
  );
  let (_, mapped) = packet(Format::ByteStream, &bytes);
  assert_eq!(codes(&mapped), ["h264.activation_damaged"]);
}

#[test]
fn a_changed_set_that_the_pool_cannot_keep_shows_its_change_as_its_bytes_are_read() {
  // Set 0, the message that activates it, then a set 0 of another RBSP whose 70,000 offsets of the picture order
  // count cycle make its RBSP longer than what the pool of 8 KiB has left, which counts the set without keeping it:
  // the walk compares it with the activated set as it reads it, so that the stream is malformed and damaged however
  // the bytes come, a byte at a time among them, as it is where a work limit within the set shows the change, where
  // the set that could not be compared hid it (section 7.4.1.2.1; the maintainer's choice at the review of revision
  // 236).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let replacement = sequence_unit(3, &long_sequence(0, 70_000));
  let head = byte_stream(&[&set, &picture(), &message(0)]).len();
  let bytes = byte_stream(&[&set, &picture(), &message(0), &replacement, &slice(0)]);
  let last = bytes.len().checked_sub(1).unwrap();
  let splits = [
    1,
    head,
    head.checked_add(8).unwrap(),
    head.checked_add(4_000).unwrap(),
    last,
  ];
  let (ending, header) = alike(&bytes, &splits);
  assert_eq!(ending, Some(Assembled::Malformed));
  assert_eq!((header.sets.sequence_count, header.sets.omitted_sequences), (1, 1));
  let (_, mapped) = packet(Format::ByteStream, &bytes);
  assert!(
    codes(&mapped).contains(&"h264.activation_damaged"),
    "{:?}",
    codes(&mapped)
  );
  let shown = (head..bytes.len())
    .find(|&received| packet(Format::ByteStream, &bytes[..received]).0 == Assembled::Malformed)
    .unwrap();
  let end = byte_stream(&[&set, &picture(), &message(0), &replacement]).len();
  for framing in [Framing::Packet, Framing::Stream] {
    for work in [shown, head.checked_add(4_000).unwrap(), end.checked_sub(1).unwrap()] {
      let (ending, limited_mapping) = limited(framing, &bytes, work);
      assert_eq!(
        (ending, noted(&limited_mapping)),
        (Assembled::Malformed, Some(0)),
        "{framing:?} {work}"
      );
      assert!(
        codes(&limited_mapping).contains(&"h264.activation_damaged"),
        "{framing:?} {work}"
      );
    }
  }
}

#[test]
fn a_limit_within_the_first_set_after_a_message_that_named_none_shows_the_damage_that_the_end_shows() {
  // A message that names set 1 before any set, then set 0, picture parameter set 0 and a slice: the stream, read from
  // its start, holds its own sets, none of them before the message, so that wherever the end of the data within set 0
  // shows the stream malformed and damaged, a work limit there shows it so too, in both framings, where the first set
  // after the message was not judged at a limit (section 7.4.1.2.1).
  let set = sequence_unit(3, &plain_sequence(0, 100, 40, 120));
  let bytes = byte_stream(&[&message(1), &set, &picture(), &slice(0)]);
  let start = byte_stream(&[&message(1)]).len();
  let end = byte_stream(&[&message(1), &set]).len();
  let mut shown = 0_usize;
  for received in start..=end {
    let (ending, mapped) = packet(Format::ByteStream, &bytes[..received]);
    if ending != Assembled::Malformed {
      continue;
    }
    shown = shown.checked_add(1).unwrap();
    assert!(codes(&mapped).contains(&"h264.activation_damaged"), "{received}");
    for framing in [Framing::Packet, Framing::Stream] {
      let (limit, limited_mapping) = limited(framing, &bytes, received);
      assert_eq!(
        (limit, noted(&limited_mapping)),
        (Assembled::Malformed, Some(1)),
        "{framing:?} {received}"
      );
      assert_eq!(codes(&limited_mapping), codes(&mapped), "{framing:?} {received}");
    }
  }
  assert!(shown > 0);
}

#[test]
fn a_header_shows_the_same_under_every_work_limit_however_its_bytes_come() {
  // A set 0, its picture parameter set, a message and an IDR slice of nal_ref_idc 0, which section 7.4.1 forbids, as a
  // sample and as a byte stream, whole or cut 3 bytes short, under every work limit: whole, a byte at a time and in two
  // halves, each ends alike, with the same warnings, message and work, in both framings, where a call that the work
  // units cut to the bytes of the last call dropped the warning that the slice's end, which the bytes held showed, gave
  // it (plan section 7.4, "Bound on repeated work"; the review of revision 240).
  let set = sequence_unit(3, &decoder_sequence(0, 1, 24));
  let named = unit(3, 8, &baseline_picture(0, 0).trailed());
  let all: [&[u8]; 4] = [&set, &named, &message(0), &coded_slice((5, 0), 7, 0)];
  let reason = Reason::of_kind(ReasonKind::TruncatedInput);
  for (format, bytes) in [(units(4), prefixed(4, &all)), (Format::ByteStream, byte_stream(&all))] {
    for framing in [Framing::Packet, Framing::Stream] {
      for (ended, received) in [(true, bytes.len()), (false, bytes.len().checked_sub(3).unwrap())] {
        let input = &bytes[..received];
        let half = input.len().checked_div(2).unwrap();
        let singles = input.chunks(1).collect::<Vec<_>>();
        for work in 0..=u64::try_from(bytes.len()).unwrap() {
          let limits = Limits::new().with_work_units(work);
          let seen = [vec![input], singles.clone(), vec![&input[..half], &input[half..]]].map(|pieces| {
            let offered = (format, framing);
            let (ending, header, used, exhausted) = delivered(offered, (&bytes, &pieces), ended, &limits, &reason);
            let ending = ending.unwrap();
            let mapped = header
              .build(&ending, input, &mut Budget::new(&Limits::new()), 0)
              .unwrap();
            (ending, codes(&mapped), noted(&mapped), used, exhausted)
          });
          assert_eq!(seen[0], seen[1], "{format:?} {framing:?} {ended} {work}");
          assert_eq!(seen[0], seen[2], "{format:?} {framing:?} {ended} {work}");
        }
      }
    }
  }
}
