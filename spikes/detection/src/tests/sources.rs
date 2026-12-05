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

//! Detection over a model of each source, which records the ranges that detection asked for and those delivered (the
//! second review of the G3.5 proposal, which found the seekable case read from one contiguous slice): a signature far
//! into the input, a long leading tag, the input's end at the allowance, and an identification beside an entry that
//! waits. The third review's reports follow: the same detection from every source that knows the input's end, a source
//! that states no length, a reader that delivers less than a block, the working memory, and the ISO walk's progress;
//! then the fourth review's: an empty read past a gap, the text of rules ruled out, a block that the cache let go, and
//! a forward-only reader that delivers less than asked.

use super::fixtures::{boxed, fixture, mpeg_audio, tag};
use super::support::{LIMIT, LIMIT_EXHAUSTED, SEEKABLE, entry};
use crate::{
  Beside, Counter, Cut, Ending, Format, Hints, Input, Kind, Level, Outcome, Read, Reason, Source, State, Waiter,
  beside, detect, ending, pinned_candidates,
};

/// An FLV header whose `DataOffset` is 70,000, and zero bytes after it up to `length`.
fn flv_header(length: usize) -> Vec<u8> {
  let offset: u32 = 70_000;
  let mut bytes = [b"FLV".as_slice(), &[1, 5], &offset.to_be_bytes()].concat();
  bytes.resize(length, 0);
  bytes
}

/// An FLV header whose `DataOffset` is 70,000, `PreviousTagSize0` there, and eleven bytes after it.
fn far_flv() -> Vec<u8> {
  let mut bytes = flv_header(70_004);
  bytes.extend([9; 11]);
  bytes
}

/// The outcome of `bytes` read from a source of `kind` with `allowance`, and the source after it.
fn read(bytes: &[u8], kind: Kind, allowance: usize) -> (Outcome, Vec<Read>, usize) {
  let mut source = Source::new(bytes, kind, allowance);
  let outcome = detect(&mut source, &Hints::default());
  (outcome, source.reads().to_vec(), source.spent())
}

fn identified(name: &str, level: Level) -> Outcome {
  Outcome::Identified {
    entry: entry(name),
    level,
  }
}

fn limited(needed: u64) -> Outcome {
  Outcome::InsufficientData {
    needed: Some(needed),
    reason: Some(LIMIT_EXHAUSTED),
  }
}

/// What bytes in memory spend on the far FLV input: the first ranges that the rules ask for, the longest of 95 bytes,
/// and the four bytes at 70,000.
const SPENT_FAR: usize = 99;
/// What they spend on three MPEG audio frames after a tag of 100,000 bytes: the first ranges, the tag's header among
/// them, and the headers that the five entries read after the tag, a frame's at each of the three.
const SPENT_TAGGED: usize = 110;

const PINNED: Outcome = Outcome::InsufficientData {
  needed: None,
  reason: None,
};

#[test]
fn reads_a_far_signature_where_each_source_allows() {
  let bytes = far_flv();
  let flv = identified("FLV", Level::Certain);
  // Bytes in memory copy the header and the four bytes at 70,000 alone.
  let (outcome, reads, spent) = read(&bytes, Kind::Memory, 1_024);
  assert_eq!(outcome, flv);
  assert!(reads.iter().any(|read| read.delivered == (70_000, 70_004)));
  assert_eq!(spent, SPENT_FAR);
  assert_eq!(read(&bytes, Kind::Memory, SPENT_FAR).0, flv);
  // The block cache fills the block of 70,000 from its start, so an allowance below the gap stops it.
  let (outcome, reads, _) = read(&bytes, SEEKABLE, 1_024);
  assert_eq!(outcome, limited(70_004));
  assert_eq!(reads.first().map(|read| read.delivered), Some((0, 1_024)));
  assert!(reads.iter().any(|read| read.delivered == (65_536, 65_536)));
  assert_eq!(read(&bytes, SEEKABLE, 70_003).0, limited(70_004));
  let (outcome, reads, spent) = read(&bytes, SEEKABLE, 70_004);
  assert_eq!(outcome, flv);
  assert!(reads.iter().any(|read| read.delivered == (65_536, 70_004)));
  assert_eq!(spent, 70_004);
  // A forward-only source never reads past its pinned prefix, whatever the allowance.
  assert_eq!(read(&bytes, Kind::ForwardOnly, usize::MAX).0, PINNED);
  assert_eq!(read(&bytes, Kind::ForwardOnly, 1_024).0, PINNED);
}

