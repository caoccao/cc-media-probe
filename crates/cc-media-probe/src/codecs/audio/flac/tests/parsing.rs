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

//! The FLAC codec header's parser call by call (plan section 7.4): each outcome, where each unit is decided, the
//! consumption and the continuation, and the contract's cases through the header assembler.

use super::support::{
  BOX, PACKETS, STREAM, STREAMINFO, ample, assembled, block, comment, known, limit_of, streaminfo, whole_packet,
};
use crate::Limit;
use crate::codecs::audio::flac::constants::CONTINUATION_SIZE;
use crate::codecs::audio::flac::{Continuation, FlacCodec, parse};
use crate::codecs::{Assembled, Assembler, Consumption, Context, Outcome, PACKET_FINISHED, PACKET_UNFINISHED};
use crate::input::{Budget, NoOptionalMemory};

#[test]
fn reads_the_streaminfo_of_rfc_9639_appendix_d_1_field_by_field() {
  let result = whole_packet(PACKETS, &streaminfo(true));
  let Outcome::Parsed(header) = result.outcome else {
    panic!("{result:?}")
  };
  let values = header.values;
  assert_eq!(
    (values.minimum_block_size, values.maximum_block_size),
    (Some(4096), Some(4096))
  );
  assert_eq!(
    (values.minimum_frame_size, values.maximum_frame_size),
    (Some(15), Some(15))
  );
  assert_eq!(values.sample_rate, Some(44_100));
  assert_eq!(values.number_of_channels_minus_one, Some(1));
  assert_eq!(values.bits_per_sample_minus_one, Some(15));
  assert_eq!(values.total_interchannel_samples, Some(1));
  assert_eq!(values.md5_checksum.unwrap()[..2], [0x3e, 0x84]);
  assert_eq!(values.md5_checksum.unwrap()[15], 0x0f);
  assert_eq!((values.configuration_version, values.channel_mask), (None, None));
  assert_eq!(result.consumption, PACKET_FINISHED);
  assert_eq!((result.continuation, result.established), (header, header));
  assert_eq!(result.examined, 38);
}

#[test]
fn reads_the_box_version_and_flags_before_the_blocks_and_ends_at_another_version() {
  let mut payload = vec![0, 0, 0, 0];
  payload.extend(streaminfo(true));
  let result = whole_packet(BOX, &payload);
  let Outcome::Parsed(header) = result.outcome else {
    panic!("{result:?}")
  };
  assert_eq!(
    (header.values.configuration_version, header.values.configuration_flags),
    (Some(0), Some(0))
  );
  assert_eq!(header.values.sample_rate, Some(44_100));
  // "without support of those values, the reader shall not read the fields after this" (3.3.2)
  payload[0] = 1;
  let result = whole_packet(BOX, &payload);
  assert_eq!(result.outcome, Outcome::UnsupportedVersion);
  assert_eq!(result.established.values.configuration_version, Some(1));
  assert_eq!(result.established.values.configuration_flags, None);
  assert_eq!((result.examined, result.consumption), (1, PACKET_FINISHED));
  // Flags that the binding sets to 0 are read as stored.
  payload[0] = 0;
  payload[3] = 1;
  let Outcome::Parsed(header) = whole_packet(BOX, &payload).outcome else {
    panic!()
  };
  assert_eq!(header.values.configuration_flags, Some(1));
  // A packet too short for the flags is malformed once its version is read; one of version 1 is not.
  assert_eq!(whole_packet(BOX, &[0, 0, 0]).outcome, Outcome::Malformed);
  assert_eq!(whole_packet(BOX, &[1]).outcome, Outcome::UnsupportedVersion);
  assert_eq!(whole_packet(BOX, &[]).outcome, Outcome::Malformed);
}

