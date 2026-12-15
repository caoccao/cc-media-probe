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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.6 and E.7, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to
//! E.4b: the lengths that the box can take as the fields read show them, which a packet's known length must be one of
//! and whose most the bytes that it holds must not exceed, malformed at the field that shows it whatever the work after
//! it allowed (plan section 7.4; the reviews of plan Phase 4, task 5, part 5d).

use super::super::super::record::{Fields, Parser};
use super::super::super::writer::Writer;
use super::super::{Ac4Header, Format};
use super::support::{Presentation, decided_at, details, dsi, limited, offered, whole, wrap};
use crate::Limits;
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory};

/// Whether the packet `bytes`, its length stated where `stated`, is malformed with no field kept once the work allows
/// its first `decided` bytes, and limited before.
fn decided_with(bytes: &[u8], stated: bool, decided: u64) {
  for work in 0..decided.checked_add(3).unwrap() {
    let limits = Limits::new().with_work_units(work);
    let (ending, _, established) = offered(Framing::Packet, &[bytes, &[]], stated, &limits);
    if work < decided {
      assert!(limited(ending.as_ref()), "{stated} {work} {ending:?}");
    } else {
      assert_eq!(ending, Some(Assembled::Malformed), "{stated} {work}");
      assert!(!established.has_fields(), "{stated} {work}");
    }
  }
}

/// Whether the packet `bytes`, its length stated or not, is malformed with no field kept once the work allows its first
/// `decided` bytes, and limited before.
fn surplus_at(bytes: &[u8], decided: u64) {
  for stated in [true, false] {
    decided_with(bytes, stated, decided);
  }
}

/// The ending of a packet whose length `length` is stated, of which `prefix` alone is offered under `work` units.
fn stated(prefix: &[u8], length: usize, work: u64) -> Option<Assembled<Ac4Header, ()>> {
  let mut budget = Budget::new(&Limits::new().with_work_units(work));
  let mut assembler = Assembler::<Parser<Ac4Header>>::new((Framing::Packet, Format::ConfigurationBox));
  assert!(assembler.start_packet(&mut budget, Some(length)));
  assembler.offer(&mut budget, &mut NoOptionalMemory, prefix, false);
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  assembler.ending().cloned()
}

#[test]
fn a_header_of_no_presentation_ends_the_box_once_its_fields_fix_its_length() {
  // Without a presentation the header ends the box, so a packet that holds a byte more is malformed at the field that
  // fixes the header's length, whatever the work after it allowed: `n_presentations` in TS 103 190-1's `ac4_dsi()`
  // and below bitstream version 2, `b_program_id` where it is clear, and `b_uuid` (the review of plan Phase 4, task 5,
  // part 5d). A header with `program_uuid` takes the most bytes that bitstream version 2 allows, 30, so a packet that
  // holds more is malformed at `n_presentations` (the second review of part 5d). A known length that no header of the
  // fields read takes, with any presentations, is malformed at the field that shows it: 4 bytes of TS 103 190-1's
  // `ac4_dsi()` and 13 of `ac4_dsi_v1()` at `ac4_dsi_version`, and 15 with `short_program_id` at `n_presentations`
  // (the third review of part 5d). A stream keeps the header, its end showing the byte more.
  let mut cases = Vec::new();
  let mut writer = Writer::default();
  writer.put(&[(3, 0), (7, 0), (1, 1), (4, 2), (9, 0)]);
  cases.push((writer.bytes(), 1, 3));
  cases.push((dsi(1, 1, 2, (0, 0), &[]), 1, 3));
  cases.push((dsi(2, 1, 2, (0, 0), &[]), 1, 4));
  for (unique, decided, shown) in [(false, 3, 6), (true, 3, 3)] {
    let mut writer = Writer::default();
    writer.put(&[
      (3, 1),
      (7, 2),
      (1, 1),
      (4, 2),
      (9, 0),
      (1, 1),
      (16, 0x1234),
      (1, u64::from(unique)),
    ]);
    if unique {
      writer.put(&[(8, 7); 16]);
    }
    writer.put(&[(2, 0), (32, 0), (32, 0)]).align();
    cases.push((writer.bytes(), decided, shown));
  }
  for (exact, decided, shown) in cases {
    let (ending, _) = whole(&exact);
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    let bytes = [exact, vec![0]].concat();
    decided_at(&bytes, decided, |header| {
      header.has_fields() && header.summary.counts.presentations == 0
    });
    // The bytes that the packet holds show it too, its length unknown, where the most falls short of them.
    decided_with(&bytes, false, shown);
  }
}

