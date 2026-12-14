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

//! The work units of the TrueHD reader (plan section 7.4): the MLP sync's bytes are examined, the segments of the
//! access unit after it are passed over for none, and more work never turns a reading into another.

use super::super::super::record::{Fields, Parser};
use super::super::super::tests::fixture;
use super::super::{Format, TrueHdHeader};
use super::support::{Unit, codes};
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limit, Limits};

/// The ending, the work units and the fields of `pieces` of `format`, each piece offered alone, the last ending the
/// packet, with a packet length stated where `stated`.
fn offered(
  format: Format,
  framing: Framing,
  pieces: &[&[u8]],
  stated: bool,
  limits: &Limits,
) -> (Option<Assembled<TrueHdHeader, ()>>, u64, TrueHdHeader) {
  let mut budget = Budget::new(limits);
  let mut assembler = Assembler::<Parser<TrueHdHeader>>::new((framing, format));
  let length = stated.then(|| pieces.iter().map(|piece| piece.len()).sum());
  if assembler.start_packet(&mut budget, length) {
    for (index, piece) in pieces.iter().enumerate() {
      let last = index.saturating_add(1) == pieces.len();
      if !assembler.offer(&mut budget, &mut NoOptionalMemory, piece, last) {
        break;
      }
    }
  }
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  (
    assembler.ending().cloned(),
    budget.usage().work_units(),
    *assembler.established(),
  )
}

#[test]
fn the_segments_after_the_synchronization_cost_no_work() {
  // The MLP syncs take 34, 38 and 46 bytes, and the box its 10.
  for (name, format, work) in [
    ("truehd/stereo", Format::AccessUnits, 34),
    ("truehd/surround", Format::AccessUnits, 38),
    ("truehd/objects", Format::AccessUnits, 46),
    ("truehd/specific-box", Format::ConfigurationBox, 10),
  ] {
    let bytes = fixture(name);
    for framing in [Framing::Packet, Framing::Stream] {
      for stated in [true, false] {
        let limits = Limits::new().with_work_units(work);
        let (ending, spent, _) = offered(format, framing, &[&bytes], stated, &limits);
        assert!(
          matches!(ending, Some(Assembled::Parsed(_))),
          "{name} {framing:?} {stated} {ending:?}"
        );
        assert_eq!(spent, work, "{name} {framing:?} {stated}");
        let fewer = Limits::new().with_work_units(work.saturating_sub(1));
        let (ending, _, _) = offered(format, framing, &[&bytes], stated, &fewer);
        assert!(
          matches!(&ending, Some(Assembled::Ended { reason, .. }) if reason.limit() == Some(&Limit::WorkUnits)),
          "{name} {framing:?} {stated} {ending:?}"
        );
      }
    }
  }
}

#[test]
fn more_work_never_fails_or_changes_a_reading() {
  // Every split, in both framing modes, with the packet's length stated or not, of the record, of the record less its
  // last bytes and of the record with a surplus: once a work allowance ends the record otherwise than by the work
  // units, every larger one ends it the same, with the same details and warnings, which fit the ending, as the third
  // review of part 5b asked of a box with a surplus. A call that a delivery cut inside the MLP sync reads it again
  // from its start, and so does a stream's call at its end, so three times the record's bytes suffice.
  for (name, format) in [
    ("truehd/stereo", Format::AccessUnits),
    ("truehd/objects", Format::AccessUnits),
    ("truehd/specific-box", Format::ConfigurationBox),
  ] {
    let whole = fixture(name);
    let cut = &whole[..whole.len().saturating_sub(3)];
    let longer = [&whole[..], &[0, 0]].concat();
    for bytes in [whole.as_slice(), cut, &longer] {
      for framing in [Framing::Packet, Framing::Stream] {
        for stated in [true, false] {
          for split in 0..=bytes.len() {
            let mut first = None;
            for work in 0..=u64::try_from(bytes.len().checked_mul(3).unwrap()).unwrap() {
              let pieces = [&bytes[..split], &bytes[split..]];
              let limits = Limits::new().with_work_units(work);
              let (ending, _, established) = offered(format, framing, &pieces, stated, &limits);
              let shown = ending.as_ref().map(|ending| {
                let mapped = established
                  .mapped(ending, bytes, &mut Budget::new(&Limits::new()), 0)
                  .unwrap();
                assert!(
                  mapped.details.fits_status(&ending.status()),
                  "{name} {framing:?} {stated} {split} {work}"
                );
                (mapped.details, mapped.findings)
              });
              match (&first, ending) {
                (None, Some(Assembled::Ended { reason, .. })) if reason.limit() == Some(&Limit::WorkUnits) => {}
                (None, ending) => first = Some((ending, shown)),
                (Some(expected), ending) => {
                  assert_eq!(*expected, (ending, shown), "{name} {framing:?} {stated} {split} {work}");
                }
              }
            }
            assert!(first.is_some(), "{name} {framing:?} {stated} {split}");
          }
        }
      }
    }
  }
}

