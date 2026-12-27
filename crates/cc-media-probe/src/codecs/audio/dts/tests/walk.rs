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

//! ETSI TS 102 114 V1.6.1, sections 5.3, 7.4 and 7.5.1: the walk over a frame's structures, their alignment and
//! sizes, and the record that a packet or a stream must hold.

use super::super::Format;
use super::sizes::agrees;
use super::support::{Core, Substream, Writer, declared, details, frame, has_fields, limited, offered, packet};
use crate::Limits;
use crate::codecs::reading::fixture;
use crate::codecs::{Assembled, Framing};
use crate::fuzzing_entry_points::{Target, encode, run};

#[test]
fn an_extension_substream_follows_null_bytes_to_32_bits() {
  // A core frame of 97 bytes is followed by three null bytes before `SYNCEXTSSH` (section 7.5.1).
  let core = Core {
    size: 96,
    ..Core::surround()
  };
  let bytes = frame(Some(&core), &[Substream::master()]);
  assert_eq!(&bytes[97..101], [0, 0, 0, 0x64]);
  let (ending, mapped) = packet(Format::Frames, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(mapped.audio.channel_count, Some(8));
  // A byte other than null where the alignment is due, and a substream that is not aligned, are malformed, and keep
  // the core's fields.
  let mut stray = bytes.clone();
  stray[98] = 1;
  let mut early = core.frame();
  early.extend(Substream::master().bytes());
  for broken in [stray, early] {
    let (ending, mapped) = packet(Format::Frames, &broken);
    assert_eq!(ending, Assembled::Malformed);
    assert_eq!(details(&mapped).frame_size(), Some(96));
  }
}

#[test]
fn later_extension_substreams_are_passed_over_by_their_sizes() {
  let first = Substream::master();
  let second = Substream {
    index: 2,
    ..Substream::master()
  };
  let bytes = frame(Some(&Core::surround()), &[first.clone(), second.clone()]);
  let (ending, mapped) = packet(Format::Frames, &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)));
  // The details keep the first extension substream alone.
  assert_eq!(details(&mapped).extension_substream_index(), Some(0));
  assert_eq!(details(&mapped).assets().len(), 1);
  // An index that does not exceed the one before it begins another frame, which a packet does not hold.
  let repeated = frame(Some(&Core::surround()), &[first.clone(), first.clone()]);
  let (ending, mapped) = packet(Format::Frames, &repeated);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).extension_substream_index(), Some(0));
  // The index shows it at its own byte, before the substream's sizes, so a packet that ends there is malformed too.
  let cut = &repeated[..134];
  let (ending, mapped) = packet(Format::Frames, cut);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).frame_size(), Some(95));
  // A frame of extension substreams alone may begin with any index; only substream 0 gives the channels.
  let alone = frame(None, &[second]);
  let (ending, mapped) = packet(Format::Frames, &alone);
  assert!(matches!(ending, Assembled::Parsed(_)));
  assert_eq!(details(&mapped).extension_substream_index(), Some(2));
  assert_eq!(mapped.audio.channel_count, None);
  assert_eq!(mapped.audio.profile, None);
}

#[test]
fn a_packet_that_its_frame_overruns_keeps_no_field() {
  // A frame whose sizes run past the packet's end keeps no field, wherever the deliveries split it and whether the
  // packet's length is stated or comes with its end (the maintainer's choice at the third review of part 5b).
  let core = Core::surround().frame();
  let master = fixture("dts/master");
  for bytes in [&core[..90], &master[..120]] {
    for stated in [true, false] {
      for split in 0..=bytes.len() {
        let pieces = [&bytes[..split], &bytes[split..]];
        let (ending, _, established) = offered(Format::Frames, Framing::Packet, &pieces, stated, &Limits::new());
        assert_eq!(ending, Some(Assembled::Malformed), "{} {stated} {split}", bytes.len());
        assert!(!has_fields(&established), "{} {stated} {split}", bytes.len());
      }
    }
  }
  // A stream keeps every field before its end.
  let (ending, _, established) = offered(
    Format::Frames,
    Framing::Stream,
    &[&master[..120]],
    false,
    &Limits::new(),
  );
  assert_eq!(ending, Some(Assembled::Malformed));
  assert!(has_fields(&established));
  // A packet that ends before an extension substream states its size is cut, and keeps the fields read.
  for stated in [true, false] {
    let (ending, _, established) = offered(
      Format::Frames,
      Framing::Packet,
      &[&master[..100]],
      stated,
      &Limits::new(),
    );
    assert!(matches!(ending, Some(Assembled::Ended { .. })), "{stated} {ending:?}");
    assert!(has_fields(&established));
  }
}

