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

//! The work and the storage of AV1's reader (plan section 7.4, "Bound on repeated work"; `docs/design/limits.md`
//! section 8): the bytes that its fixtures examine, whole and however delivered, a wait at the sequence header that
//! keeps its place, a hold that came reading on with the bytes given before, a stream that holds none of the OBUs that
//! it passes over, and a size that the bytes held, or the leading zeros of a `uvlc()`, show malformed whatever the work
//! allowed.

use super::super::{Av1Header, Format};
use super::support::{main_header, obu};
use crate::codecs::reading::{Fields, Writer, assemble, faulty_from, fixture, read, unstated, unstated_work};
use crate::codecs::{Assembled, Framing};
use crate::{Limit, Limits};

/// The ending of `pieces` of the temporal units `bytes` in `framing`, under `limits`: a packet whose length comes
/// with its last piece, or a stream that ends with them.
fn deliver(framing: Framing, bytes: &[u8], pieces: &[&[u8]], limits: &Limits) -> Option<Assembled<Av1Header, ()>> {
  match framing {
    Framing::Packet => unstated::<Av1Header>(Format::TemporalUnits, pieces, limits).0,
    Framing::Stream => Some(assemble::<Av1Header>(Format::TemporalUnits, framing, bytes, pieces, limits).0),
  }
}

/// Whether `ending` ended the search with `limit` named.
fn ended_with(ending: Option<&Assembled<Av1Header, ()>>, limit: &Limit) -> bool {
  matches!(ending, Some(Assembled::Ended { reason, .. }) if reason.limit() == Some(limit))
}

#[test]
fn a_header_examines_its_obu_headers_and_its_fields_and_once_more_its_own_header_after_a_wait() {
  // `docs/design/limits.md` section 8: the temporal delimiter's header, the sequence header's and its 23 bytes take 27
  // work units read whole; a delivery that makes a stream, or a packet whose length comes late, wait for the sequence
  // header's bytes reads its OBU header again, two units more. The professional fixture's metadata OBU passes unread.
  for (name, whole, again) in [
    ("av1/temporal-unit", 27, 29),
    ("av1/professional", 38, 41),
    ("av1/still-picture", 9, 11),
  ] {
    let bytes = fixture(name);
    for framing in [Framing::Packet, Framing::Stream] {
      let at = |work: u64, pieces: &[&[u8]]| deliver(framing, &bytes, pieces, &Limits::new().with_work_units(work));
      assert!(
        matches!(at(whole, &[&bytes]), Some(Assembled::Parsed(_))),
        "{name} {framing:?}"
      );
      assert!(
        ended_with(at(whole - 1, &[&bytes]).as_ref(), &Limit::WorkUnits),
        "{name} {framing:?}"
      );
      for split in 0..=bytes.len() {
        let pieces = [&bytes[..split], &bytes[split..]];
        assert!(
          matches!(at(again, &pieces), Some(Assembled::Parsed(_))),
          "{name} {framing:?} {split}"
        );
      }
    }
  }
}

#[test]
fn a_wait_at_the_sequence_header_keeps_its_place_whatever_the_split() {
  // The review of revision 202: a sequence header of five bytes, which its fields overrun, alone or after a temporal
  // delimiter, ends alike at every work allowance wherever a delivery after its OBU header cuts it, since a call that
  // waits there for its bytes reads nothing after that header.
  let header = [&[0x0a, 0x05][..], &[0; 5]].concat();
  for bytes in [header.clone(), [&[0x12, 0x00][..], &header].concat()] {
    let payload = bytes.len() - 5;
    for framing in [Framing::Packet, Framing::Stream] {
      for work in 0..=12 {
        let limits = Limits::new().with_work_units(work);
        let endings: Vec<_> = (payload..bytes.len())
          .map(|split| deliver(framing, &bytes, &[&bytes[..split], &bytes[split..]], &limits))
          .collect();
        assert!(
          endings.windows(2).all(|pair| pair[0] == pair[1]),
          "{framing:?} {work}: {endings:?}"
        );
      }
    }
  }
  // As the review found it: five units, the delivery cut after two bytes or after three.
  for framing in [Framing::Packet, Framing::Stream] {
    for split in [2, 3] {
      let pieces = [&header[..split], &header[split..]];
      let ending = deliver(framing, &header, &pieces, &Limits::new().with_work_units(5));
      assert_eq!(ending, Some(Assembled::Malformed), "{framing:?} {split}");
    }
  }
}