#[test]
fn decides_a_first_block_that_is_no_streaminfo_at_each_byte_that_rules_it_out() {
  // A first block of another type is malformed at its first byte, and its length at the byte that differs from 34.
  let stream = |bytes: &[u8]| parse(STREAM, Context::default(), bytes, Continuation::default(), false);
  assert_eq!(stream(&[0x84]).outcome, Outcome::Malformed);
  assert_eq!(stream(&[0x80]).outcome, Outcome::NeedsMoreBytes { total: Some(2) });
  assert_eq!(stream(&[0x80, 0]).outcome, Outcome::NeedsMoreBytes { total: Some(3) });
  assert_eq!(stream(&[0x80, 1]).outcome, Outcome::Malformed);
  assert_eq!(
    stream(&[0x80, 0, 0]).outcome,
    Outcome::NeedsMoreBytes { total: Some(4) }
  );
  assert_eq!(stream(&[0x80, 0, 0, 0x21]).outcome, Outcome::Malformed);
  // Then the next field, the minimum block size.
  assert_eq!(
    stream(&[0x80, 0, 0, 0x22]).outcome,
    Outcome::NeedsMoreBytes { total: Some(4 + 2) }
  );
  // A packet of known length that cannot hold the streaminfo is malformed at the first byte.
  let short = [0x80, 0, 0, 0x22, 0];
  let result = parse(
    PACKETS,
    Context {
      packet_length: Some(37),
      last: false,
    },
    &short,
    Continuation::default(),
    false,
  );
  assert_eq!((result.outcome, result.examined), (Outcome::Malformed, 1));
}

#[test]
fn a_cut_keeps_the_streaminfo_fields_before_it_and_a_packet_cut_short_is_malformed() {
  // The end of each field of table 3 in the block's body: the sample rate and the channels end in the same byte.
  let field_ends = [2, 4, 7, 10, 13, 14, 18, 34];
  let bytes = streaminfo(true);
  for cut in 4..bytes.len() {
    let result = parse(STREAM, Context::default(), &bytes[..cut], Continuation::default(), true);
    let next = field_ends.into_iter().find(|end| *end > cut - 4).unwrap();
    assert_eq!(
      result.outcome,
      Outcome::NeedsMoreBytes { total: Some(4 + next) },
      "{cut}"
    );
    let read = result.established.values;
    assert_eq!(read.minimum_block_size.is_some(), cut >= 6, "{cut}");
    assert_eq!(read.sample_rate.is_some(), cut >= 4 + 13, "{cut}");
    assert_eq!(read.total_interchannel_samples.is_some(), cut >= 4 + 18, "{cut}");
    assert_eq!(read.md5_checksum, None, "{cut}");
    assert_eq!(result.continuation, Continuation::default(), "{cut}");
    assert_eq!(result.consumption, Consumption::Stream { finished_bytes: 0 }, "{cut}");
    // The packet's last piece tells its end, inside the block, which runs past it from its first byte, as a stated
    // length tells too.
    for context in [Context::default(), known(&bytes[..cut])] {
      let packet = parse(PACKETS, context, &bytes[..cut], Continuation::default(), true);
      assert_eq!((packet.outcome, packet.examined), (Outcome::Malformed, 1), "{cut}");
      assert_eq!(packet.established, Continuation::default(), "{cut}");
    }
  }
}

