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

//! The walk over a DV frame's first DIF sequence: the blocks in their places, the frame that a packet must hold, and the
//! work that the blocks read take.

use cc_media_probe_testkit::fixture::Fixture;

use super::super::{DvHeader, Format};
use super::support::{AUDIO_PACK, VIDEO_PACK, details, edited};
use crate::Limits;
use crate::codecs::reading::{
  alike_under_limits, deliver, faulty_from, never_hidden, offered, read, storage, unstated,
};
use crate::codecs::{Assembled, Framing};
use crate::model::ChromaFormat;

#[test]
fn a_packet_must_hold_its_frame_exactly() {
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let bytes = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  let longer = [&bytes[..], &[0]].concat();
  for frame in [&bytes[..bytes.len().checked_sub(1).unwrap()], &longer[..]] {
    let (ending, mapped) = read::<DvHeader>(Format::Frame, frame);
    assert_eq!(ending, Assembled::Malformed);
    assert_eq!(
      (details(&mapped).sequence_flag(), details(&mapped).video_signal_type()),
      (Some(false), None)
    );
    for split in [0, 8, 500, frame.len().checked_sub(1).unwrap()] {
      let (late, header) = unstated::<DvHeader>(Format::Frame, &[&frame[..split], &frame[split..]], &Limits::new());
      assert_eq!(late, Some(Assembled::Malformed), "{split}");
      assert_eq!(header.values.video_signal_type, None, "{split}");
    }
  }
  // The 50 Mb/s format's frame is the DIF sequences of two channels.
  let mut fifty = bytes.clone();
  fifty[4] = 0xf9;
  fifty[VIDEO_PACK + 3] = 0xc4;
  let (ending, _) = read::<DvHeader>(Format::Frame, &fifty);
  assert_eq!(ending, Assembled::Malformed);
  fifty.resize(bytes.len().checked_mul(2).unwrap(), 0xff);
  let (ending, mapped) = read::<DvHeader>(Format::Frame, &fifty);
  assert!(
    matches!(ending, Assembled::PartiallyParsedByDesign(()) | Assembled::Parsed(_)),
    "{ending:?}"
  );
  assert_eq!(mapped.video.chroma_format, Some(ChromaFormat::Chroma422));
}

#[test]
fn a_block_out_of_its_place_is_malformed() {
  for offset in [0, 1, 2, 241, 480, 482, AUDIO_PACK - 3] {
    let (ending, _) = edited(|bytes| bytes[offset] ^= 0x20);
    assert_eq!(ending, Assembled::Malformed, "{offset}");
  }
}

#[test]
fn no_wait_for_a_frame_hides_a_block_out_of_its_place() {
  // The block after the header block, whose three bytes of identification the walk reads together, in a frame whose end
  // it waits for (the review of revision 253 of plan Phase 4, task 9)
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let frame = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  let mut bytes = frame.clone();
  bytes[241] ^= 0x20;
  faulty_from::<DvHeader>(Format::Frame, &bytes, 243);
  // An SMPTE frame whose length its end alone decides, one channel's or two, which no byte held contradicts
  for edit in [
    |bytes: &mut Vec<u8>| bytes[6] |= 0x80,
    |bytes: &mut Vec<u8>| {
      bytes[VIDEO_PACK] = 0xff;
    },
  ] {
    let mut bytes = frame.clone();
    bytes[4] = 0xf9;
    edit(&mut bytes);
    for held in [8, 100, 243, 1_000, 11_000] {
      for [(ending, _), _] in alike_under_limits::<DvHeader>(Format::Frame, &bytes, held) {
        assert_ne!(ending, Assembled::Malformed, "{held}");
      }
    }
  }
}

#[test]
fn more_header_storage_hides_no_block_out_of_its_place() {
  // The case of the review of revision 254 of plan Phase 4, task 9: 251 work units, of which the header block takes 8,
  // leave the last call 243 bytes, all that the header storage holds, or one less, which the call reads on past, since
  // the 232 bytes before the block cost nothing.
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let mut bytes = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  bytes[241] ^= 0x20;
  let pieces = [&bytes[..300], &bytes[300..]];
  for framing in [Framing::Packet, Framing::Stream] {
    // The header block's 8 bytes, those again and the 3 of the block's identification
    for (held, work, malformed) in [
      (243, 251, true),
      (244, 251, true),
      (300, 19, true),
      (300, 18, false),
      (242, 251, false),
    ] {
      let limits = storage::<DvHeader>(held).with_work_units(work);
      let (ending, _, charged) = offered::<DvHeader>(Format::Frame, framing, None, &pieces, &limits);
      let case = format!("{framing:?} {held} {work} {ending:?} {charged}");
      assert_eq!(ending == Some(Assembled::Malformed), malformed, "{case}");
      assert_eq!(charged, if held == 242 || work == 18 { 16 } else { 19 }, "{case}");
    }
  }
  let held: Vec<usize> = (238..=250).collect();
  let work: Vec<u64> = (8..=40).chain(245..=255).collect();
  assert_ne!(never_hidden::<DvHeader>(Format::Frame, &bytes, &held, &work), 0);
}