#[test]
fn a_packet_that_holds_more_than_the_fields_read_let_the_box_take_is_malformed_there() {
  // A presentation of `ac4_dsi_v1()` takes 65,794 bytes at most: its version, `pres_bytes` of 255 with
  // `add_pres_bytes`, and 65,790 bytes. Below bitstream version 2 the header takes 12 bytes, so a packet of one
  // presentation that holds 65,807 is malformed at `n_presentations`; above it, the program identifier's fields take
  // 18 bytes more at most, which a clear `b_program_id` leaves out (the second review of plan Phase 4, task 5, part 5d).
  let largest = wrap(2, &vec![0; 65_790]);
  let exact = dsi(1, 1, 2, (0, 0), std::slice::from_ref(&largest));
  assert_eq!(exact.len(), 65_806);
  assert!(matches!(whole(&exact).0, Assembled::Parsed(_)));
  surplus_at(&[exact, vec![0]].concat(), 3);
  let program = dsi(2, 1, 2, (0, 0), std::slice::from_ref(&largest));
  assert!(matches!(whole(&program).0, Assembled::Parsed(_)));
  surplus_at(&[program.clone(), vec![0]].concat(), 4);
  surplus_at(&[program, vec![0; 19]].concat(), 3);
  // Each `pres_bytes` states its presentation's bytes, after which the presentations after it take their most.
  let two = dsi(1, 1, 2, (0, 0), &[Presentation::default().wrapped(), largest]);
  assert!(matches!(whole(&two).0, Assembled::Parsed(_)));
  surplus_at(&[two, vec![0]].concat(), 14);
}

/// TS 103 190-1's `ac4_dsi()` of one presentation of its most bits: three substreams of channel mode 7, each with its
/// bit rate indicator and the longest language tag, `presentation_id`, and 127 EMDF substreams.
fn largest_part_one() -> Vec<u8> {
  let mut writer = Writer::default();
  writer.put(&[(3, 0), (7, 0), (1, 1), (4, 2), (9, 1)]);
  writer.put(&[
    (1, 0),
    (5, 3),
    (5, 0),
    (3, 0),
    (1, 1),
    (5, 2),
    (2, 0),
    (5, 0),
    (10, 0),
    (1, 0),
  ]);
  for _ in 0..3 {
    writer.put(&[(5, 7), (2, 0), (1, 1), (5, 9), (1, 0), (1, 1), (3, 0), (1, 1), (6, 63)]);
    writer.put(&[(8, u64::from(b'a')); 63]);
  }
  writer.put(&[(1, 0), (1, 1), (7, 127)]);
  writer.put(&[(5, 0), (10, 0)].repeat(127));
  writer.align();
  writer.bytes()
}

#[test]
fn a_packet_that_holds_more_than_the_presentations_of_part_one_take_is_malformed_before_them() {
  // A presentation of TS 103 190-1's `ac4_dsi()` states no size, and takes 443 bytes at most: a packet of one that
  // holds a byte more is malformed at `n_presentations`, and one whose first presentation leaves more than the most of
  // the second is malformed before the second (the second review of plan Phase 4, task 5, part 5d).
  let exact = largest_part_one();
  assert_eq!(exact.len(), 446);
  let (ending, mapped) = whole(&exact);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(details(&mapped).substreams().len(), 3);
  decided_at(&[exact, vec![0]].concat(), 3, |header| {
    header.summary.counts.presentations == 1
  });
  let first = super::support::part_one(&[(true, 0, &[(1, 0)])]);
  let mut writer = Writer::default();
  writer.put(&[(3, 0), (7, 0), (1, 1), (4, 2), (9, 2)]);
  let bytes = [writer.bytes(), first[3..].to_vec(), vec![0; 444]].concat();
  let decided = u64::try_from(first.len()).unwrap();
  decided_at(&bytes, decided, Fields::has_fields);
}