#[test]
fn reads_the_frames_after_a_long_tag_where_each_source_allows() {
  let bytes = [tag(100_000), mpeg_audio(3)].concat();
  let (outcome, _, spent) = read(&bytes, Kind::Memory, 1_024);
  assert_eq!(outcome, identified("MPEG audio", Level::High));
  assert_eq!(spent, SPENT_TAGGED);
  assert_eq!(
    read(&bytes, Kind::Memory, SPENT_TAGGED).0,
    identified("MPEG audio", Level::High)
  );
  let (outcome, _, _) = read(&bytes, SEEKABLE, 1_024);
  assert!(matches!(
    outcome,
    Outcome::InsufficientData {
      reason: Some(LIMIT_EXHAUSTED),
      ..
    }
  ));
  assert_eq!(
    read(&bytes, SEEKABLE, usize::MAX).0,
    identified("MPEG audio", Level::High)
  );
  let mut source = Source::new(&bytes, Kind::ForwardOnly, usize::MAX);
  assert_eq!(detect(&mut source, &Hints::default()), PINNED);
  let formats: Vec<Format> = ["FLAC", "MPEG audio", "ADTS", "ADIF", "TTA"]
    .iter()
    .map(|name| Format::Entry(entry(name)))
    .collect();
  assert_eq!(pinned_candidates(&source.input(), &Hints::default()), formats);
}

#[test]
fn sees_the_input_end_at_the_allowance_where_the_source_knows_its_length() {
  let frame = &mpeg_audio(1)[..];
  let low = identified("MPEG audio", Level::Low);
  // Bytes in memory and a seekable source know their length, so an allowance of exactly the input sees its end.
  assert_eq!(read(frame, Kind::Memory, frame.len()).0, low);
  assert_eq!(read(frame, SEEKABLE, frame.len()).0, low);
  // A forward-only source needs one byte more to observe it.
  assert!(matches!(
    read(frame, Kind::ForwardOnly, frame.len()).0,
    Outcome::InsufficientData {
      reason: Some(LIMIT_EXHAUSTED),
      ..
    }
  ));
  assert_eq!(read(frame, Kind::ForwardOnly, frame.len() + 1).0, low);
}

#[test]
fn keeps_detection_complete_beside_a_detect_only_entry_that_waits() {
  // A movie box of size 1 is also a start code before an H.264 NAL unit of type 13, which waits at the prefix; its
  // `largesize` has no zero byte, which would end the NAL unit before trailing zero bytes that no start code follows.
  let mut bytes = vec![0, 0, 0, 1];
  bytes.extend(b"moov");
  bytes.extend(0x0101_0101_0101_0101_u64.to_be_bytes());
  bytes.extend([0xFF; 16]);
  let pinned = Input::new(&bytes, Cut::PinnedPrefix);
  assert!(matches!(
    crate::classify(&pinned, &Hints::default()),
    Outcome::Ambiguous(ref candidates) if candidates.len() == 2
  ));
  let expected = Beside {
    listed: vec![Waiter {
      entry: entry("H.264"),
      cause: Cut::PinnedPrefix,
    }],
    unused: vec![(Format::Entry(entry("QuickTime")), State::Outranked)],
    complete: true,
  };
  assert_eq!(beside(&pinned, &Hints::default()), Some(expected));
}

#[test]
fn leaves_detection_incomplete_beside_a_probed_entry_that_waits() {
  // A movie box whose size is the EBML magic: Matroska, which has a check, waits and could rank ahead.
  let mut bytes = vec![0x1A, 0x45, 0xDF, 0xA3];
  bytes.extend(b"moov");
  bytes.extend([0x81, 0x00]);
  let limited = Input::new(&bytes, LIMIT);
  let found = beside(&limited, &Hints::default()).expect("an identification");
  assert!(!found.complete);
  assert!(found.listed.contains(&Waiter {
    entry: entry("Matroska"),
    cause: LIMIT,
  }));
  assert_eq!(
    beside(&Input::new(&fixture("MP4"), Cut::InputEnd), &Hints::default()).map(|found| found.complete),
    Some(true)
  );
}