#[test]
fn the_work_units_pay_for_the_bytes_read_alone() {
  // The review of revision 206: the header block's 8 bytes, the VAUX blocks' 78 each and the audio blocks' 8 each, 314
  // in all, pay for a frame whose subcode and video blocks the walk passes over, in both framings; a delivery that cuts
  // a block makes the walk read that block again, 78 units at most.
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let bytes = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  let (whole, _) = read::<DvHeader>(Format::Frame, &bytes);
  for framing in [Framing::Packet, Framing::Stream] {
    let at = |work: u64, pieces: &[&[u8]]| {
      deliver::<DvHeader>(
        Format::Frame,
        framing,
        &bytes,
        pieces,
        &Limits::new().with_work_units(work),
      )
    };
    assert_eq!(at(314, &[&bytes]), whole, "{framing:?}");
    assert!(matches!(at(313, &[&bytes]), Assembled::Ended { .. }), "{framing:?}");
    for split in [4, 8, 240, 300, 482, 10_725] {
      assert_eq!(
        at(392, &[&bytes[..split], &bytes[split..]]),
        whole,
        "{framing:?} {split}"
      );
    }
  }
}

#[test]
fn an_smpte_packet_without_its_video_source_pack_holds_one_or_two_channels_exactly() {
  // The review of revision 206: an SMPTE frame whose walk read no video source pack, which TF2 marks invalid or which
  // the sequence lacks, is the DIF sequences of one channel or of two, so a packet of another length is malformed.
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let frame = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  let channel = frame.len();
  let edits: [fn(&mut Vec<u8>); 2] = [|bytes| bytes[6] |= 0x80, |bytes| bytes[VIDEO_PACK] = 0xff];
  for edit in edits {
    for (length, malformed) in [
      (channel, false),
      (channel * 2, false),
      (channel + 1, true),
      (channel * 3 / 2, true),
      (channel * 2 + 1, true),
    ] {
      let mut bytes = frame.clone();
      bytes[4] = 0xf9;
      edit(&mut bytes);
      bytes.resize(length, 0xff);
      let (ending, _) = read::<DvHeader>(Format::Frame, &bytes);
      assert_eq!(ending == Assembled::Malformed, malformed, "{length}: {ending:?}");
      let pieces = [&bytes[..channel], &bytes[channel..]];
      let (late, _) = unstated::<DvHeader>(Format::Frame, &pieces, &Limits::new());
      assert_eq!(late, Some(ending.clone()), "{length}");
      let streamed = deliver::<DvHeader>(Format::Frame, Framing::Stream, &bytes, &pieces, &Limits::new());
      assert_eq!(streamed, Assembled::PartiallyParsedByDesign(()), "{length}");
    }
  }
}

#[test]
fn an_smpte_header_block_with_tf2_shows_a_packet_of_neither_length_malformed_at_once() {
  // The review of revision 207: with TF2 set the walk reads no video source pack, so the header block already shows a
  // packet of neither one channel's nor two channels' length malformed, with the 8 work units that read it.
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let mut bytes = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  bytes[4] = 0xf9;
  bytes[6] |= 0x80;
  bytes.push(0xff);
  let limits = Limits::new().with_work_units(8);
  assert_eq!(
    deliver::<DvHeader>(Format::Frame, Framing::Packet, &bytes, &[&bytes], &limits),
    Assembled::Malformed
  );
}

#[test]
fn an_smpte_video_source_pack_decides_the_frame_where_the_walk_reads_it() {
  // The review of revision 208: a 4:2:2 source pack in a packet of one channel is malformed at pack 39, with the 217
  // work units that reach it: the header block's 8, two VAUX blocks' 78 each and the third's 53 through the pack.
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let mut bytes = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  bytes[4] = 0xf9;
  bytes[VIDEO_PACK + 3] = 0xc4;
  let limits = Limits::new().with_work_units(217);
  assert_eq!(
    deliver::<DvHeader>(Format::Frame, Framing::Packet, &bytes, &[&bytes], &limits),
    Assembled::Malformed
  );
}

#[test]
fn an_smpte_frame_reads_its_packs_at_their_places_alone() {
  // The review of revision 208: SMPTE ST 314 places the video source pack at pack 39, so a source pack at pack 0 of
  // another type is no source pack of the frame, while consumer DV takes the first that it finds.
  let stray = |bytes: &mut Vec<u8>| bytes[243..248].copy_from_slice(&[0x60, 0xff, 0xff, 0xd4, 0xff]);
  let (ending, mapped) = edited(|bytes| {
    bytes[4] = 0xf9;
    stray(bytes);
  });
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(details(&mapped).video_signal_type(), Some(0));
  let (_, mapped) = edited(stray);
  assert_eq!(details(&mapped).video_signal_type(), Some(0x14));
}

#[test]
fn an_smpte_frame_without_its_video_source_pack_decides_its_length_at_pack_39() {
  // The review of revision 209: with no source pack at pack 39, a packet of neither one channel's nor two channels'
  // length is malformed there, with the 217 work units that reach it.
  let fixture = Fixture::load("dv/consumer-frame").unwrap();
  let mut bytes = fixture.seeds().into_iter().next().unwrap().bytes.to_vec();
  bytes[4] = 0xf9;
  bytes[VIDEO_PACK] = 0xff;
  bytes.push(0xff);
  let limits = Limits::new().with_work_units(217);
  assert_eq!(
    deliver::<DvHeader>(Format::Frame, Framing::Packet, &bytes, &[&bytes], &limits),
    Assembled::Malformed
  );
}