#[test]
fn walks_every_later_block_to_the_last_and_reads_only_a_comment_whole() {
  let mut bytes = streaminfo(false);
  bytes.extend(block(3, false, &[0; 18]));
  bytes.extend(comment(false, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]));
  bytes.extend(block(1, true, &[0; 8]));
  let result = whole_packet(PACKETS, &bytes);
  let Outcome::Parsed(header) = result.outcome else {
    panic!("{result:?}")
  };
  assert_eq!((header.values.channel_mask, header.comments.blocks), (Some(3), 1));
  // The seek table's and the padding's bodies are not examined.
  let comment_length = comment(false, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]).len();
  assert_eq!(result.examined, 38 + 4 + comment_length + 4);
  // Without the last block, the stream needs the next block's first byte, and its whole comment once that starts,
  // counted from the bytes that the call finishes.
  let cut = parse(
    STREAM,
    Context::default(),
    &bytes[..38 + 22],
    Continuation::default(),
    false,
  );
  assert_eq!(cut.outcome, Outcome::NeedsMoreBytes { total: Some(1) });
  assert_eq!(
    cut.consumption,
    Consumption::Stream {
      finished_bytes: 38 + 22
    }
  );
  assert_eq!(cut.continuation.values.sample_rate, Some(44_100));
  let in_comment = parse(
    STREAM,
    Context::default(),
    &bytes[..38 + 22 + 5],
    Continuation::default(),
    false,
  );
  assert_eq!(
    in_comment.outcome,
    Outcome::NeedsMoreBytes {
      total: Some(comment_length)
    }
  );
  assert_eq!(
    in_comment.consumption,
    Consumption::Stream {
      finished_bytes: 38 + 22
    }
  );
  // The comment counts in what the call established from its first byte, and in the continuation once read whole.
  assert_eq!(
    (
      in_comment.established.comments.blocks,
      in_comment.continuation.comments.blocks
    ),
    (1, 0)
  );
  // A block whose body the header does not need is passed over before its body arrives: the call finishes its
  // header, and the continuation counts the body's bytes still to pass over.
  let seek = parse(
    STREAM,
    Context::default(),
    &bytes[..38 + 4 + 5],
    Continuation::default(),
    false,
  );
  assert_eq!(
    (seek.outcome, seek.consumption, seek.continuation.passing),
    (
      Outcome::NeedsMoreBytes { total: None },
      Consumption::Stream {
        finished_bytes: 38 + 4 + 5
      },
      18 - 5
    )
  );
  assert_eq!(seek.examined, 38 + 4);
  // The next call passes over the body's rest and goes on with the next block.
  let next = parse(
    STREAM,
    Context::default(),
    &bytes[38 + 4 + 5..],
    seek.continuation,
    true,
  );
  let Outcome::Parsed(rest) = next.outcome else {
    panic!("{next:?}")
  };
  assert_eq!(rest, header);
}

#[test]
fn a_forbidden_type_a_second_streaminfo_and_a_block_past_its_packet_are_malformed() {
  for later in [block(127, true, &[]), streaminfo(true), block(1, true, &[0; 8])] {
    let mut bytes = streaminfo(false);
    bytes.extend(&later);
    let packet_length = if later.len() == 12 {
      bytes.len() - 1
    } else {
      bytes.len()
    };
    let result = parse(
      PACKETS,
      Context {
        packet_length: Some(packet_length),
        last: false,
      },
      &bytes,
      Continuation::default(),
      true,
    );
    assert_eq!(result.outcome, Outcome::Malformed, "{later:02x?}");
    assert_eq!(result.established.values.sample_rate, Some(44_100));
  }
}

#[test]
fn a_packet_that_ends_at_a_block_boundary_is_finished_and_the_next_packet_continues() {
  let first = streaminfo(false);
  let result = whole_packet(PACKETS, &first);
  assert_eq!(result.outcome, Outcome::NeedsMoreBytes { total: None });
  assert_eq!(result.consumption, PACKET_FINISHED);
  assert_eq!(result.continuation.values.sample_rate, Some(44_100));
  let second = comment(true, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]);
  let next = parse(PACKETS, known(&second), &second, result.continuation, true);
  let Outcome::Parsed(header) = next.outcome else {
    panic!("{next:?}")
  };
  assert_eq!(
    (header.values.sample_rate, header.values.channel_mask),
    (Some(44_100), Some(3))
  );
  // A packet that ends with a block whose body the header does not need is finished before that body.
  let mut picture = streaminfo(false);
  picture.extend(block(6, false, &[0; 100]));
  let packet_length = Context {
    packet_length: Some(picture.len()),
    last: false,
  };
  let result = parse(PACKETS, packet_length, &picture[..42], Continuation::default(), false);
  assert_eq!(
    (result.outcome, result.consumption),
    (Outcome::NeedsMoreBytes { total: None }, PACKET_FINISHED)
  );
  // An unfinished packet hands back the continuation that the call was given.
  let unfinished = parse(
    PACKETS,
    Context::default(),
    &picture[..42],
    Continuation::default(),
    false,
  );
  assert_eq!(unfinished.consumption, PACKET_UNFINISHED);
  assert_eq!(unfinished.continuation, Continuation::default());
}