#[test]
fn a_stream_ends_the_header_at_the_next_frame_or_after_its_first_substream() {
  let core = Core::surround().frame();
  // A core frame alone: the next frame's core opens without alignment.
  let unaligned = Core {
    size: 96,
    ..Core::surround()
  }
  .frame();
  for first in [&core, &unaligned] {
    let two = [&first[..], &first[..]].concat();
    let (ending, _, established) = offered(Format::Frames, Framing::Stream, &[&two], false, &Limits::new());
    assert!(matches!(ending, Some(Assembled::Parsed(_))), "{}", first.len());
    assert!(established.alone);
  }
  // The next core frame may be aligned to 32 bits by null bytes too, as a stream of extension substreams has it.
  let aligned = [&unaligned[..], &[0, 0, 0], &core[..]].concat();
  let (ending, _, established) = offered(Format::Frames, Framing::Stream, &[&aligned], false, &Limits::new());
  assert!(matches!(ending, Some(Assembled::Parsed(_))));
  assert!(established.alone);
  // A core frame that ends the stream is alone too.
  let (ending, _, established) = offered(Format::Frames, Framing::Stream, &[&core], false, &Limits::new());
  assert!(matches!(ending, Some(Assembled::Parsed(_))));
  assert!(established.alone);
  // After the first extension substream, the stream's header is read, whatever follows.
  let master = fixture("dts/master");
  let followed = [&master[..], &[0xff; 8]].concat();
  let (ending, _, established) = offered(Format::Frames, Framing::Stream, &[&followed], false, &Limits::new());
  assert!(matches!(ending, Some(Assembled::Parsed(_))));
  assert!(!established.alone);
  // Anything else after a core frame breaks the stream's frames.
  let broken = [&core[..], &[0x12, 0x34, 0x56, 0x78]].concat();
  let (ending, _, _) = offered(Format::Frames, Framing::Stream, &[&broken], false, &Limits::new());
  assert_eq!(ending, Some(Assembled::Malformed));
  // A packet holds one frame, so a second core frame after the first is malformed.
  let two = [&core[..], &core[..]].concat();
  let (ending, mapped) = packet(Format::Frames, &two);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).frame_size(), Some(95));
}

#[test]
fn the_header_sizes_bound_the_substream() {
  let master = Substream::master().bytes();
  // `nuExtSSHeaderSize` of 10 bytes, whose check leaves 8 bytes of fields, short of `nuExtSSFsize`.
  let mut short = master.clone();
  short[5] = 0x01;
  short[6] = 0x20;
  // `nuExtSSFsize` below the header's size.
  let mut small = master.clone();
  small[7] = 0x01;
  small[8] &= 0x7f;
  // `nuAssetFsize` past the substream's end.
  let mut large = master.clone();
  large[12] = 0x40;
  for (broken, last) in [(&short, "header"), (&small, "size"), (&large, "asset")] {
    let (ending, mapped) = packet(Format::Frames, broken);
    assert_eq!(ending, Assembled::Malformed, "{last}");
    let fields = details(&mapped);
    assert_eq!(fields.static_fields_present().is_some(), last == "asset", "{last}");
  }
}

#[test]
fn a_cut_among_the_presentation_masks_keeps_each_mask_read() {
  // Five presentations of substream 1, each `nuActiveExSSMask` read before any `nuActiveAssetMask`: a stream that
  // ends after the fourth mask keeps four masks and no asset mask, which the details' reading takes in that order.
  let bytes = [0x64, 0x58, 0x20, 0x25, 0x00, 0x60, 0x3e, 0x00, 0x04, 0x78, 0x20, 0xc0];
  let mut context = vec![1];
  context.extend(0_u32.to_be_bytes());
  let input = encode(Target::DtsCodec, Some("dts_frames"), &context, "cut", &bytes).unwrap();
  assert_eq!(run(Target::DtsCodec, &input).outcome(), "malformed");
  let (ending, _, established) = offered(Format::Frames, Framing::Stream, &[&bytes], false, &Limits::new());
  assert_eq!(ending, Some(Assembled::Malformed));
  let masks: Vec<_> = established
    .kept
    .presentations
    .iter()
    .map(|presentation| (presentation.active_substream_mask, presentation.active_asset_masks))
    .collect();
  assert_eq!(
    &masks[..5],
    [
      (Some(3), None),
      (Some(0), None),
      (Some(0), None),
      (Some(0), None),
      (None, None)
    ]
  );
}