#[test]
fn gives_the_same_detection_wherever_detection_knows_the_input_end() {
  // Every cut of every fixture, the whole input, from bytes in memory and from a seekable source, each with an
  // allowance that reads it all: the third review of the proposal read the transport stream of 192-byte source packets
  // identified from a seekable source and waiting for a limit in memory at 28 cuts.
  let hints = Hints::default();
  let mut differing = Vec::new();
  for fixture in super::fixtures::all() {
    for length in 0..=fixture.bytes.len() {
      let bytes = &fixture.bytes[..length];
      let whole = crate::classify(&Input::new(bytes, Cut::InputEnd), &hints);
      for kind in [Kind::Memory, SEEKABLE] {
        let outcome = read(bytes, kind, usize::MAX).0;
        if outcome != whole {
          differing.push(format!(
            "{} ({}) at {length} from {kind:?}: {outcome:?}",
            fixture.name, fixture.label
          ));
        }
      }
    }
  }
  assert!(differing.is_empty(), "{} differ: {differing:#?}", differing.len());
}

#[test]
fn observes_the_end_of_a_source_that_states_no_length_only_with_allowance_left() {
  let frame = &mpeg_audio(1)[..];
  let unstated = Kind::Seekable { length_stated: false };
  assert!(matches!(
    read(frame, unstated, frame.len()).0,
    Outcome::InsufficientData {
      reason: Some(LIMIT_EXHAUSTED),
      ..
    }
  ));
  let (outcome, reads, _) = read(frame, unstated, frame.len() + 1);
  assert_eq!(outcome, identified("MPEG audio", Level::Low));
  assert!(reads.iter().any(|read| read.delivered == (frame.len(), frame.len())));
  assert_eq!(
    read(frame, SEEKABLE, frame.len()).0,
    identified("MPEG audio", Level::Low)
  );
}

#[test]
fn reads_less_of_a_far_signature_where_the_reader_delivers_less() {
  // The cache serves the bytes asked for once it holds them, so a reader that delivers less than a block a read
  // fills the block of 70,000 only from 65,536 up to the delivery that passes 70,004.
  let bytes = far_flv();
  let flv = identified("FLV", Level::Certain);
  let spent = |delivery: usize, allowance: usize| {
    let mut source = Source::new(&bytes, SEEKABLE, allowance).delivering(delivery);
    let outcome = detect(&mut source, &Hints::default());
    (outcome, source.spent())
  };
  // A byte a read: the 95 bytes that the first rules ask for, and 65,536 to 70,004.
  assert_eq!(spent(1, usize::MAX), (flv.clone(), 4_563));
  assert_eq!(spent(1, 4_563), (flv.clone(), 4_563));
  assert_eq!(spent(1, 4_562).0, limited(70_004));
  // 1,024 bytes a read: the first block's first 1,024, and five reads from 65,536, the last cut by the input's end.
  assert_eq!(spent(1_024, usize::MAX), (flv.clone(), 5_503));
  // Whole blocks: 70,004 under that allowance, the figure of section 5.1.
  assert_eq!(spent(usize::MAX, 70_004), (flv, 70_004));
}

#[test]
fn names_the_working_memory_where_a_reader_cannot_hold_its_buffer() {
  // The window's pinned prefix and the cache's first block are 64 KiB each, which a reader needs before it reads a
  // byte; bytes in memory take no buffer.
  let frame = &mpeg_audio(1)[..];
  let hints = Hints::default();
  let working = Reason::LimitExhausted(Counter::WorkingMemory);
  for kind in [Kind::ForwardOnly, SEEKABLE] {
    let mut source = Source::new(frame, kind, usize::MAX).with_working_memory(65_535);
    let outcome = detect(&mut source, &hints);
    assert!(matches!(outcome, Outcome::InsufficientData { reason: Some(reason), .. } if reason == working));
    assert_eq!(source.spent(), 0);
    assert_eq!(
      ending(&source.input(), &hints),
      Ending::NotDetermined {
        candidates: Vec::new(),
        reason: Some(working)
      }
    );
    let mut source = Source::new(frame, kind, usize::MAX).with_working_memory(65_536);
    assert_eq!(detect(&mut source, &hints), identified("MPEG audio", Level::Low));
  }
  let mut source = Source::new(frame, Kind::Memory, usize::MAX).with_working_memory(0);
  assert_eq!(detect(&mut source, &hints), identified("MPEG audio", Level::Low));
}

#[test]
fn resumes_the_iso_walk_where_its_last_pass_stopped() {
  // A thousand leading free boxes in memory: each pass reads the next box's header, and the walks visit about seven
  // boxes a pass, the box that the first ISO rule passes and the box after it for each of the six, where the staged
  // walk visited every earlier box again. The five entries whose brand the file type box rules out are not walked
  // again in the last judgment, as the fourth review of the proposal asked, so the visits are 7,001.
  let mut bytes: Vec<u8> = (0..1_000).flat_map(|_| boxed(b"free", &[0; 8])).collect();
  bytes.extend(fixture("MP4"));
  let mut source = Source::new(&bytes, Kind::Memory, usize::MAX);
  assert_eq!(
    detect(&mut source, &Hints::default()),
    identified("MP4", Level::Certain)
  );
  assert_eq!(source.reads().len(), 1_004);
  assert_eq!(source.progress().visits(), 7_001);
}

