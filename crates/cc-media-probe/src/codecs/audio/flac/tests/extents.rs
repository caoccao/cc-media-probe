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

//! Where a packet or the FLAC-specific box ends: a packet's last piece tells its end as a stated length does, a
//! length whose first bytes already run past the packet is malformed at them, and the box's blocks fill it, its last
//! block alone flagged last (`xiph-flac-in-isobmff` 3.3.2), as the review of plan Phase 4, task 1, asked; a box too
//! short for its streaminfo, or whose last block's length can no longer reach its end, is malformed at the first byte
//! that tells so, and a stream of the box ends with its last block once the stream does, as its second review asked.

use super::support::{
  BOX, PACKETS, STREAM, STREAM_BOX, ample, assembled, block, comment, full_box, known, room, streaminfo, whole_packet,
};
use crate::codecs::audio::flac::{Continuation, parse};
use crate::codecs::{Assembled, Consumption, Context, Outcome};

#[test]
fn the_box_ends_with_its_last_block_and_with_no_other() {
  let mask = || comment(true, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]);
  let Outcome::Parsed(header) = whole_packet(BOX, &full_box(&[streaminfo(false), mask()])).outcome else {
    panic!()
  };
  assert_eq!(header.values.channel_mask, Some(3));
  // A streaminfo flagged last before a comment is malformed at its first byte, which flags it.
  let early = whole_packet(BOX, &full_box(&[streaminfo(true), mask()]));
  assert_eq!((early.outcome, early.examined), (Outcome::Malformed, 4 + 1));
  assert_eq!(early.established.values.channel_mask, None);
  // So is a later block flagged last before more blocks, at its length, and a box whose blocks end without one
  // flagged last, where the box leaves no room for another block's header.
  let later = full_box(&[streaminfo(false), mask(), block(1, true, &[0; 4])]);
  let mut trailing = full_box(&[streaminfo(false), comment(true, &[])]);
  trailing.extend([0, 0]);
  let malformed = [
    later,
    trailing,
    full_box(&[streaminfo(false), comment(false, &[])]),
    full_box(&[streaminfo(false)]),
    full_box(&[]),
  ];
  for payload in malformed {
    assert_eq!(
      whole_packet(BOX, &payload).outcome,
      Outcome::Malformed,
      "{payload:02x?}"
    );
  }
  // Metadata blocks elsewhere end with the last block, whatever follows it, as a native file's frames do.
  let mut blocks = streaminfo(true);
  blocks.extend(comment(true, &[]));
  assert!(matches!(whole_packet(PACKETS, &blocks).outcome, Outcome::Parsed(_)));
}

#[test]
fn a_box_whose_length_is_not_stated_ends_where_its_next_byte_or_its_last_piece_tells() {
  let payload = full_box(&[streaminfo(false), comment(true, &[])]);
  let unstated = |bytes: &[u8], ended: bool| parse(BOX, Context::default(), bytes, Continuation::default(), ended);
  assert_eq!(
    unstated(&payload, false).outcome,
    Outcome::NeedsMoreBytes {
      total: Some(payload.len() + 1)
    }
  );
  assert!(matches!(unstated(&payload, true).outcome, Outcome::Parsed(_)));
  let mut longer = payload.clone();
  longer.push(0);
  assert_eq!(unstated(&longer, false).outcome, Outcome::Malformed);
}

#[test]
fn a_last_block_cut_by_its_packet_is_malformed_whether_or_not_the_length_was_stated() {
  let mut bytes = streaminfo(false);
  bytes.extend(&block(1, true, &[0; 8])[..4]);
  for context in [Context::default(), known(&bytes)] {
    let result = parse(PACKETS, context, &bytes, Continuation::default(), true);
    assert_eq!(result.outcome, Outcome::Malformed, "{context:?}");
  }
  // Before its end, a packet whose length is unknown needs the last block's body, which a stated length spares.
  let unknown = parse(PACKETS, Context::default(), &bytes, Continuation::default(), false);
  assert_eq!(unknown.outcome, Outcome::NeedsMoreBytes { total: Some(38 + 12) });
  let stated = Context {
    packet_length: Some(38 + 12),
    last: false,
  };
  let result = parse(PACKETS, stated, &bytes, Continuation::default(), false);
  assert!(matches!(result.outcome, Outcome::Parsed(_)), "{result:?}");
  // A stream needs no body of its last block.
  let result = parse(STREAM, Context::default(), &bytes, Continuation::default(), true);
  assert!(matches!(result.outcome, Outcome::Parsed(_)), "{result:?}");
}

#[test]
fn a_length_whose_first_bytes_already_run_past_the_packet_is_malformed_at_them() {
  // A packet of 60 bytes: the streaminfo, then a block whose length's first byte, 1, states at least 65,536 bytes.
  let mut bytes = streaminfo(false);
  bytes.extend([0x01, 0x01, 0x00, 0x00]);
  bytes.resize(60, 0);
  let result = parse(PACKETS, known(&bytes), &bytes[..40], Continuation::default(), false);
  assert_eq!((result.outcome, result.examined), (Outcome::Malformed, 38 + 2));
  // With room for no more than that byte, the assembler ends malformed rather than with the limit.
  let (ending, _) = assembled(&room(40), PACKETS, &[&bytes], 1);
  assert_eq!(ending, Some(Assembled::Malformed));
  // A length byte that rules nothing out is followed by the next one where the packet's end is known, and by the
  // whole field otherwise.
  let mut fits = streaminfo(false);
  fits.extend(block(1, true, &[0; 18]));
  let next = parse(PACKETS, known(&fits), &fits[..40], Continuation::default(), false);
  assert_eq!(next.outcome, Outcome::NeedsMoreBytes { total: Some(41) });
  let whole = parse(PACKETS, Context::default(), &fits[..40], Continuation::default(), false);
  assert_eq!(whole.outcome, Outcome::NeedsMoreBytes { total: Some(42) });
}