#[test]
fn a_header_size_that_the_record_cannot_hold_overruns_it() {
  // A substream holds an asset's byte after its header, so `nuExtSSHeaderSize` states its least bytes: 20 bytes of the
  // express fixture, whose header takes 28, are malformed as a packet at the size's 7th byte, before `nuExtSSFsize`,
  // whatever more work allows, and keep no field; a stream that ends inside the header is malformed too, keeping the
  // fields read (the maintainer's choice at the third review of plan Phase 4, task 5, part 5c).
  let express = fixture("dts/express");
  let bytes = &express[..20];
  agrees(bytes);
  for stated in [true, false] {
    for work in 0..=60 {
      let limits = Limits::new().with_work_units(work);
      let (ending, _, established) = offered(Format::Frames, Framing::Packet, &[bytes], stated, &limits);
      if work < 7 {
        assert!(limited(ending.as_ref()), "{stated} {work} {ending:?}");
      } else {
        assert_eq!(ending, Some(Assembled::Malformed), "{stated} {work}");
        assert!(!has_fields(&established), "{stated} {work}");
      }
    }
  }
  for cut in [8, 20] {
    let (ending, _, established) = offered(
      Format::Frames,
      Framing::Stream,
      &[&express[..cut]],
      false,
      &Limits::new(),
    );
    assert_eq!(ending, Some(Assembled::Malformed), "{cut}");
    let values = established.kept.values;
    assert_eq!(values.extension_header_size_minus_one, Some(27), "{cut}");
    assert_eq!(values.extension_substream_size_minus_one.is_some(), cut == 20, "{cut}");
  }
}

/// A later extension substream of `index`, of 32 bytes, whose header of 17 bytes ends its fields at `nuExtSSFsize`, in
/// its 9th byte.
fn later(index: u64) -> Vec<u8> {
  let mut writer = Writer::default();
  writer.put(&[(32, 0x6458_2025), (8, 0), (2, index), (1, 0), (8, 16), (16, 31)]);
  let mut bytes = writer.bytes();
  bytes.resize(32, 0);
  bytes
}

#[test]
fn no_extension_substream_follows_the_highest_index() {
  // A frame's extension substreams ascend by `nExtSSIndex` (section 7.5.2), so after one of index 3, the highest, a
  // byte more in the packet is malformed before it is read, `SYNCEXTSSH` or not, with no more work than the frame
  // takes, and the packet keeps no field, as one whose end other sizes contradict; after one of index 2 another may
  // follow (the third and fourth reviews of plan Phase 4, task 5, part 5c).
  let first = frame(Some(&Core::surround()), &[Substream::master()]);
  let highest = [&first[..], &later(3)].concat();
  let (ending, work, _) = offered(Format::Frames, Framing::Packet, &[&highest], true, &Limits::new());
  assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
  let synchronization = [0x64, 0x58, 0x20, 0x25];
  for after in [&synchronization[..], &[0], &later(3)] {
    let bytes = [&highest[..], after].concat();
    agrees(&bytes);
    for stated in [true, false] {
      let limits = Limits::new().with_work_units(work);
      let (ending, _, established) = offered(Format::Frames, Framing::Packet, &[&bytes], stated, &limits);
      assert_eq!(ending, Some(Assembled::Malformed), "{} {stated}", after.len());
      assert!(!has_fields(&established), "{} {stated}", after.len());
    }
  }
  let ascending = [&first[..], &later(2), &later(3)].concat();
  agrees(&ascending);
  assert!(matches!(packet(Format::Frames, &ascending).0, Assembled::Parsed(_)));
}

