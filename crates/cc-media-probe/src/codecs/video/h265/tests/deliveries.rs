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

//! The deliveries of a record: the fixture in every split, a malformed record found alike however its bytes come, and a
//! header that a limit cuts.

use super::super::parser::H265Header;
use super::support::{
  MAIN_TEN, RECORD, bare_sequence, codes, details, display_payload, high_dynamic_range, message, packet, picture_set,
  record, sequence_set, supplemental, unit, whole_record,
};
use crate::Limits;
use crate::codecs::reading::{
  Fields, MapHeader, alike_under_limits, assemble, faulty_from, offered, storage, unstated, verify,
};
use crate::codecs::{Assembled, Framing};
use crate::input::Budget;

/// Asserts that every delivery of `bytes`, in two pieces and a byte at a time, in both framings and as a packet whose
/// length comes last, ends as the whole does, with the same fields.
fn alike(bytes: &[u8]) -> Assembled<H265Header, ()> {
  let limits = Limits::new();
  let whole = assemble::<H265Header>(RECORD, Framing::Packet, bytes, &[bytes], &limits);
  let mut deliveries: Vec<Vec<&[u8]>> = (0..=bytes.len())
    .map(|split| vec![&bytes[..split], &bytes[split..]])
    .collect();
  deliveries.push(bytes.chunks(1).collect());
  for pieces in &deliveries {
    for framing in [Framing::Packet, Framing::Stream] {
      let delivered = assemble::<H265Header>(RECORD, framing, bytes, pieces, &limits);
      assert_eq!(
        delivered,
        whole,
        "{framing:?} {} from {}",
        pieces.len(),
        pieces[0].len()
      );
    }
    let (ending, fields) = unstated::<H265Header>(RECORD, pieces, &limits);
    assert_eq!(
      (ending.unwrap(), fields),
      whole,
      "{} from {}",
      pieces.len(),
      pieces[0].len()
    );
  }
  whole.0
}

#[test]
fn the_record_fixture_reads_alike_in_every_delivery() {
  let mapped = verify::<H265Header>(RECORD, "h265/configuration-record");
  assert_eq!(details(&mapped).configuration_arrays().len(), 4);
  assert!(mapped.video.mastering_display.is_some() && mapped.video.frame_rate.is_some());
}

#[test]
fn a_record_ends_alike_however_its_bytes_come() {
  let sequence = sequence_set(MAIN_TEN, high_dynamic_range);
  let whole = whole_record(&sequence);
  assert!(matches!(alike(&whole), Assembled::Parsed(_)));
  // Units that are not read between those that are, and bytes after the record
  let sets = [
    unit(33, &sequence.trailed()),
    unit(33, &bare_sequence(MAIN_TEN).trailed()),
  ];
  let mut layered = sets[0].clone();
  layered[1] |= 0x08;
  let messages = [supplemental(&[message(137, &display_payload())])];
  let arrays: [(u8, &[Vec<u8>]); 5] = [
    (39, &messages),
    (33, &sets),
    (33, &[layered]),
    (0, &[]),
    (34, &[unit(34, &picture_set(3, 1).trailed())]),
  ];
  assert!(matches!(alike(&record(&arrays, &[1, 2, 3, 4])), Assembled::Parsed(_)));
  // Each byte of a whole record changed, whatever it makes of the record
  for place in 0..whole.len() {
    for value in [0x00, 0x01, 0xff] {
      let mut bytes = whole.clone();
      bytes[place] = value;
      alike(&bytes);
      for held in [place + 1, place + 9] {
        for [at_once, singly] in alike_under_limits::<H265Header>(RECORD, &bytes, held.min(bytes.len())) {
          assert_eq!(at_once, singly, "{place} {value} {held}");
        }
      }
    }
  }
}