#[test]
fn judges_no_rule_again_that_the_bytes_read_ruled_out() {
  // Eight-byte free boxes in memory: the fourth review of the proposal counted 24,261,738 bytes that the text rules
  // converted over 1,000 of them and 96,525,738 over 2,000, all for rules that the first box ruled out. Each pass now
  // judges only the rules that wait, so the text converted stays the same and the walks' visits grow with the boxes.
  let work = |count: usize| {
    let mut bytes: Vec<u8> = (0..count).flat_map(|_| boxed(b"free", &[])).collect();
    bytes.extend(fixture("MP4"));
    let mut source = Source::new(&bytes, Kind::Memory, usize::MAX);
    assert_eq!(
      detect(&mut source, &Hints::default()),
      identified("MP4", Level::Certain)
    );
    (source.progress().converted(), source.progress().visits())
  };
  let (converted, visits) = work(1_000);
  let (doubled_converted, doubled_visits) = work(2_000);
  assert_eq!(converted, doubled_converted);
  assert_eq!(converted, 570);
  assert_eq!(doubled_visits.saturating_sub(visits), 7_000);
}

#[test]
fn bounds_the_end_where_a_read_gives_nothing_past_bytes_not_read() {
  // A 110-byte input whose header points at 70,000, from a positional source that states no length: the read at
  // 65,536 gives nothing, so the input ends there or before, and the bytes at 70,000 are past its end; 110 of a
  // million bytes spent, where the staged model named the read allowance.
  let short = flv_header(110);
  let unstated = Kind::Seekable { length_stated: false };
  let mut source = Source::new(&short, unstated, 1_000_000);
  assert_eq!(
    detect(&mut source, &Hints::default()),
    Outcome::InsufficientData {
      needed: Some(70_004),
      reason: Some(Reason::TruncatedInput)
    }
  );
  assert_eq!(source.spent(), 110);
  assert_eq!(source.input().length(), None);
  // An input of 65,536 bytes, read a byte at a time: the same empty read gives no length, since the byte before it was
  // never read (`api.md` section 4.4); read in whole blocks, the furthest byte delivered is the one before, which does.
  let block = flv_header(65_536);
  let mut source = Source::new(&block, unstated, 1_000_000).delivering(1);
  let outcome = detect(&mut source, &Hints::default());
  assert_eq!(source.input().length(), None);
  let mut whole = Source::new(&block, unstated, 1_000_000);
  assert_eq!(detect(&mut whole, &Hints::default()), outcome);
  assert_eq!(whole.input().length(), Some(65_536));
}

#[test]
fn reads_a_block_that_the_cache_let_go_again_from_its_start() {
  // Working memory for one block and a reader that delivers a byte a read: byte 0, byte 65,536, then byte 1, which
  // needs block 0 again from its start, four bytes in all, where the staged model charged three.
  let bytes = vec![7_u8; 70_000];
  let reads = |allowance: usize, memory: usize| {
    let mut source = Source::new(&bytes, SEEKABLE, allowance)
      .with_working_memory(memory)
      .delivering(1);
    let learned = [source.read(0, 1), source.read(65_536, 65_537), source.read(1, 2)];
    (learned, source.spent(), source.input().range(1, 2).is_some())
  };
  assert_eq!(reads(3, 65_536), ([true, true, false], 3, false));
  assert_eq!(reads(4, 65_536), ([true, true, true], 4, true));
  // Working memory for two blocks keeps block 0.
  assert_eq!(reads(3, 131_072), ([true, true, true], 3, true));
}

#[test]
fn delivers_a_forward_only_prefix_as_its_reader_does() {
  // A reader that delivers a byte a read fills the pinned prefix a byte at a time, as `Source::delivering` says.
  let frame = &mpeg_audio(1)[..];
  let mut source = Source::new(frame, Kind::ForwardOnly, frame.len() + 1).delivering(1);
  assert_eq!(
    detect(&mut source, &Hints::default()),
    identified("MPEG audio", Level::Low)
  );
  assert!(
    source
      .reads()
      .iter()
      .all(|read| read.delivered.1.saturating_sub(read.delivered.0) <= 1)
  );
  assert_eq!(source.spent(), frame.len());
}
