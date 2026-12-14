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

//! The work units of the walk (plan section 7.4): the audio passed over costs none in either framing mode, and the
//! bytes of a header that a stream reads again after a cut are paid each time, as the review of revision 180 asked.

use super::super::super::record::{Fields, Parser};
use super::super::super::tests::{assemble, fixture};
use super::super::{Ac3Header, Format};
use super::support::changed;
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
) -> (Option<Assembled<Ac3Header, ()>>, u64, Ac3Header) {
  let mut budget = Budget::new(limits);
  let mut assembler = Assembler::<Parser<Ac3Header>>::new((framing, format));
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

/// Whether the details of `established` fit the status of `ending`, as the details' reader requires.
fn fits(ending: &Assembled<Ac3Header, ()>, established: &Ac3Header, bytes: &[u8]) -> bool {
  let mapped = established
    .mapped(ending, bytes, &mut Budget::new(&Limits::new()), 0)
    .unwrap();
  mapped.details.fits_status(&ending.status())
}

/// Whether `ending` is the end of the work units.
fn exhausted(ending: Option<&Assembled<Ac3Header, ()>>) -> bool {
  matches!(ending, Some(Assembled::Ended { reason, .. }) if reason.limit() == Some(&Limit::WorkUnits))
}

/// An access unit of the independent substream 0 of `enhanced-ac3/dependent` and a dependent substream of 8 bytes,
/// which its header of `compr` without a channel map fills (section E.1.2.2), then the next access unit.
fn filled() -> Vec<u8> {
  let unit = fixture("enhanced-ac3/dependent");
  let dependent = [0x0b, 0x77, 0x40, 0x03, 0x34, 0x86, 0x20, 0x00];
  [&unit[..32], &dependent, &unit[..32]].concat()
}

#[test]
fn the_audio_passed_over_costs_no_work_in_either_framing_mode() {
  // The headers take 9 bytes, and 14 and 9 bytes.
  for (name, work) in [("enhanced-ac3/stereo", 9), ("enhanced-ac3/dependent", 23)] {
    let bytes = fixture(name);
    for framing in [Framing::Packet, Framing::Stream] {
      let limits = Limits::new().with_work_units(work);
      let (ending, _) = assemble::<Ac3Header>(Format::EnhancedFrames, framing, &bytes, &[&bytes], &limits);
      assert!(matches!(ending, Assembled::Parsed(_)), "{name} {framing:?} {ending:?}");
      let fewer = Limits::new().with_work_units(work - 1);
      let (ending, _) = assemble::<Ac3Header>(Format::EnhancedFrames, framing, &bytes, &[&bytes], &fewer);
      assert!(
        matches!(&ending, Assembled::Ended { reason, .. } if reason.limit() == Some(&Limit::WorkUnits)),
        "{name} {framing:?} {ending:?}"
      );
    }
  }
}

#[test]
fn audio_that_arrives_later_costs_no_work_either() {
  // A packet resumes after the header whose audio it lacks, or at the next syncframe; a stream holds no audio. A cut
  // inside the audio of either syncframe needs no further work, with the packet's length stated or not.
  let unit = fixture("enhanced-ac3/dependent");
  let limits = Limits::new().with_work_units(23);
  for framing in [Framing::Packet, Framing::Stream] {
    for split in (14..=32).chain(41..=64) {
      for stated in [true, false] {
        let (ending, work, _) = offered(
          Format::EnhancedFrames,
          framing,
          &[&unit[..split], &unit[split..]],
          stated,
          &limits,
        );
        assert!(
          matches!(ending, Some(Assembled::Parsed(_))),
          "{framing:?} {split} {stated} {ending:?}"
        );
        assert_eq!(work, 23, "{framing:?} {split} {stated}");
      }
    }
  }
}

#[test]
fn the_end_of_a_specific_box_of_unknown_length_needs_no_more_work() {
  // An empty last piece states the end of the three bytes paid for.
  let bytes = fixture("ac3/specific-box");
  let limits = Limits::new().with_work_units(3);
  let (ending, work, _) = offered(Format::Ac3Box, Framing::Packet, &[&bytes, &[]], false, &limits);
  assert!(matches!(ending, Some(Assembled::Parsed(_))), "{ending:?}");
  assert_eq!(work, 3);
  // A surplus that comes after the box keeps none of its fields, as where `at_most` shows it before them, whatever
  // the work allowed (the maintainer's choice at the third review of plan Phase 4, task 5, part 5b).
  let mut surplus = bytes.clone();
  surplus.push(0);
  for pieces in [[&bytes[..], &surplus[3..]], [&surplus[..], &[]]] {
    for work in 3..=5 {
      let limits = Limits::new().with_work_units(work);
      let (ending, _, established) = offered(Format::Ac3Box, Framing::Packet, &pieces, false, &limits);
      assert_eq!(ending, Some(Assembled::Malformed), "{work} {}", pieces[0].len());
      assert_eq!(established, Ac3Header::initial(Format::Ac3Box), "{work}");
    }
  }
}

#[test]
fn a_stream_pays_for_the_bytes_of_a_header_that_it_reads_again() {
  // The review of revision 180 delivered 38 bytes, which established both substreams' fields while charging only the
  // 14 bytes of the first header, as 32 bytes do: the 6 bytes read of the second are paid as well.
  let unit = fixture("enhanced-ac3/dependent");
  let charged = |count: usize| {
    let mut budget = Budget::new(&Limits::new());
    let mut assembler = Assembler::<Parser<Ac3Header>>::new((Framing::Stream, Format::EnhancedFrames));
    assert!(assembler.start_packet(&mut budget, None));
    assert!(assembler.offer(&mut budget, &mut NoOptionalMemory, &unit[..count], false));
    (budget.usage().work_units(), assembler.established().filled().len())
  };
  assert_eq!(charged(32), (14, 1));
  assert_eq!(charged(38), (20, 2));
}

#[test]
fn more_work_never_fails_or_changes_a_parse() {
  // The review of revision 181 split the dependent fixture at byte 38: a packet parsed with 29 to 37 work units, failed
  // with 38 to 44 and parsed again with 45, since a call that the allowance did not cut resumed at the header before
  // the one that the delivery cut. Every split of a unit, and of an AC-3 syncframe with a dependent substream after it,
  // ends as the work that first ends it does, with the packet's length stated or not, and each ending's details fit
  // its status, which the review of revision 182 found the details' reader refused after a cut.
  let mut ac3 = fixture("ac3/stereo");
  ac3.resize(256, 0);
  let unit = fixture("enhanced-ac3/dependent");
  for bytes in [unit.clone(), [ac3.as_slice(), &unit[32..]].concat(), filled()] {
    settles(&bytes, |ending| matches!(ending, Assembled::Parsed(_)));
  }
}

/// Every two-piece split of `bytes` in either framing mode, with the packet's length stated or not, under 0 to 48 work
/// units: more work never changes the ending of the least work that ends it, which `settled` holds, and each ending's
/// details fit its status.
fn settles(bytes: &[u8], settled: fn(&Assembled<Ac3Header, ()>) -> bool) {
  for framing in [Framing::Packet, Framing::Stream] {
    for stated in [true, false] {
      for split in 0..=bytes.len() {
        let mut first = None;
        for work in 0..=48 {
          let pieces = [&bytes[..split], &bytes[split..]];
          let limits = Limits::new().with_work_units(work);
          let (ending, _, established) = offered(Format::EnhancedFrames, framing, &pieces, stated, &limits);
          let fitting = ending.as_ref().is_none_or(|ending| fits(ending, &established, bytes));
          assert!(fitting, "{framing:?} {stated} {split} {work}");
          match (&first, ending) {
            (None, Some(Assembled::Ended { .. })) => {}
            (None, ending) => first = Some(ending),
            (Some(expected), ending) => assert_eq!(*expected, ending, "{framing:?} {stated} {split} {work}"),
          }
        }
        assert!(
          matches!(&first, Some(Some(ending)) if settled(ending)),
          "{framing:?} {stated} {split} {first:?}"
        );
      }
    }
  }
}

#[test]
fn a_header_that_fills_its_syncframe_passes_no_audio_over() {
  // The review of revision 182 delivered such a unit whole with 28 work units, the 14 and 8 bytes of the two headers
  // and the 6 that show the next syncframe independent: the call that read the dependent header stopped as one that
  // passed audio over does, and the next call was not made, while a split at byte 40 parsed.
  let bytes = filled();
  for framing in [Framing::Packet, Framing::Stream] {
    for stated in [true, false] {
      for pieces in [&[bytes.as_slice()][..], &[&bytes[..40], &bytes[40..]]] {
        let limits = Limits::new().with_work_units(28);
        let (ending, _, _) = offered(Format::EnhancedFrames, framing, pieces, stated, &limits);
        assert!(
          matches!(ending, Some(Assembled::Parsed(_))),
          "{framing:?} {stated} {} {ending:?}",
          pieces.len()
        );
      }
      let limits = Limits::new().with_work_units(27);
      let (ending, _, _) = offered(Format::EnhancedFrames, framing, &[&bytes], stated, &limits);
      assert!(exhausted(ending.as_ref()), "{framing:?} {stated} {ending:?}");
    }
  }
}

#[test]
fn a_syncframe_past_a_known_end_is_malformed_whatever_the_work() {
  // The review of revision 182 read 9 bytes of `enhanced-ac3/stereo`, whose header states 32 bytes after 6, as lacking
  // work with 6 to 8 work units, though the length that it states already overruns the record's end (plan section
  // 7.4), and likewise a dependent substream. A packet is malformed with the work that shows its `bsid`. A stream
  // learns its end only on the call that holds it, the one at its end for the dependent substream, whose header's 8
  // bytes it pays for again there, as the review of revision 180 asked. The review of revision 183 split the 9 bytes
  // at byte 7 and found the packet malformed with 6 work units, ending for lack of work with 7 to 14 and malformed
  // again with 15, since only the allowance's cut, not the delivery's, decided the overrun: every split now settles.
  let stereo = fixture("enhanced-ac3/stereo");
  let unit = fixture("enhanced-ac3/dependent");
  for bytes in [&stereo[..9], &unit[..40]] {
    settles(bytes, |ending| *ending == Assembled::Malformed);
  }
  for (bytes, packet, stream) in [(&stereo[..9], 6, 9), (&unit[..40], 20, 30)] {
    for (framing, decided) in [(Framing::Packet, packet), (Framing::Stream, stream)] {
      for stated in [true, false] {
        for work in 0..=48 {
          let limits = Limits::new().with_work_units(work);
          let (ending, _, established) = offered(Format::EnhancedFrames, framing, &[bytes], stated, &limits);
          let expected = if work < decided {
            exhausted(ending.as_ref())
          } else {
            ending == Some(Assembled::Malformed)
          };
          assert!(expected, "{} {framing:?} {stated} {work} {ending:?}", bytes.len());
          assert!(fits(&ending.unwrap(), &established, bytes));
        }
      }
    }
  }
}

#[test]
fn a_cut_after_the_fields_of_an_ac3_syncframe_without_a_length_keeps_them() {
  // The review of revision 182 cut, with 8 work units, the bit stream information after `dialnorm` of an AC-3
  // syncframe of a `frmsizecod` past table 4.13 in an E-AC-3 track, and the details' reader refused the fields kept.
  let mut bytes = changed("ac3/stereo", &[(4, 0x3f)]);
  bytes.resize(256, 0);
  for framing in [Framing::Packet, Framing::Stream] {
    for stated in [true, false] {
      let limits = Limits::new().with_work_units(8);
      let (ending, _, established) = offered(Format::EnhancedFrames, framing, &[&bytes], stated, &limits);
      assert!(exhausted(ending.as_ref()), "{framing:?} {stated} {ending:?}");
      assert_eq!(established.filled()[0].dialogue_normalization, Some(31));
      assert!(fits(&ending.unwrap(), &established, &bytes), "{framing:?} {stated}");
    }
  }
}

#[test]
fn a_first_syncframe_out_of_place_costs_only_the_bytes_that_show_it() {
  // The review of revision 183 read the whole header of a first syncframe that is a dependent substream before
  // finding it out of place: the six bytes through `bsid` show it, in either framing mode.
  let dependent = &fixture("enhanced-ac3/dependent")[32..];
  for framing in [Framing::Packet, Framing::Stream] {
    let (ending, work, established) = offered(Format::EnhancedFrames, framing, &[dependent], true, &Limits::new());
    assert_eq!(ending, Some(Assembled::Malformed), "{framing:?}");
    assert_eq!(work, 6, "{framing:?}");
    assert_eq!(established.filled(), []);
  }
}