#[test]
fn a_set_too_short_for_its_syntax_ends_alike_however_its_bytes_come() {
  let sequence = unit(33, &bare_sequence(MAIN_TEN).trailed());
  let short = vec![33 << 1, 2, 0x80];
  let bytes = record(&[(33, &[sequence.clone(), short, sequence]), (34, &[])], &[]);
  assert_eq!(alike(&bytes), Assembled::Malformed);
  assert_eq!(codes(&packet(RECORD, &bytes).1), ["h265.temporal_identifier"]);
  // A record whose end leaves too few bytes for the unit, or for what comes after it, never reads the unit's header.
  let (end, least) = (
    bytes.len(),
    bytes.len() - unit(33, &bare_sequence(MAIN_TEN).trailed()).len() - 5,
  );
  for length in [least - 1, least, least + 1, least + 6, least + 7, end - 1] {
    assert_eq!(alike(&bytes[..length]), Assembled::Malformed, "{length}");
    let warnings = codes(&packet(RECORD, &bytes[..length]).1);
    // The unit after it and the array after that take four and three bytes at their fewest.
    let expected: &[&str] = if length >= least + 7 {
      &["h265.temporal_identifier"]
    } else {
      &[]
    };
    assert_eq!(warnings, expected, "{length}");
  }
}

#[test]
fn a_set_too_short_for_its_syntax_is_no_limits_to_hide() {
  // The case of the review of revision 252, a sequence parameter set of four bytes, here of TemporalId 1 and before an
  // empty array: its header ends 30 bytes into the record, which shows it malformed, and nothing after it is needed,
  // whatever limit keeps it away and however the bytes came before. Without the header's last byte the set may be of
  // another layer, whose syntax is shorter.
  let short = vec![33 << 1, 2, 0x80, 0x80];
  let bytes = record(&[(33, &[short]), (34, &[])], &[]);
  assert_eq!(codes(&packet(RECORD, &bytes).1), ["h265.temporal_identifier"]);
  // Each byte before the fault is examined once, however it comes.
  assert_eq!(faulty_from::<H265Header>(RECORD, &bytes, 30), 30);
}

#[test]
fn no_wait_for_the_rest_of_a_record_hides_a_fault_that_its_bytes_show() {
  let short = vec![33 << 1, 1, 0x80, 0x80];
  // A set of another layer, which is held and not read, of the fewest bytes of a unit
  let layered = vec![33 << 1, 1 << 3 | 1];
  let whole = unit(33, &bare_sequence(MAIN_TEN).trailed());
  // sps_max_sub_layers_minus1 7, which the specification does not allow, in the set's third byte
  let mut forbidden = whole.clone();
  forbidden[2] = 0x0f;
  let filled = |first: &[&Vec<u8>], count: usize| -> Vec<Vec<u8>> {
    let first = first.iter().map(|&set| set.clone());
    first.chain(std::iter::repeat(layered.clone())).take(count).collect()
  };
  // The case of the review of revision 253: beside 255 units the count's first byte needs the least of none, and beside
  // 256 the second one waits for the 1,026 bytes that the count then takes at its fewest, while the first set's header
  // ends at the 30th.
  for count in [255, 256, 700] {
    let bytes = record(&[(33, &filled(&[&short], count))], &[]);
    assert_eq!(faulty_from::<H265Header>(RECORD, &bytes, 30), 30, "{count}");
    // A set malformed within its fields, held whole, before the bytes of the others
    let bytes = record(&[(33, &filled(&[&forbidden], count))], &[]);
    faulty_from::<H265Header>(RECORD, &bytes, 28 + forbidden.len());
    // A set after one that is read
    let bytes = record(&[(33, &filled(&[&whole, &short], count))], &[]);
    faulty_from::<H265Header>(RECORD, &bytes, 28 + whole.len() + 4);
    // A unit of another type than its array's, which the first byte of its header shows
    let bytes = record(&[(33, &filled(&[&layered, &vec![34 << 1, 1]], count))], &[]);
    faulty_from::<H265Header>(RECORD, &bytes, 28 + layered.len() + 3);
  }
  // The headers of the arrays after the first set's, 762 bytes of them
  let sets = [short];
  let mut arrays: Vec<(u8, &[Vec<u8>])> = vec![(33, &sets)];
  arrays.resize(255, (34, &[]));
  faulty_from::<H265Header>(RECORD, &record(&arrays, &[]), 30);
}

