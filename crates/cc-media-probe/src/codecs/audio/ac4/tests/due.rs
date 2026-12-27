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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.6 and E.10 to E.12: a field that makes more bits due than its
//! presentation's `pres_bytes`, or the box's known end for the header's count, holds with those already due is
//! malformed where it is read, whatever bytes follow and whatever the work allowed (plan section 7.4, as the reviews of
//! plan Phase 4, task 5, part 5c, asked of DTS's sizes).

use super::super::constants::CHARGE;
use super::support::{Group, Presentation, decided_at, details, dsi, offered, whole, wrap};
use crate::codecs::reading::{Fields, MapHeader, Writer};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;
use crate::{Limit, Limits};

#[test]
fn a_configuration_whose_fields_its_presentation_bytes_cannot_hold_is_malformed() {
  // `presentation_config_v1` 31 makes 47 bits due at least, which 3 bytes cannot hold: the configuration's byte, the
  // 15th, decides it.
  let body = Presentation::default().body();
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..3])]);
  decided_at(&bytes, 15, |header| header.summary.counts.presentations == 1);
  // A presentation of version 1 at the box's last two bytes is malformed at its version, the 13th, which makes the two
  // bytes of its fewest fields due after its `pres_bytes` (the review of plan Phase 4, task 5, part 5d).
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &[])]);
  decided_at(&bytes, 13, |header| {
    header.summary.counts.presentations == 1 && header.values.presentation_count == Some(1)
  });
}

#[test]
fn a_flag_or_a_count_that_makes_more_bits_due_than_the_bytes_hold_is_malformed() {
  // A presentation's 47 fewest bits fit 6 bytes, and a set `b_presentation_id` makes 5 more due, in its second byte.
  let presentation = Presentation {
    identifier: Some(3),
    ..Presentation::default()
  };
  let body = presentation.body();
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..6])]);
  decided_at(&bytes, 16, |_| true);
  // A group of 40 substreams of channels, of 27 bits each at least, in a presentation of 20 bytes: its count ends in
  // the 23rd byte.
  let mut group = Group::channels(0, 0x47);
  group.substreams = vec![group.substreams[0]; 40];
  let presentation = Presentation {
    groups: vec![group],
    ..Presentation::default()
  };
  let body = presentation.body();
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..20])]);
  decided_at(&bytes, 23, |_| true);
  // A name of 200 bytes in a presentation of 40, whose length ends in the 29th byte.
  let presentation = Presentation {
    alternative: Some((vec![b'a'; 200], Vec::new())),
    ..Presentation::default()
  };
  let body = presentation.body();
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..40])]);
  decided_at(&bytes, 29, |_| true);
}

#[test]
fn a_count_of_presentations_that_the_box_cannot_hold_is_malformed() {
  // 300 presentations of two bytes each at least, in a box of 27: `n_presentations` decides it with the third byte.
  let mut writer = Writer::default();
  writer
    .put(&[
      (3, 1),
      (7, 2),
      (1, 1),
      (4, 2),
      (9, 300),
      (1, 0),
      (2, 0),
      (32, 0),
      (32, 0),
    ])
    .align();
  let bytes = [writer.bytes(), Presentation::default().wrapped()].concat();
  let (ending, _) = whole(&bytes);
  assert_eq!(ending, Assembled::Malformed);
  for work in 3..=u64::try_from(bytes.len()).unwrap() {
    let (ending, _, established) = offered(Framing::Packet, &[&bytes], true, &Limits::new().with_work_units(work));
    assert_eq!(ending, Some(Assembled::Malformed), "{work}");
    assert!(!established.has_fields(), "{work}");
  }
  // A stream keeps the count, and the header's fields before it.
  let (ending, _, established) = offered(Framing::Stream, &[&bytes], false, &Limits::new());
  assert_eq!(ending, Some(Assembled::Malformed));
  assert_eq!(established.values.presentation_count, Some(300));
  assert_eq!(established.values.program_identifier_present, None);
  // TS 103 190-1's presentations, which state no size, run out of bytes: the box's end cuts the three bytes that each
  // takes at least.
  let mut writer = Writer::default();
  writer.put(&[
    (3, 0),
    (7, 0),
    (1, 1),
    (4, 2),
    (9, 1),
    (1, 1),
    (5, 0),
    (5, 0),
    (3, 0),
    (1, 0),
    (2, 0),
    (7, 0),
  ]);
  let (ending, _) = whole(&writer.bytes());
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
}