#[test]
fn the_continuation_fits_its_stated_size() {
  assert!(
    size_of::<Continuation>() <= CONTINUATION_SIZE,
    "{}",
    size_of::<Continuation>()
  );
}

#[test]
fn the_assembler_parses_the_header_split_at_every_byte_and_in_one_byte_deliveries() {
  let mut bytes = streaminfo(false);
  bytes.extend(comment(true, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]));
  let Outcome::Parsed(whole) = whole_packet(PACKETS, &bytes).outcome else {
    panic!()
  };
  for piece in 1..bytes.len() {
    for input in [PACKETS, STREAM] {
      let (ending, _) = assembled(&ample(), input, &[&bytes], piece);
      assert_eq!(ending, Some(Assembled::Parsed(whole)), "{piece} {input:?}");
    }
  }
  // Ogg's form: the streaminfo in one packet, the comment in the next.
  let packets: [&[u8]; 2] = [&bytes[..38], &bytes[38..]];
  let (ending, _) = assembled(&ample(), PACKETS, &packets, 1);
  assert_eq!(ending, Some(Assembled::Parsed(whole)));
}

#[test]
fn a_streaminfo_read_whole_stands_for_the_packets_after_one_that_damage_breaks_off() {
  // Each packet broken off at each byte, without its end, and then whole: the blocks are read as if the broken one had
  // not come, since no part of a block stands for a later packet (the review of plan revision 372).
  let (first, second) = (
    streaminfo(false),
    comment(true, &[b"WAVEFORMATEXTENSIBLE_CHANNEL_MASK=0x3"]),
  );
  let offered = |packets: &[(&[u8], bool)]| {
    let mut budget = Budget::new(&ample());
    let mut assembler = Assembler::<FlacCodec>::new(PACKETS);
    for (bytes, ends) in packets {
      assert!(assembler.start_packet(&mut budget, None));
      assembler.offer(&mut budget, &mut NoOptionalMemory, bytes, *ends);
    }
    (assembler.ending().cloned(), assembler.established().values)
  };
  let whole = offered(&[(&first, true), (&second, true)]);
  assert!(matches!(whole.0, Some(Assembled::Parsed(_))), "{whole:?}");
  for place in 0..first.len() {
    let broken = (&first[..place], false);
    assert_eq!(offered(&[broken, (&first, true), (&second, true)]), whole, "{place}");
  }
  // The block after the whole streaminfo is the last, so the header is parsed once its packet holds it.
  for place in 0..second.len() {
    let (ending, values) = offered(&[(&first, true), (&second[..place], false), (&second, true)]);
    assert!(matches!(ending, Some(Assembled::Parsed(_))), "{place}: {ending:?}");
    assert_eq!(values, whole.1, "{place}");
  }
}

#[test]
fn a_stream_that_ends_before_the_last_block_keeps_its_fields_and_a_limit_is_named() {
  let bytes = streaminfo(false);
  let (ending, established) = assembled(&ample(), PACKETS, &[&bytes], 7);
  assert!(
    matches!(ending, Some(Assembled::Ended { fields: true, .. })),
    "{ending:?}"
  );
  assert_eq!(established.values.sample_rate, Some(44_100));
  // A block before the comment larger than the per-stream header limit ends the stream with the limit named, keeping
  // the streaminfo.
  let mut large = streaminfo(false);
  large.extend(block(6, false, &[0; 2_000]));
  large.extend(comment(true, &[]));
  let limits = ample().with_header_bytes_per_stream(1_024);
  let (ending, established) = assembled(&limits, PACKETS, &[&large], 512);
  assert_eq!(
    ending.as_ref().and_then(limit_of),
    Some(Limit::HeaderBytesPerStream),
    "{ending:?}"
  );
  assert_eq!(
    established.values.md5_checksum.map(|checksum| checksum[0]),
    Some(STREAMINFO[18])
  );
}