#[test]
fn a_last_call_that_finds_no_fault_leaves_no_work_that_it_took_to_other_streams() {
  // The case of the review of revision 254: 256 units, whose count's second byte waits for the 1,026 bytes that they
  // take at their fewest, after 25 bytes read, which a stream releases; the header storage ends the record there, and
  // the last call reads the bytes held, each once, and finds no fault.
  let layered = vec![33 << 1, 1 << 3 | 1];
  let bytes = record(&[(33, &vec![layered; 256])], &[]);
  for held in [26, 400, 1_000] {
    for (framing, read) in [(Framing::Packet, held), (Framing::Stream, 25 + held)] {
      for pieces in [
        &[&bytes[..held], &bytes[held..]][..],
        &bytes.chunks(1).collect::<Vec<_>>(),
      ] {
        let (ending, _, work) = offered::<H265Header>(RECORD, framing, None, pieces, &storage::<H265Header>(held));
        assert!(matches!(ending, Some(Assembled::Ended { .. })), "{held} {ending:?}");
        assert_eq!(
          work,
          u64::try_from(read).unwrap(),
          "{held} {framing:?} {}",
          pieces.len()
        );
      }
    }
  }
  // The review's own numbers, a packet of which the storage holds 1,026 bytes
  let pieces = [&bytes[..1_026], &bytes[1_026..]];
  let limits = storage::<H265Header>(1_026);
  let (_, _, work) = offered::<H265Header>(RECORD, Framing::Packet, None, &pieces, &limits);
  assert_eq!(work, 1_026);
}

#[test]
fn an_array_whose_count_fails_keeps_the_warning_of_its_reserved_bit() {
  // The review's case, an array of 256 units at the record's end, whose count's first byte shows that no unit fits, and
  // so does 0xff; and one after an array that is read whole, of one unit, which its count's last byte shows, so that the
  // details keep the header read whole
  let first = record(&[(33, &[])], &[]);
  let second = record(&[(34, &[]), (33, &[])], &[]);
  for (start, count, kept) in [(&first, [1, 0], 0), (&first, [0xff, 0], 0), (&second, [0, 1], 2)] {
    let mut bytes = start.clone();
    let place = bytes.len() - 3;
    bytes[place..].copy_from_slice(&[0xe1, count[0], count[1]]);
    assert_eq!(alike(&bytes), Assembled::Malformed);
    let mapped = packet(RECORD, &bytes).1;
    assert_eq!(codes(&mapped), ["h265_configuration.reserved_bits"], "{count:?}");
    assert_eq!(details(&mapped).configuration_arrays().len(), kept, "{count:?}");
    // The same array with a reserved bit of 0 warns of nothing.
    bytes[place] = 0xa1;
    assert_eq!(alike(&bytes), Assembled::Malformed);
    assert_eq!(codes(&packet(RECORD, &bytes).1), [""; 0], "{count:?}");
  }
}

#[test]
fn every_cut_record_keeps_what_its_bytes_hold() {
  let whole = whole_record(&sequence_set(MAIN_TEN, high_dynamic_range));
  for length in 1..whole.len() {
    // The end of a packet shows a record that lacks bytes malformed; a limit cuts it.
    assert_eq!(packet(RECORD, &whole[..length]).0, Assembled::Malformed, "{length}");
    let limit = u64::try_from(H265Header::CHARGE + length).unwrap();
    let limits = Limits::new().with_header_bytes_per_stream(limit);
    let run = |pieces: &[&[u8]]| assemble::<H265Header>(RECORD, Framing::Packet, &whole, pieces, &limits);
    let (ending, fields) = run(&[&whole]);
    assert!(
      matches!(ending, Assembled::Ended { fields: true, .. }),
      "{length} {ending:?}"
    );
    assert_eq!(
      run(&whole.chunks(1).collect::<Vec<_>>()),
      (ending.clone(), fields.clone()),
      "{length}"
    );
    let mut budget = Budget::new(&Limits::new());
    let mapped = fields.mapped(&ending, &whole, &mut budget, 0).unwrap();
    assert!(details(&mapped).fits_status(&ending.status()), "{length}");
    assert_eq!(mapped.video, crate::codecs::VideoHeader::default(), "{length}");
  }
}