/// The ending and the fields of `bytes` as a stream that ends with them under `limits`, offered whole and one byte a
/// delivery.
fn streamed(
  bytes: &[u8],
  limits: &Limits,
) -> [(Option<Assembled<super::super::Ac4Header, ()>>, super::super::Ac4Header); 2] {
  let single = bytes.chunks(1).collect::<Vec<_>>();
  [&[bytes][..], &single].map(|pieces| {
    let (ending, _, established) = offered(Framing::Stream, pieces, false, limits);
    (ending, established)
  })
}

#[test]
fn a_stream_reads_no_presentation_before_its_end_could_judge_the_count() {
  // 300 presentations, the first of version 1 in no bytes, which is malformed at its `pres_bytes`: the stream's end
  // shows the count malformed first, so one-byte deliveries wait at the first presentation for its bytes and the heads
  // of the 299 after it rather than read it (the fuzz target `ac4_codec` found deliveries that kept a presentation
  // that the whole box did not).
  let mut writer = Writer::default();
  writer
    .put(&[
      (3, 1),
      (7, 2),
      (1, 1),
      (4, 2),
      (9, 300),
      (1, 0),
      (2, 0),
      (32, 0),
      (32, 0),
    ])
    .align();
  let bytes = [writer.bytes(), wrap(1, &[]), Presentation::default().wrapped()].concat();
  let [whole, single] = streamed(&bytes, &Limits::new());
  assert_eq!(whole.0, Some(Assembled::Malformed));
  assert_eq!(whole.1.summary.counts.presentations, 0);
  assert_eq!(single, whole);
}

#[test]
fn a_stream_waits_for_the_bytes_that_a_presentation_claims() {
  // Two presentations, the first a group of 40 substreams in 20 bytes, whose count is malformed in its 23rd byte, and
  // a box that ends a byte into the second's head: the end shows the first presentation's bytes and the second's head
  // past it, so one-byte deliveries wait for them rather than read the group.
  let mut group = Group::channels(0, 0x47);
  group.substreams = vec![group.substreams[0]; 40];
  let presentation = Presentation {
    groups: vec![group],
    ..Presentation::default()
  };
  let body = presentation.body();
  let bytes = dsi(
    2,
    1,
    2,
    (0, 0),
    &[wrap(1, &body[..20]), Presentation::default().wrapped()],
  );
  let bytes = &bytes[..35];
  let [whole, single] = streamed(bytes, &Limits::new());
  assert_eq!(whole.0, Some(Assembled::Malformed));
  assert_eq!(whole.1.summary.counts.groups, 0);
  assert_eq!(single, whole);
  // With the second head whole, the group's count decides in every delivery.
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..20]), wrap(1, &[])]);
  let [whole, single] = streamed(&bytes, &Limits::new());
  assert_eq!(whole.0, Some(Assembled::Malformed));
  assert_eq!(whole.1.summary.counts.groups, 1);
  assert_eq!(single, whole);
  // A per-stream limit that holds the bytes through that count hides it no more, however the bytes came (the review of
  // revision 253 of plan Phase 4, task 9); a smaller one ends the stream before the group, which it does not read.
  let mut found = false;
  for held in 1..=bytes.len() {
    let limits = Limits::new().with_header_bytes_per_stream(u64::try_from(CHARGE.checked_add(held).unwrap()).unwrap());
    let runs = streamed(&bytes, &limits);
    if runs[0].0 == Some(Assembled::Malformed) {
      assert_eq!(runs, [whole.clone(), single.clone()], "{held}");
      found = true;
      continue;
    }
    for (ending, established) in runs {
      assert!(
        matches!(&ending, Some(Assembled::Ended { reason, .. }) if reason.limit() == Some(&Limit::HeaderBytesPerStream)),
        "{held} {ending:?}"
      );
      assert_eq!(established.summary.counts.groups, 0, "{held}");
    }
    assert!(!found, "{held}");
  }
  assert!(found);
}