#[test]
fn the_extension_substream_of_the_highest_index_ends_its_packet() {
  // Nothing follows the substream of index 3 in its frame, so its `nuExtSSFsize` states the packet's end: a stated
  // length that disagrees is malformed at that size, whatever bytes come after it, and the packet keeps no field; one
  // that the input cuts before the size keeps the fields (the fourth review of plan Phase 4, task 5, part 5c).
  let mut first = frame(None, &[Substream::master()]);
  first.resize(first.len().next_multiple_of(4), 0);
  let start = first.len();
  let highest = [&first[..], &later(3)].concat();
  for length in [
    highest.len().checked_add(1).unwrap(),
    highest.len().checked_add(40).unwrap(),
  ] {
    for delivered in start.checked_add(9).unwrap()..=highest.len() {
      let (ending, established) = declared(Format::Frames, length, &highest[..delivered]);
      assert_eq!(ending, Some(Assembled::Malformed), "{length} {delivered}");
      assert!(!has_fields(&established), "{length} {delivered}");
    }
    let (ending, established) = declared(Format::Frames, length, &highest[..start.checked_add(8).unwrap()]);
    assert!(matches!(ending, Some(Assembled::Ended { .. })), "{length} {ending:?}");
    assert!(has_fields(&established), "{length}");
  }
  // After the substream's header, the walk needs only the packet's end, so a packet whose length comes with its end,
  // and that holds a byte more, ends alike wherever its deliveries split it after that header, whatever work is
  // allowed; a split inside a header makes the walk read it again (plan section 7.4).
  let surplus = [&highest[..], &[0]].concat();
  agrees(&surplus);
  for work in 0..=80 {
    let limits = Limits::new().with_work_units(work);
    let (whole, _, kept) = offered(Format::Frames, Framing::Packet, &[&surplus], false, &limits);
    for split in start.checked_add(9).unwrap()..=surplus.len() {
      let pieces = [&surplus[..split], &surplus[split..]];
      let (ending, _, established) = offered(Format::Frames, Framing::Packet, &pieces, false, &limits);
      assert_eq!(ending, whole, "{work} {split}");
      assert_eq!(established.kept, kept.kept, "{work} {split}");
    }
  }
  let (ending, _, _) = offered(Format::Frames, Framing::Packet, &[&surplus], false, &Limits::new());
  assert_eq!(ending, Some(Assembled::Malformed));
}

#[test]
fn the_bytes_that_a_packet_holds_show_a_surplus_after_the_highest_index() {
  // The review of revision 193 read a first extension substream of index 3 and 33 bytes with two bytes after it, in a
  // packet whose length came with its end: delivered as 34 + 1 bytes with 9 work units, it ended at the work limit with
  // its fields where one delivery was malformed and kept none, and a header malformed after `nuExtSSFsize`, here by a
  // time stamp flag that the header cannot hold, kept its fields so at any work. The 34 bytes held show the surplus at
  // `nuExtSSFsize`, before the packet's end comes and whatever the allowance (the fifth review of part 5c).
  let highest = Substream {
    index: 3,
    ..Substream::master()
  }
  .bytes();
  assert_eq!(highest.len(), 33);
  let mut stamped = highest.clone();
  stamped[9] |= 0x40;
  for bytes in [highest, stamped] {
    let surplus = [&bytes[..], &[0, 0]].concat();
    agrees(&surplus);
    let held: [[&[u8]; 2]; 2] = [[&surplus[..34], &surplus[34..]], [&surplus, &[]]];
    for work in 0..=80 {
      let limits = Limits::new().with_work_units(work);
      let (whole, _, header) = offered(Format::Frames, Framing::Packet, &[&surplus], false, &limits);
      for pieces in held {
        let (ending, _, established) = offered(Format::Frames, Framing::Packet, &pieces, false, &limits);
        assert_eq!(ending, whole, "{work} {}", pieces[0].len());
        assert_eq!(established.kept, header.kept, "{work} {}", pieces[0].len());
      }
    }
    let limits = Limits::new().with_work_units(9);
    let (ending, _, established) = offered(Format::Frames, Framing::Packet, &held[0], false, &limits);
    assert_eq!(ending, Some(Assembled::Malformed));
    assert!(!has_fields(&established));
  }
}
