/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The Dolby TrueHD high-level bitstream description, sections 2.5, 3.3 and 4.3 to 4.7: the substream directory's
//! segments, each of a block with its restart header at least; its restart flags; the byte at which a length too short
//! for what the fields show is malformed (plan section 7.4); and a packet whose length comes only after the MLP sync.

use super::super::super::record::{Fields, Parser};
use super::super::super::tests::{fixture, read};
use super::super::constants::RESTART_BLOCK_WORDS;
use super::super::{Format, TrueHdHeader};
use super::support::{Unit, codes, extra, feeds_and_objects, malformed_at_once, with_length};
use crate::Limits;
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory};

#[test]
fn a_block_with_a_restart_header_takes_eight_words_at_least() {
  // Sections 4.7 and 4.6.1: `block_header_exists`, `restart_header_exists`, the restart header's fields, `max_bits`
  // once and one `ch_assign`, and `last_block_in_segment`, padded to a word.
  let widths: [u32; 18] = [1, 1, 14, 16, 4, 4, 4, 4, 23, 4, 5, 5, 1, 8, 16, 6, 8, 1];
  let bits = widths.iter().sum::<u32>();
  assert_eq!(bits, 125);
  assert_eq!(usize::try_from(bits.div_ceil(16)).unwrap(), RESTART_BLOCK_WORDS);
}

#[test]
fn every_segment_holds_a_block_with_its_restart_header_and_its_check() {
  // Sections 3.3 and 4.5.2: each segment of an access unit with a major sync starts with a block that holds a restart
  // header, of eight words at least, then `substream_parity` and `substream_CRC` where `crc_present` is set; whatever
  // `restart_nonexistent` states.
  let stereo = |directory: Vec<u16>| {
    let mut unit = Unit::stereo();
    unit.directory = directory;
    unit.read().0
  };
  for empty in [
    vec![0x2000],
    vec![0x0000],
    vec![0x0001],
    vec![0x0007],
    vec![0x2008],
    vec![0x4007],
  ] {
    assert_eq!(stereo(empty.clone()), Assembled::Malformed, "{empty:x?}");
  }
  for whole in [vec![0x0008], vec![0x2009], vec![0x4008]] {
    assert!(matches!(stereo(whole.clone()), Assembled::Parsed(_)), "{whole:x?}");
  }
  let pair = |directory: Vec<u16>| {
    let mut unit = Unit::surround(2, 0x3c);
    unit.directory = directory;
    unit.read().0
  };
  for empty in [vec![0x2009, 0x2009], vec![0x2009, 0x2011], vec![0x2009, 0x0010]] {
    assert_eq!(pair(empty.clone()), Assembled::Malformed, "{empty:x?}");
  }
  assert!(matches!(pair(vec![0x2009, 0x0011]), Assembled::Parsed(_)));
}