#[test]
fn a_presentation_head_makes_the_bytes_that_it_states_due() {
  // A version of 0 or 1 makes the two bytes of its fewest fields due after `pres_bytes`, which a `pres_bytes` of 1
  // contradicts at the 14th byte, though the box holds them; the size is not kept, as where the end shows it at the
  // version.
  for version in [0, 1] {
    let bytes = dsi(2, 1, 2, (0, 0), &[vec![version, 1, 0x30, 0]]);
    decided_at(&bytes, 14, |header| header.summary.counts.presentations == 1);
    let (ending, _, established) = offered(Framing::Stream, &[&bytes], false, &Limits::new());
    let ending = ending.unwrap();
    let mapped = established
      .mapped(&ending, &bytes, &mut Budget::new(&Limits::new()), 0)
      .unwrap();
    let [presentation] = details(&mapped).presentations() else {
      panic!()
    };
    assert_eq!((presentation.version(), presentation.size()), (Some(version), None));
  }
  // A later version is a skip area of any size.
  let (ending, _) = whole(&dsi(2, 1, 2, (0, 0), &[vec![2, 1, 0]]));
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  // `pres_bytes` 255 makes `add_pres_bytes` and 255 bytes due, which 2 bytes after it cannot hold: its byte, the
  // 14th, decides it, before the size is known.
  let bytes = dsi(2, 1, 2, (0, 0), &[vec![1, 255, 0, 1]]);
  decided_at(&bytes, 14, |header| header.summary.counts.presentations == 1);
  // `add_pres_bytes` 1 states 256 bytes, which 255 after it cannot hold: its second byte, the 16th, decides it.
  let fields = Presentation::default().body().len();
  let body = Presentation {
    skipped: 255_usize.checked_sub(fields).unwrap(),
    ..Presentation::default()
  }
  .body();
  let bytes = dsi(2, 1, 2, (0, 0), &[[&[1, 255, 0, 1][..], &body].concat()]);
  decided_at(&bytes, 16, |header| header.summary.counts.presentations == 1);
}

#[test]
fn a_configuration_of_groups_that_a_count_states_makes_the_two_fewest_due() {
  // `presentation_config_v1` 5 states `n_substream_groups_minus2`, so two groups at least, 24 bits beyond the 39 that
  // its other fields take: 5 bytes cannot hold them, and the configuration's byte, the 15th, decides it.
  let presentation = Presentation {
    configuration: 5,
    groups: vec![Group::channels(0, 0x47), Group::channels(0, 0x47)],
    ..Presentation::default()
  };
  let body = presentation.body();
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..5])]);
  decided_at(&bytes, 15, |header| header.summary.counts.presentations == 1);
  // In 8 bytes, which hold those 63 bits in a presentation of objects, a count of one more group, 12 bits, decides it
  // at its byte, the 19th.
  let presentation = Presentation {
    configuration: 5,
    channels: None,
    groups: vec![Group::objects(0, false, false); 3],
    ..Presentation::default()
  };
  let body = presentation.body();
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, &body[..8])]);
  decided_at(&bytes, 19, |header| header.summary.counts.presentations == 1);
}

#[test]
fn a_coupled_channel_mode_makes_its_bit_due_where_it_is_read() {
  // A presentation of version 0 of three substreams, the first of channel mode 7, whose `add_ch_base` is one bit more
  // than the 80 that 10 bytes hold: its mode's byte, the presentation's 7th, decides it, before the multiplier and the
  // bit-rate flag in the next.
  let mut writer = Writer::default();
  writer.put(&[
    (5, 3),
    (3, 0),
    (1, 0),
    (2, 0),
    (5, 0),
    (10, 0),
    (6, 0),
    (18, 0x7),
    (1, 0),
  ]);
  for mode in [7, 1, 1] {
    writer.put(&[(5, mode), (2, 0), (1, 0)]);
    if mode == 7 {
      writer.put(&[(1, 0)]);
    }
    writer.put(&[(1, 0)]);
  }
  writer.put(&[(1, 0), (1, 0)]).align();
  let body = writer.bytes();
  let bytes = dsi(2, 1, 2, (0, 0), &[wrap(0, &body[..10])]);
  decided_at(&bytes, 21, |header| header.summary.counts.substreams == 1);
}

#[test]
fn a_stream_waits_for_the_bytes_that_a_version_claims() {
  // A box that ends at a presentation's `pres_bytes` of 1, read whole, is malformed at the version, whose two bytes of
  // fewest fields the end cannot hold. A stream whose end is still unknown waits after the version for them, rather
  // than read `pres_bytes`, which contradicts them a byte later: every delivery then stops at the version as the whole
  // box does, which the fuzz target's check holds (the review of plan Phase 4, task 5, part 5d).
  let bytes = dsi(2, 1, 2, (0, 0), &[vec![1, 1]]);
  for framing in [0, 1] {
    let length = if framing == 0 { bytes.len() } else { 0 };
    let length = u32::try_from(length).unwrap().to_be_bytes();
    let input = [&[0, framing][..], &length, &bytes].concat();
    assert_eq!(crate::fuzzing_entry_points::ac4_codec(&input).outcome(), "malformed");
  }
  let [whole, single] = streamed(&bytes, &Limits::new());
  assert_eq!(whole.0, Some(Assembled::Malformed));
  assert_eq!(whole.1.end, 13);
  assert_eq!(single, whole);
}