#[test]
fn a_packet_that_holds_more_than_any_box_of_its_version_is_malformed_at_its_first_byte() {
  // TS 103 190-1's `ac4_dsi()` takes 3 + 511 × 443 = 226,376 bytes at most, and `ac4_dsi_v1()` 30 + 511 × 65,794 =
  // 33,620,764, so a packet that holds a byte more is malformed at `ac4_dsi_version`, whatever follows it (the third
  // review of plan Phase 4, task 5, part 5d).
  let part_one = vec![0; 226_377];
  surplus_at(&part_one, 1);
  assert!(limited(stated(&part_one[..2], 226_376, 1).as_ref()));
  let version_one = [0x20, 0x02];
  assert_eq!(stated(&version_one, 33_620_765, 1), Some(Assembled::Malformed));
  assert!(limited(stated(&version_one, 33_620_764, 1).as_ref()));
}

#[test]
fn a_known_length_that_the_fields_read_let_the_box_take_no_longer_is_malformed_there() {
  // In `ac4_dsi_v1()` each field states the bytes that it takes against the box's end, so the box takes only the
  // lengths that its fields can reach: a header of 12, 14 or 30 bytes, and presentations of 2 to 256 bytes or 259 to
  // 65,794. A known length that the fields read leave the box no longer is malformed at the field that shows it,
  // whatever the work after it allowed, and a stream keeps the fields before its end (the third review of plan Phase
  // 4, task 5, part 5d). No header of `ac4_dsi_v1()` takes 13 bytes, with any presentations.
  decided_at(&[dsi(2, 1, 2, (0, 0), &[]), vec![0]].concat(), 1, Fields::has_fields);
  let one = |header: &Ac4Header| header.values.presentation_count == Some(1);
  for gap in [257, 258] {
    // Below bitstream version 2 the header takes 12 bytes, and one presentation neither 257 nor 258.
    decided_at(&dsi(1, 1, 2, (0, 0), &[vec![0; gap]]), 3, one);
    // Above it a clear `b_program_id` leaves 12 bytes, and a clear `b_uuid` 14.
    decided_at(&dsi(2, 1, 2, (0, 0), &[vec![0; gap]]), 4, one);
    let mut writer = Writer::default();
    writer.put(&[(3, 1), (7, 2), (1, 1), (4, 2), (9, 1), (1, 1), (16, 0x1234), (1, 0)]);
    writer.put(&[(2, 0), (32, 0), (32, 0)]).align();
    decided_at(&[writer.bytes(), vec![0; gap]].concat(), 6, one);
    // A presentation's size, with or without `add_pres_bytes`, leaves the one after it 257 or 258 bytes.
    for size in [4, 300] {
      let first = wrap(1, &vec![0; size]);
      let head = if size < 255 { 2 } else { 4 };
      let decided = u64::try_from(12 + head).unwrap();
      decided_at(
        &dsi(1, 1, 2, (0, 0), &[first, vec![0; gap]]),
        decided,
        Fields::has_fields,
      );
    }
  }
  // A packet of unknown length shows the gap once its end comes.
  let bytes = dsi(1, 1, 2, (0, 0), &[vec![1; 257]]);
  let (ending, _, established) = offered(Framing::Packet, &[&bytes, &[]], false, &Limits::new());
  assert_eq!(ending, Some(Assembled::Malformed));
  assert!(!established.has_fields());
}

/// The field of a presentation of TS 103 190-1's `ac4_dsi()` of its most bits that takes fewer, and the presentation's
/// substream whose field it is.
#[derive(Clone, Copy, PartialEq)]
enum Fewer {
  Single,
  Configuration(u64),
  Identifier,
  Rate,
  Coupled,
  Content,
  Language,
  Tag,
  Skip,
  Additional,
  Count,
}

