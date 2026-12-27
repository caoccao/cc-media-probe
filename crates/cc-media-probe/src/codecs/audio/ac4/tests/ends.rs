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

//! ETSI TS 103 190-2 V1.3.1, annex E sections E.5 and E.6: the box's end, which its fields must reach exactly, each
//! presentation's bytes, which bound its fields, a cut, and the work units and retained data that a reading takes
//! (plan sections 7.4 and 7.5).

use super::super::{Ac4Header, Format};
use super::support::{Presentation, details, dsi, limited, offered, version_one, whole, wrap};
use crate::codecs::reading::{Fields, MapHeader, Parser, fits_status, fixture, unstated_work};
use crate::codecs::{Assembled, Assembler, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::{Budget, NoOptionalMemory};
use crate::{Limit, Limits};

#[test]
fn a_box_that_holds_more_than_its_fields_is_malformed() {
  let bytes = [fixture("ac4/specific-box"), vec![0]].concat();
  let (ending, mapped) = whole(&bytes);
  assert_eq!(ending, Assembled::Malformed);
  assert_eq!(details(&mapped).dsi_version(), None);
  // The last presentation's `pres_bytes` shows it before its fields, wherever the deliveries split the box, and a
  // stream keeps the fields before it.
  for split in 0..=bytes.len() {
    for stated in [true, false] {
      let pieces = [&bytes[..split], &bytes[split..]];
      let (ending, _, established) = offered(Framing::Packet, &pieces, stated, &Limits::new());
      assert_eq!(ending, Some(Assembled::Malformed), "{split} {stated}");
      assert!(!established.has_fields(), "{split} {stated}");
    }
  }
  let (ending, _, established) = offered(Framing::Stream, &[&bytes], false, &Limits::new());
  assert_eq!(ending, Some(Assembled::Malformed));
  assert_eq!(established.values.presentation_count, Some(1));
}

#[test]
fn a_presentation_whose_bytes_overrun_the_box_or_its_fields_overrun_its_bytes_is_malformed() {
  let bytes = fixture("ac4/specific-box");
  let (ending, _) = whole(&bytes[..bytes.len().checked_sub(1).unwrap()]);
  assert_eq!(ending, Assembled::Malformed);
  let body = Presentation::default().body();
  // A presentation of version 1 whose `pres_bytes` hold all but the last byte of its fields, or none of them.
  for short in [&body[..body.len().checked_sub(1).unwrap()], &[][..]] {
    let bytes = dsi(2, 1, 2, (0, 0), &[wrap(1, short)]);
    let (ending, _) = whole(&bytes);
    assert_eq!(ending, Assembled::Malformed, "{}", short.len());
    let (ending, _, established) = offered(Framing::Stream, &[&bytes], false, &Limits::new());
    assert_eq!(ending, Some(Assembled::Malformed));
    assert!(established.has_fields());
  }
}

#[test]
fn a_cut_keeps_the_fields_read_and_a_text_only_once_read_whole() {
  let presentation = Presentation {
    alternative: Some((b"Commentary".to_vec(), Vec::new())),
    ..Presentation::default()
  };
  let bytes = version_one(&[presentation]);
  let name = bytes.windows(4).position(|window| window == b"Comm").unwrap();
  let limits = Limits::new();
  let mut budget = Budget::new(&limits);
  let mut assembler = Assembler::<Parser<Ac4Header>>::new((Framing::Packet, Format::ConfigurationBox));
  assert!(assembler.start_packet(&mut budget, Some(bytes.len())));
  assembler.offer(
    &mut budget,
    &mut NoOptionalMemory,
    &bytes[..name.checked_add(4).unwrap()],
    false,
  );
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  let ending = assembler.ending().unwrap().clone();
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }));
  let mapped = assembler
    .established()
    .mapped(&ending, &bytes, &mut Budget::new(&limits), 0)
    .unwrap();
  let [presentation] = details(&mapped).presentations() else {
    panic!()
  };
  assert_eq!(presentation.alternative(), Some(true));
  assert_eq!((presentation.name(), presentation.undecoded_name()), (None, None));
  assert_eq!(presentation.target_count(), None);
  assert!(fits_status(&mapped.details, &ending.status()));
}