/// The ending of `pieces` of a configuration record whose length comes with its last piece, under `work` units where
/// stated, and the work units that it charged.
fn record_work(pieces: &[&[u8]], work: Option<u64>) -> (Option<Assembled<Av1Header, ()>>, u64) {
  unstated_work::<Av1Header>(Format::ConfigurationRecord, pieces, work)
}

#[test]
fn a_hold_that_came_reads_on_with_the_bytes_that_the_last_call_was_given() {
  // The review of revision 203: a record whose length comes late, its first OBU a metadata OBU that fits the record or
  // runs past its end, ends alike under the work units that one run charged, wherever a delivery cuts it, since a call
  // that waited at the OBU's start reads on once its length comes, given no more bytes than before.
  let fixed = [0x81, 0x08, 0x0c, 0x00];
  for (unit, parsed) in [([0x2a, 0x02, 0x00, 0x00], true), ([0x2a, 0x05, 0x00, 0x00], false)] {
    let bytes = [&fixed[..], &unit].concat();
    for split in 0..=bytes.len() {
      let pieces = [&bytes[..split], &bytes[split..]];
      let (ending, charged) = record_work(&pieces, None);
      assert_eq!(
        matches!(ending, Some(Assembled::Parsed(_))),
        parsed,
        "{split}: {ending:?}"
      );
      assert_eq!(parsed, ending != Some(Assembled::Malformed), "{split}: {ending:?}");
      assert_eq!(record_work(&pieces, Some(charged)), (ending, charged), "{split}");
    }
    // As the review found it: the delivery cut after six bytes, eight units, which read the OBU's header twice.
    let pieces = [&bytes[..6], &bytes[6..]];
    assert_eq!(record_work(&pieces, Some(8)).1, 8);
    assert!(ended_with(record_work(&pieces, Some(7)).0.as_ref(), &Limit::WorkUnits));
  }
}

#[test]
fn a_stream_holds_none_of_the_units_that_it_passes_over() {
  // A frame of 2,000 bytes before the next temporal unit's sequence header: a stream passes it over as it comes, so 64
  // bytes beside the continuation hold the search, where a packet, which keeps its bytes, could not.
  let header = obu(1, &main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]));
  let frame = [&[0x32, 0xd0, 0x0f][..], &[0; 2000]].concat();
  let bytes = [&[0x12, 0x00][..], &frame, &[0x12, 0x00], &header].concat();
  let limits = Limits::new().with_header_bytes_per_stream(u64::try_from(Av1Header::CHARGE + 64).unwrap());
  let pieces = bytes.chunks(100).collect::<Vec<_>>();
  let (ending, established) = assemble::<Av1Header>(Format::TemporalUnits, Framing::Stream, &bytes, &pieces, &limits);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  assert_eq!(established.kept.values.sequence_profile, Some(0));
}

#[test]
fn a_size_that_its_fields_overrun_is_malformed_whatever_the_work_after_the_profile() {
  // The OBU header, its size and the profile's byte: three units show a size of five bytes too few for a header that
  // is not reduced, whatever the work that the rest of the header would take.
  let payload = main_header(8, &[(1, 0), (1, 0), (2, 0), (1, 0)]);
  let bytes = [&[0x0a, 0x05][..], &payload[..5]].concat();
  for framing in [Framing::Packet, Framing::Stream] {
    for work in [3, 4, 100] {
      let limits = Limits::new().with_work_units(work);
      let (ending, established) = assemble::<Av1Header>(Format::TemporalUnits, framing, &bytes, &[&bytes], &limits);
      assert_eq!(ending, Assembled::Malformed, "{framing:?} {work}");
      assert!(established.has_fields());
    }
  }
}