#[test]
fn a_byte_after_the_box_is_malformed_without_more_work() {
  // Once the box is read, only the record's length is left to decide, so a surplus byte that arrives later is
  // malformed whatever work remains, as the AC-3 specific box's is.
  let bytes = fixture("truehd/specific-box");
  let longer = [&bytes[..], &[0]].concat();
  for framing in [Framing::Packet, Framing::Stream] {
    let limits = Limits::new().with_work_units(10);
    for pieces in [&[&longer[..10], &longer[10..]][..], &[longer.as_slice()]] {
      let (ending, _, _) = offered(Format::ConfigurationBox, framing, pieces, false, &limits);
      assert_eq!(ending, Some(Assembled::Malformed), "{framing:?} {}", pieces.len());
    }
  }
}

#[test]
fn the_bytes_after_the_header_need_no_work_wherever_a_delivery_splits_them() {
  // Once the MLP sync, or the box, is read, the record's bytes are only counted: a stream of two units passes over the
  // first's segments, and a box with a surplus is malformed, at the same work wherever the deliveries split after it.
  let stereo = fixture("truehd/stereo");
  let two = [&stereo[..], &stereo[..]].concat();
  let limits = Limits::new().with_work_units(34);
  for split in 34..=two.len() {
    let pieces = [&two[..split], &two[split..]];
    let (ending, spent, _) = offered(Format::AccessUnits, Framing::Stream, &pieces, false, &limits);
    assert!(matches!(ending, Some(Assembled::Parsed(_))), "{split} {ending:?}");
    assert_eq!(spent, 34, "{split}");
  }
  let configuration = fixture("truehd/specific-box");
  let oversized = [&configuration[..], &[0; 20]].concat();
  let limits = Limits::new().with_work_units(10);
  for framing in [Framing::Packet, Framing::Stream] {
    for stated in [true, false] {
      for split in 10..=oversized.len() {
        let pieces = [&oversized[..split], &oversized[split..]];
        let (ending, _, _) = offered(Format::ConfigurationBox, framing, &pieces, stated, &limits);
        assert_eq!(ending, Some(Assembled::Malformed), "{framing:?} {stated} {split}");
      }
    }
  }
}

#[test]
fn a_cut_header_warns_only_of_what_its_fields_establish() {
  // The 8-channel table is known once `flags` is read, at the major sync's 16th byte: before it, a valid unit warns of
  // nothing, and a unit whose two documents read its assignment differently warns from there on.
  let surround = fixture("truehd/surround");
  let mut conflicting = Unit::surround(3, 0x7c).assigned(0, 0, 0x1f);
  conflicting.flags = 0x0800;
  let conflicting = conflicting.bytes();
  for (bytes, from) in [(&surround, None), (&conflicting, Some(16))] {
    for work in 0..=u64::try_from(bytes.len()).unwrap() {
      let limits = Limits::new().with_work_units(work);
      let (ending, _, established) = offered(Format::AccessUnits, Framing::Packet, &[bytes], true, &limits);
      let ending = ending.unwrap();
      let mapped = established
        .mapped(&ending, bytes, &mut Budget::new(&Limits::new()), 0)
        .unwrap();
      let warned = from.is_some_and(|from| work >= from);
      let expected: &[&str] = if warned {
        &["truehd.channel_assignment_table"]
      } else {
        &[]
      };
      assert_eq!(codes(&mapped), expected, "{work}");
    }
  }
}