/// TS 103 190-1's `ac4_dsi()` of one presentation of its most bits but for `fewer`, and the bits through the field that
/// shows it: a configuration of 3, or 7 to pass bytes over, each field at its largest. `Coupled` takes fewer bits from
/// `presentation_id` and the first substream's bit rate indicator too, so that the second substream's mode shows it.
fn part_one_fewer(fewer: Fewer) -> (Vec<u8>, usize) {
  let mut writer = Writer::default();
  writer.put(&[(3, 0), (7, 0), (1, 1), (4, 2), (9, 1)]);
  let configuration = match fewer {
    Fewer::Configuration(configuration) => configuration,
    Fewer::Skip => 7,
    _ => 3,
  };
  let single = fewer == Fewer::Single;
  writer.put(&[(1, u64::from(single)), (5, configuration)]);
  let mut shown = writer.length();
  let mut mark = |writer: &Writer, field: bool| {
    if field {
      shown = writer.length();
    }
  };
  writer.put(&[(5, 0)]);
  let mut additional = true;
  if configuration != 6 {
    let identified = !matches!(fewer, Fewer::Identifier | Fewer::Coupled);
    writer.put(&[(3, 0), (1, u64::from(identified))]);
    mark(&writer, fewer == Fewer::Identifier);
    if identified {
      writer.put(&[(5, 2)]);
    }
    writer.put(&[(2, 0), (5, 0), (10, 0)]);
    let substreams = match (single, configuration) {
      (true, _) | (false, 5) => 1,
      (false, 0..=2) => 2,
      (false, 3 | 4) => 3,
      _ => 0,
    };
    if !single {
      writer.put(&[(1, 0)]);
    }
    if substreams == 0 {
      let skipped = if fewer == Fewer::Skip { 126 } else { 127 };
      writer.put(&[(7, skipped)]);
      mark(&writer, fewer == Fewer::Skip);
      writer.put(&[(8, 0)].repeat(usize::try_from(skipped).unwrap()));
    }
    for index in 0..substreams {
      let first = index == 0;
      let coupled = !(fewer == Fewer::Coupled && index == 1);
      writer.put(&[(5, if coupled { 7 } else { 1 })]);
      mark(&writer, !coupled);
      let rated = !(first && matches!(fewer, Fewer::Rate | Fewer::Coupled));
      writer.put(&[(2, 0), (1, u64::from(rated))]);
      mark(&writer, first && fewer == Fewer::Rate);
      if rated {
        writer.put(&[(5, 9)]);
      }
      if coupled {
        writer.put(&[(1, 0)]);
      }
      let content = !(first && fewer == Fewer::Content);
      writer.put(&[(1, u64::from(content))]);
      mark(&writer, !content);
      if content {
        let language = !(first && fewer == Fewer::Language);
        writer.put(&[(3, 0), (1, u64::from(language))]);
        mark(&writer, !language);
        if language {
          let tag = if first && fewer == Fewer::Tag { 62 } else { 63 };
          writer.put(&[(6, tag)]);
          mark(&writer, first && fewer == Fewer::Tag);
          writer.put(&[(8, u64::from(b'a'))].repeat(usize::try_from(tag).unwrap()));
        }
      }
    }
    additional = fewer != Fewer::Additional;
    writer.put(&[(1, 0), (1, u64::from(additional))]);
    mark(&writer, !additional);
  }
  if additional {
    let count = if fewer == Fewer::Count { 126 } else { 127 };
    writer.put(&[(7, count)]);
    mark(&writer, fewer == Fewer::Count);
    writer.put(&[(5, 0), (10, 0)].repeat(usize::try_from(count).unwrap()));
  }
  writer.align();
  (writer.bytes(), shown)
}

#[test]
fn a_field_of_part_one_that_takes_fewer_bits_than_its_largest_shows_a_surplus_where_it_is_read() {
  // A presentation of TS 103 190-1's `ac4_dsi()` states no size: its configuration bounds its most bits, and each field
  // that takes fewer bits than its largest takes them from that most, so a packet that holds a byte more than the
  // presentation of its most bits but for that field is malformed where the field is read, its alignment counted, and
  // the presentation itself is parsed (the third review of plan Phase 4, task 5, part 5d). `00 24 01 18 00 40 00 00`
  // is one presentation of one EMDF substream, so the sixth byte, which states the substream's count, shows a ninth
  // byte surplus.
  surplus_at(&[0x00, 0x24, 0x01, 0x18, 0x00, 0x40, 0x00, 0x00, 0x00], 6);
  for fewer in [
    Fewer::Single,
    Fewer::Configuration(0),
    Fewer::Configuration(5),
    Fewer::Configuration(6),
    Fewer::Configuration(7),
    Fewer::Identifier,
    Fewer::Rate,
    Fewer::Coupled,
    Fewer::Content,
    Fewer::Language,
    Fewer::Tag,
    Fewer::Skip,
    Fewer::Additional,
    Fewer::Count,
  ] {
    let (exact, shown) = part_one_fewer(fewer);
    let (ending, mapped) = whole(&exact);
    assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
    assert_eq!(details(&mapped).presentations().len(), 1);
    surplus_at(&[exact, vec![0]].concat(), u64::try_from(shown.div_ceil(8)).unwrap());
  }
}