#[test]
fn a_box_too_short_for_its_streaminfo_is_malformed_at_its_version() {
  // A payload of 10 bytes cannot hold the version, the flags and the streaminfo block, 42 bytes.
  let short = [0_u8; 10];
  let result = whole_packet(BOX, &short);
  assert_eq!((result.outcome, result.examined), (Outcome::Malformed, 1));
  assert_eq!(result.established.values.configuration_version, Some(0));
  let (ending, _) = assembled(&room(1), BOX, &[&short], 1);
  assert_eq!(ending, Some(Assembled::Malformed));
  assert_eq!(whole_packet(BOX, &[0; 41]).outcome, Outcome::Malformed);
  // Another version is not read, whatever the box's length.
  assert_eq!(whole_packet(BOX, &[1; 10]).outcome, Outcome::UnsupportedVersion);
}

#[test]
fn a_box_block_whose_first_length_bytes_cannot_reach_the_box_end_is_malformed_at_them() {
  // A payload of 400 bytes whose last block's body starts at byte 46 must state 354 bytes, which two zero bytes of
  // its length, at most 255, cannot.
  let mut payload = full_box(&[streaminfo(false)]);
  payload.extend([0x81, 0x00, 0x00, 0x00]);
  payload.resize(400, 0);
  let one = parse(BOX, known(&payload), &payload[..44], Continuation::default(), false);
  assert_eq!(one.outcome, Outcome::NeedsMoreBytes { total: Some(45) });
  let two = parse(BOX, known(&payload), &payload[..45], Continuation::default(), false);
  assert_eq!((two.outcome, two.examined), (Outcome::Malformed, 4 + 38 + 3));
  let (ending, _) = assembled(&room(45), BOX, &[&payload], 1);
  assert_eq!(ending, Some(Assembled::Malformed));
  // A block before the last whose least end leaves no room for the next block's header is malformed at its first
  // byte.
  let mut tight = full_box(&[streaminfo(false)]);
  tight.push(0x01);
  tight.resize(48, 0);
  let result = parse(BOX, known(&tight), &tight[..43], Continuation::default(), false);
  assert_eq!((result.outcome, result.examined), (Outcome::Malformed, 4 + 38 + 1));
  // A length that can still reach the end is read on.
  let mut fits = full_box(&[streaminfo(false)]);
  fits.extend(block(1, true, &[0; 354]));
  let Outcome::Parsed(header) = whole_packet(BOX, &fits).outcome else {
    panic!()
  };
  assert_eq!(header.values.sample_rate, Some(44_100));
}

#[test]
fn a_stream_of_the_box_ends_with_its_last_block_once_the_stream_does() {
  let alone = full_box(&[streaminfo(true)]);
  let Outcome::Parsed(header) = whole_packet(BOX, &alone).outcome else {
    panic!()
  };
  // A byte after the last block is malformed, as in a packet.
  let early = full_box(&[streaminfo(true), comment(true, &[])]);
  let unstated = |bytes: &[u8], continuation, ended| parse(STREAM_BOX, Context::default(), bytes, continuation, ended);
  assert_eq!(
    unstated(&early, Continuation::default(), false).outcome,
    Outcome::Malformed
  );
  // Without it, the box's bytes are finished and the stream needs one more, whose absence at its end parses it.
  let waits = unstated(&alone, Continuation::default(), false);
  assert_eq!(waits.outcome, Outcome::NeedsMoreBytes { total: Some(1) });
  assert_eq!(waits.consumption, Consumption::Stream { finished_bytes: 42 });
  assert!(waits.continuation.awaiting_box_end);
  assert_eq!(unstated(&[], waits.continuation, true).outcome, Outcome::Parsed(header));
  assert_eq!(unstated(&[0], waits.continuation, false).outcome, Outcome::Malformed);
  for piece in [1, 5, 42] {
    let (ending, _) = assembled(&room(42), STREAM_BOX, &[&alone], piece);
    assert_eq!(ending, Some(Assembled::Parsed(header)), "{piece}");
    let (ending, _) = assembled(&ample(), STREAM_BOX, &[&early], piece);
    assert_eq!(ending, Some(Assembled::Malformed), "{piece}");
  }
  // The last block's body is passed over before the end, and a stream that ends inside it ends for lack of bytes.
  let padded = full_box(&[streaminfo(false), block(1, true, &[0; 300])]);
  let Outcome::Parsed(header) = whole_packet(BOX, &padded).outcome else {
    panic!()
  };
  for piece in [1, 64, 100] {
    let (ending, _) = assembled(&room(100), STREAM_BOX, &[&padded], piece);
    assert_eq!(ending, Some(Assembled::Parsed(header)), "{piece}");
  }
  let (ending, established) = assembled(&ample(), STREAM_BOX, &[&padded[..200]], 16);
  assert!(
    matches!(ending, Some(Assembled::Ended { fields: true, .. })),
    "{ending:?}"
  );
  assert_eq!(established.passing, 300 - (200 - 46));
}