#[test]
fn a_first_byte_that_shows_the_record_malformed_is_no_limits_to_hide() {
  let sequence = bare_sequence(MAIN_TEN);
  let whole = record(&[(33, &[unit(33, &sequence.trailed())]), (0, &[])], &[]);
  // The high byte of the array's count of units and of the unit's length, each beyond the record, forbidden_zero_bit
  // and another nal_unit_type in the first byte of the unit's header, and nuh_temporal_id_plus1 0 in its second.
  let cases = [(24, 1), (26, 1), (28, 0x42 | 0x80), (28, 0x44), (29, 0)];
  for (place, value) in cases {
    let mut bytes = whole.clone();
    bytes[place] = value;
    // The header allowance holds the byte and none after it.
    let limits = holding(place + 1);
    let run =
      |pieces: &[&[u8]], limits: &Limits| assemble::<H265Header>(RECORD, Framing::Packet, &bytes, pieces, limits);
    let ending = run(&[&bytes], &Limits::new());
    assert_eq!(ending.0, Assembled::Malformed, "{place}");
    let singles: Vec<&[u8]> = bytes.chunks(1).collect();
    for pieces in [&[bytes.as_slice()][..], &[&bytes[..place], &bytes[place..]], &singles] {
      assert_eq!(run(pieces, &limits), ending, "{place} {}", pieces.len());
      // The work units reach the byte and none after it: each byte before it was examined once.
      let work = Limits::new().with_work_units(u64::try_from(place + 1).unwrap());
      assert_eq!(run(pieces, &work), ending, "{place} {}", pieces.len());
    }
    // One byte less leaves the limit.
    let cut = run(&singles, &holding(place)).0;
    assert!(
      matches!(&cut, Assembled::Ended { reason, .. } if reason.limit() == Some(&crate::Limit::HeaderBytesPerStream)),
      "{place} {cut:?}"
    );
    // A packet whose length comes last and a stream find the header's faults, which need no end, in the same place.
    if place >= 28 {
      for ending in [
        unstated::<H265Header>(RECORD, &singles, &Limits::new()).0,
        Some(assemble::<H265Header>(RECORD, Framing::Stream, &bytes, &singles, &limits).0),
      ] {
        assert_eq!(ending, Some(Assembled::Malformed), "{place}");
      }
    }
  }
}

/// The limits whose header allowance holds `bytes` bytes of a stream.
fn holding(bytes: usize) -> Limits {
  let held = H265Header::CHARGE.checked_add(bytes).unwrap();
  Limits::new().with_header_bytes_per_stream(u64::try_from(held).unwrap())
}

#[test]
fn every_delivery_examines_each_byte_once() {
  let whole = whole_record(&sequence_set(MAIN_TEN, high_dynamic_range));
  let singles: Vec<&[u8]> = whole.chunks(1).collect();
  let units = u64::try_from(whole.len()).unwrap();
  let parses = |framing, pieces: &[&[u8]], units| {
    let limits = Limits::new().with_work_units(units);
    let ending = assemble::<H265Header>(RECORD, framing, &whole, pieces, &limits).0;
    matches!(ending, Assembled::Parsed(_))
  };
  for framing in [Framing::Packet, Framing::Stream] {
    for pieces in [&[whole.as_slice()][..], &singles] {
      assert!(parses(framing, pieces, units), "{framing:?} {}", pieces.len());
      assert!(!parses(framing, pieces, units - 1), "{framing:?} {}", pieces.len());
    }
  }
}

#[test]
fn the_continuation_fits_its_charge() {
  assert!(
    size_of::<H265Header>() <= H265Header::CHARGE,
    "{}",
    size_of::<H265Header>()
  );
}

#[test]
fn a_count_that_no_header_storage_holds_ends_at_the_limit_where_the_end_is_not_known() {
  let mut bytes = whole_record(&bare_sequence(MAIN_TEN));
  bytes[24] = 0xff;
  // The 65,281 units take 261,124 bytes at their fewest, which the packet's known end shows malformed, and so does the
  // stream's end once it comes; before it, they need more than a smaller limit holds, and where that comes first, the
  // bytes held show no fault.
  let run =
    |framing, limits: &Limits| assemble::<H265Header>(RECORD, framing, &bytes, &[&bytes[..60], &bytes[60..]], limits).0;
  for limits in [Limits::new(), holding(200_000), holding(26)] {
    assert_eq!(run(Framing::Packet, &limits), Assembled::Malformed);
  }
  for limits in [Limits::new(), holding(200_000)] {
    assert_eq!(run(Framing::Stream, &limits), Assembled::Malformed);
  }
  let ended = run(Framing::Stream, &holding(26));
  assert!(
    matches!(&ended, Assembled::Ended { reason, .. } if reason.limit() == Some(&crate::Limit::HeaderBytesPerStream)),
    "{ended:?}"
  );
}