#[test]
fn every_substream_of_a_major_synchronization_has_a_restart_header() {
  // Section 4.5.2: `restart_nonexistent` is 0 in an access unit with a major sync, whose segments each start with a
  // restart header. A 1 warns, and stays warned after a later error.
  let mut restarted = Unit::stereo();
  restarted.directory = vec![0x6009];
  let (ending, mapped) = restarted.read();
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(codes(&mapped), ["truehd.restart_nonexistent"]);
  assert_eq!(mapped.audio.channel_count, Some(2));
  let mut bytes = restarted.bytes();
  bytes[0] ^= 0x10;
  let (ending, mapped) = read::<TrueHdHeader>(Format::AccessUnits, &bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(codes(&mapped), ["truehd.restart_nonexistent"]);
}

/// That one call finds `bytes` malformed with `byte` of them, and not with one fewer.
fn shown_at(bytes: &[u8], byte: usize) {
  assert!(malformed_at_once(&bytes[..byte]), "{byte}");
  assert!(!malformed_at_once(&bytes[..byte.checked_sub(1).unwrap()]), "{byte}");
}

#[test]
fn a_length_too_short_for_what_the_fields_show_is_malformed_with_the_byte_that_shows_it() {
  let stereo = fixture("truehd/stereo");
  // The major sync, which the first word shows.
  shown_at(&with_length(&stereo, 10), 2);
  // A directory entry and its segment's block with its restart header, which `substreams` shows at byte 21.
  shown_at(&with_length(&stereo, 24), 21);
  // The word of `substream_parity` and `substream_CRC` too, which the entry's first byte shows.
  shown_at(&with_length(&stereo, 25), 33);
  // The extra channel meaning's first two words, which `extra_channel_meaning_present` shows at byte 30 where a
  // 16-channel presentation is marked, since its fields need more bits than the first word leaves, and its other
  // words, which `extra_channel_meaning_length` shows at byte 31.
  let objects = Unit::surround(4, 0xfc)
    .with_extra(&feeds_and_objects(5, 1, 0x3f))
    .bytes();
  shown_at(&with_length(&objects, 53), 30);
  shown_at(&with_length(&objects, 54), 31);
  assert!(!malformed_at_once(&with_length(&objects, 55)[..38]));
  // Without the mark, the first word alone.
  let unmarked = Unit::surround(4, 0x7c).with_extra(&[0x00, 0x00]).bytes();
  shown_at(&with_length(&unmarked, 52), 30);
  assert!(!malformed_at_once(&with_length(&unmarked, 53)[..34]));
  // A meaning of one word cannot hold the 16-channel fields, which its length shows at byte 31.
  shown_at(&Unit::surround(4, 0xfc).with_extra(&[0x0f, 0xff]).bytes(), 31);
  // Nor one of two words a description's parts that need more bits than it leaves, which the description shows at
  // byte 34.
  let parts = extra(&[(5, 31), (6, 0), (5, 0), (1, 0), (4, 7), (3, 1)]);
  shown_at(&Unit::surround(4, 0xfc).with_extra(&parts).bytes(), 34);
  // An entry's control word, which `extra_substream_word` shows in the entry's first byte.
  let mut control = Unit::stereo();
  control.directory = vec![0xa009, 0];
  shown_at(&with_length(&control.bytes(), 26), 33);
  // An end that the high bits of `substream_end_ptr` place past the unit, or before the segment before ends.
  let mut beyond = Unit::stereo();
  beyond.directory = vec![0x2100];
  shown_at(&beyond.bytes(), 33);
  let mut backward = Unit::surround(2, 0x3c);
  backward.directory = vec![0x0100, 0x0000];
  backward.segments = 528;
  shown_at(&backward.bytes(), 35);
  // A block for each segment after an entry's.
  let mut crowded = Unit::surround(2, 0x3c);
  crowded.directory = vec![0x2012, 0x0012];
  shown_at(&crowded.bytes(), 34);
}

/// The ending of a packet of unknown length delivered in `pieces`, and the header it established.
fn unknown(pieces: &[&[u8]]) -> (Assembled<TrueHdHeader, ()>, TrueHdHeader) {
  let mut budget = Budget::new(&Limits::new());
  let mut assembler = Assembler::<Parser<TrueHdHeader>>::new((Framing::Packet, Format::AccessUnits));
  assert!(assembler.start_packet(&mut budget, None));
  for (index, piece) in pieces.iter().enumerate() {
    let last = index.saturating_add(1) == pieces.len();
    assembler.offer(&mut budget, &mut NoOptionalMemory, piece, last);
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (assembler.ending().unwrap().clone(), *assembler.established())
}

#[test]
fn a_packet_whose_length_comes_late_keeps_what_one_whose_length_is_known_keeps() {
  // A packet of unknown length learns it at its end, which can come after the MLP sync was read: one that does not hold
  // the unit keeps no field, as its first word shows where its length is known, whatever the deliveries were, also
  // where the bytes after the unit show it before the end (the maintainer's choice at the third review of part 5b).
  let bytes = fixture("truehd/stereo");
  let longer = [&bytes[..], &[0, 0, 0]].concat();
  for packet in [&bytes[..40], &longer[..53], &longer[..54], &longer[..], &bytes[..]] {
    let whole = unknown(&[packet]);
    assert_eq!(whole.0 == Assembled::Malformed, packet.len() != bytes.len());
    assert_eq!(whole.1.has_fields(), packet.len() == bytes.len());
    for split in 1..packet.len() {
      assert_eq!(
        unknown(&[&packet[..split], &packet[split..]]),
        whole,
        "{} {split}",
        packet.len()
      );
    }
  }
}