#[test]
fn leading_zeros_that_no_value_fits_after_are_malformed_at_the_zero_that_shows_it() {
  // The review of revision 203: a header of 16 bytes whose `num_ticks_per_picture_minus_1` starts with zeros to its end.
  // Its 71 bits through `equal_picture_interval` leave 57, and the rest of the header takes 53 at its fewest beside
  // the trailing one bit, so after two zeros no value of the `uvlc()`, of three bits at least, leaves room: the twelve
  // units through the byte of the second zero end it malformed, rather than reading the zeros to the OBU's end.
  let mut writer = Writer::default();
  writer.put(&[(3, 0), (1, 0), (1, 0), (1, 1), (32, 1), (32, 25), (1, 1)]);
  let mut payload = writer.bytes();
  payload.resize(16, 0);
  let bytes = obu(1, &payload);
  // No wait for the OBU's end hides the fault (the review of revision 253 of plan Phase 4, task 9).
  faulty_from::<Av1Header>(Format::TemporalUnits, &bytes, 12);
  for framing in [Framing::Packet, Framing::Stream] {
    let at = |work: u64| {
      assemble::<Av1Header>(
        Format::TemporalUnits,
        framing,
        &bytes,
        &[&bytes],
        &Limits::new().with_work_units(work),
      )
    };
    let (ending, established) = at(12);
    assert_eq!(ending, Assembled::Malformed, "{framing:?}");
    let values = established.kept.values;
    assert_eq!(
      (
        values.equal_picture_interval,
        values.number_of_ticks_per_picture_minus_one
      ),
      (Some(true), None)
    );
    assert!(ended_with(Some(&at(11).0), &Limit::WorkUnits), "{framing:?}");
  }
  assert_eq!(read::<Av1Header>(Format::TemporalUnits, &bytes).0, Assembled::Malformed);
}

#[test]
fn a_uvlc_whose_width_leaves_too_few_bits_is_malformed_at_its_one_bit() {
  // The review of revision 204: in twenty bytes, the 26 leading zeros leave room, but their one bit, at the 98th bit,
  // gives a width of 53 bits that, beside the 52 of the fields after it and the trailing one bit, pass the 160 bits of
  // the size: the fifteen units through its byte end the header malformed, rather than eighteen through its value bits.
  let mut writer = Writer::default();
  writer.put(&[
    (3, 0),
    (1, 0),
    (1, 0),
    (1, 1),
    (32, 1),
    (32, 25),
    (1, 1),
    (26, 0),
    (1, 1),
  ]);
  let mut payload = writer.bytes();
  payload.resize(20, 0);
  let bytes = obu(1, &payload);
  for framing in [Framing::Packet, Framing::Stream] {
    let at = |work: u64| {
      assemble::<Av1Header>(
        Format::TemporalUnits,
        framing,
        &bytes,
        &[&bytes],
        &Limits::new().with_work_units(work),
      )
    };
    let (ending, established) = at(15);
    assert_eq!(ending, Assembled::Malformed, "{framing:?}");
    assert_eq!(established.kept.values.number_of_ticks_per_picture_minus_one, None);
    assert!(ended_with(Some(&at(14).0), &Limit::WorkUnits), "{framing:?}");
  }
  assert_eq!(read::<Av1Header>(Format::TemporalUnits, &bytes).0, Assembled::Malformed);
}

#[test]
fn an_obu_passed_over_waits_for_the_packet_s_bytes_whatever_the_allowance() {
  // Found at the review of revision 206 of plan Phase 4, task 7: a metadata OBU of 1,000 bytes that a packet does not
  // hold yet, passed over in a call that the allowance cut, waits for the bytes held, so that the 30 units of the
  // temporal delimiter's header, the metadata OBU's and the sequence header's OBU pay for the unit whatever the
  // deliveries, as a packet that holds the OBU does, with the 3 of an OBU header that a delivery cuts read again.
  let unit = fixture("av1/temporal-unit");
  let bytes = [&unit[..2], &[0x2a, 0xe8, 0x07], &[0; 1000], &unit[2..]].concat();
  for split in [3, 5, 40, 500, 1004] {
    let pieces = [&bytes[..split], &bytes[split..]];
    let limits = Limits::new().with_work_units(33);
    let stated = assemble::<Av1Header>(Format::TemporalUnits, Framing::Packet, &bytes, &pieces, &limits).0;
    assert!(matches!(stated, Assembled::Parsed(_)), "{split}: {stated:?}");
    let late = unstated::<Av1Header>(Format::TemporalUnits, &pieces, &limits).0;
    assert!(matches!(late, Some(Assembled::Parsed(_))), "{split}: {late:?}");
  }
}