#[test]
fn the_box_costs_its_bytes_with_its_skip_areas() {
  let bytes = fixture("ac4/specific-box");
  let work = u64::try_from(bytes.len()).unwrap();
  for framing in [Framing::Packet, Framing::Stream] {
    let (ending, spent, _) = offered(framing, &[&bytes], true, &Limits::new().with_work_units(work));
    assert!(matches!(ending, Some(Assembled::Parsed(_))), "{framing:?}");
    assert_eq!(spent, work);
    let fewer = Limits::new().with_work_units(work.checked_sub(1).unwrap());
    assert!(limited(offered(framing, &[&bytes], true, &fewer).0.as_ref()));
  }
  // A skip area of 300 bytes costs nothing.
  let presentation = Presentation {
    skipped: 300,
    ..Presentation::default()
  };
  let bytes = version_one(&[presentation]);
  let (ending, spent, _) = offered(Framing::Packet, &[&bytes], true, &Limits::new());
  assert!(matches!(ending, Some(Assembled::Parsed(_))));
  assert_eq!(spent, u64::try_from(bytes.len()).unwrap());
}

#[test]
fn more_work_never_fails_or_changes_a_reading() {
  // Every split, in both framing modes, with the packet's length stated or not, of the box, of the box less its last
  // bytes and of the box with a surplus: once a work allowance ends the box otherwise than by the work units, every
  // larger one ends it the same, with the same details and warnings, which fit the ending. Each call reads the box
  // again from its first byte, so three times its bytes suffice.
  for name in ["ac4/specific-box", "ac4/version-zero", "ac4/immersive"] {
    let whole = fixture(name);
    let cut = &whole[..whole.len().saturating_sub(3)];
    let longer = [&whole[..], &[0, 0]].concat();
    for bytes in [whole.as_slice(), cut, &longer] {
      for framing in [Framing::Packet, Framing::Stream] {
        for stated in [true, false] {
          for split in (0..=bytes.len()).step_by(3) {
            let mut first = None;
            for work in 0..=u64::try_from(bytes.len().checked_mul(3).unwrap()).unwrap() {
              let pieces = [&bytes[..split], &bytes[split..]];
              let limits = Limits::new().with_work_units(work);
              let (ending, _, established) = offered(framing, &pieces, stated, &limits);
              let shown = ending.as_ref().map(|ending| {
                let mapped = established
                  .mapped(ending, bytes, &mut Budget::new(&Limits::new()), 0)
                  .unwrap();
                assert!(
                  fits_status(&mapped.details, &ending.status()),
                  "{name} {framing:?} {stated} {split} {work}"
                );
                (mapped.details, mapped.findings)
              });
              match (&first, ending) {
                (None, ending) if limited(ending.as_ref()) => {}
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
fn a_box_that_its_late_length_shows_malformed_ends_so_under_the_work_that_found_it() {
  // The review of revision 203 of plan Phase 4, task 6, part 6b: a call given no more bytes than the last one, once the
  // packet's length comes, still decides what that length shows, so a box less its last byte, in a packet whose length
  // comes with its last piece, is malformed under the work units that one run charges, wherever a delivery cuts it.
  for name in ["ac4/specific-box", "ac4/immersive"] {
    let whole = fixture(name);
    let bytes = &whole[..whole.len() - 1];
    for split in 0..=bytes.len() {
      let pieces = [&bytes[..split], &bytes[split..]];
      let (ending, charged) = unstated_work::<Ac4Header>(Format::ConfigurationBox, &pieces, None);
      assert_eq!(ending, Some(Assembled::Malformed), "{name} {split}");
      assert_eq!(
        unstated_work::<Ac4Header>(Format::ConfigurationBox, &pieces, Some(charged)),
        (ending, charged),
        "{name} {split}"
      );
    }
  }
}

#[test]
fn the_details_charge_their_records_and_texts_to_retained_data() {
  let bytes = fixture("ac4/immersive");
  let (ending, _) = whole(&bytes);
  let Assembled::Parsed(header) = ending.clone() else {
    panic!()
  };
  let mut budget = Budget::new(&Limits::new());
  header.mapped(&ending, &bytes, &mut budget, 0).unwrap();
  let needed = budget.usage().retained_data();
  for retained in [needed.checked_sub(1).unwrap(), 0] {
    let mut budget = Budget::new(&Limits::new().with_retained_data(retained));
    let refused = header.mapped(&ending, &bytes, &mut budget, 0);
    assert_eq!(refused.err(), Some(Limit::RetainedData), "{retained}");
    assert_eq!(budget.usage().retained_data(), 0);
  }
}

#[test]
#[cfg(target_pointer_width = "64")]
fn charges_the_continuation_at_its_size_on_a_64_bit_target() {
  // `docs/design/limits.md` section 8: the header's fields, the summary of the presentations and the byte where the
  // parser stopped.
  assert_eq!(size_of::<Ac4Header>(), super::super::constants::CHARGE);
}

#[test]
fn the_bytes_that_a_packet_holds_show_a_surplus_after_the_fields_whatever_the_work() {
  // TS 103 190-1's `ac4_dsi()` has no size that states its end, so the bytes held past its fields, which a call counts
  // without examining them, show the surplus where its fields end, as a known length does (the fifth review of plan
  // Phase 4, task 5, part 5c): the packet keeps no field whatever the work allowed and the deliveries.
  let bytes = [fixture("ac4/version-zero"), vec![0]].concat();
  let last = bytes.len().checked_sub(1).unwrap();
  for work in 0..=u64::try_from(bytes.len().checked_mul(3).unwrap()).unwrap() {
    let limits = Limits::new().with_work_units(work);
    let whole = offered(Framing::Packet, &[&bytes], false, &limits);
    let held = offered(Framing::Packet, &[&bytes, &[]], false, &limits);
    let split = offered(Framing::Packet, &[&bytes[..last], &bytes[last..]], false, &limits);
    assert_eq!((&whole.0, whole.2), (&held.0, held.2), "{work}");
    assert_eq!((&whole.0, whole.2), (&split.0, split.2), "{work}");
    if work >= 12 {
      assert_eq!(whole.0, Some(Assembled::Malformed), "{work}");
      assert!(!whole.2.has_fields(), "{work}");
    }
  }
}

#[test]
fn a_malformed_stream_is_no_mismatch_of_the_codecs_parameter() {
  // The fuzz target's case: a stream reads the fields whole, then its end shows a surplus. The header is malformed,
  // and no container asks a malformed header for its codecs parameter, so the target finds no mismatch.
  let input = [&[0, 1, 0, 0, 0, 0][..], &fixture("ac4/version-zero"), &[0]].concat();
  let reached = crate::fuzzing_entry_points::ac4_codec(&input);
  assert_eq!(reached.outcome(), "malformed");
}

#[test]
fn a_text_that_the_stop_cuts_costs_no_retained_data() {
  // A cut two bytes into a name of 4,096 bytes keeps no name, so the details need no retained data for it, and mapping
  // them with exactly what they need succeeds (the review of plan Phase 4, task 5, part 5d).
  let presentation = Presentation {
    alternative: Some((vec![b'a'; 4096], Vec::new())),
    ..Presentation::default()
  };
  let bytes = version_one(&[presentation]);
  let name = bytes.windows(4).position(|window| window == b"aaaa").unwrap();
  let limits = Limits::new();
  let mut budget = Budget::new(&limits);
  let mut assembler = Assembler::<Parser<Ac4Header>>::new((Framing::Packet, Format::ConfigurationBox));
  assert!(assembler.start_packet(&mut budget, Some(bytes.len())));
  let cut = &bytes[..name.checked_add(2).unwrap()];
  assembler.offer(&mut budget, &mut NoOptionalMemory, cut, false);
  assembler.finish(&mut budget, &Reason::of_kind(ReasonKind::TruncatedInput));
  let ending = assembler.ending().unwrap().clone();
  assert!(matches!(ending, Assembled::Ended { fields: true, .. }), "{ending:?}");
  let header = *assembler.established();
  let mut budget = Budget::new(&limits);
  header.mapped(&ending, &bytes, &mut budget, 0).unwrap();
  let needed = budget.usage().retained_data();
  assert!(needed < 4096, "{needed}");
  let mut budget = Budget::new(&Limits::new().with_retained_data(needed));
  let mapped = header.mapped(&ending, &bytes, &mut budget, 0).unwrap();
  let [presentation] = details(&mapped).presentations() else {
    panic!()
  };
  assert_eq!((presentation.name(), presentation.undecoded_name()), (None, None));
  let mut budget = Budget::new(&Limits::new().with_retained_data(needed.checked_sub(1).unwrap()));
  assert_eq!(
    header.mapped(&ending, &bytes, &mut budget, 0).err(),
    Some(Limit::RetainedData)
  );
}

#[test]
fn reading_the_details_again_begins_no_record_that_the_parser_did_not() {
  // `00 22 01` is TS 103 190-1's `ac4_dsi()` of one presentation, which the stream's end shows malformed at
  // `n_presentations`, before the parser begins it. The details read the bytes through the parser's stop again without
  // that end, so a record past those that the parser began ends them, and no list outgrows the room reserved and
  // charged for the parser's records (the second review of plan Phase 4, task 5, part 5d).
  let bytes = [0x00, 0x22, 0x01];
  let (ending, _, header) = offered(Framing::Stream, &[&bytes], false, &Limits::new());
  assert_eq!(ending, Some(Assembled::Malformed));
  assert_eq!(header.summary.counts.presentations, 0);
  let mut budget = Budget::new(&Limits::new().with_retained_data(0));
  let lists = header.lists(&bytes, &mut budget).unwrap();
  assert_eq!((lists.presentations.len(), lists.presentations.capacity()), (0, 0));
  let mapped = header.mapped(&Assembled::Malformed, &bytes, &mut budget, 0).unwrap();
  assert_eq!(details(&mapped).presentations(), []);
}
