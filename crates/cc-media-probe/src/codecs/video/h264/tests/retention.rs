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

//! The cases of the review of revision 243: what a record and its first sample establish stands whatever the retained
//! data holds, since the step that joins them settles the header's state and the limit that ended the walk before it
//! keeps anything; a mapping that a limit refuses is kept not at all, leaves no charge and has its limit marked; and
//! the header then says that its fields are lost (`api.md` section 5.4; the maintainer's choice there).

use super::super::candidates::Candidates;
use super::super::source::Source;
use super::super::{Binding, H264Header};
use super::builders::{decoder_sequence, message, parsed, plain_sequence, sequence_unit, slice};
use super::interruptions::{BINDINGS, long_sample, samples, stream_record};
use super::support::{baseline_picture, configuration, details, offered, prefixed, record, unit, units, walked};
use crate::codecs::reading::{MapHeader, Mapped};
use crate::codecs::video::parameter_sets::combined;
use crate::codecs::{Assembled, Framing};
use crate::completeness::{HeaderState, Reason, ReasonKind};
use crate::details::{H264PictureParameterSetDetails, H264SequenceParameterSetDetails};
use crate::input::Budget;
use crate::{Limit, Limits};

/// The retained data that holds every mapping of these tests.
const AMPLE: u64 = 100_000;

/// A sample beside the record, read under `work` work units, with the state that it gives the header and the limits
/// that it marks exhausted where the retained data holds the mapping.
struct Case<'sample> {
  sample: Option<&'sample [u8]>,
  work: u64,
  state: HeaderState,
  marked: &'sample [Limit],
}

impl<'sample> Case<'sample> {
  fn new(sample: Option<&'sample [u8]>, work: u64, state: HeaderState, marked: &'sample [Limit]) -> Self {
    Self {
      sample,
      work,
      state,
      marked,
    }
  }
}

/// The state and the mapping of `stream_record`, of `binding`, beside the walk of `sample` under `work` work units,
/// where a sample is given, joined under `retained` bytes of retained data, with the budget of both.
fn joined_within(
  binding: Binding,
  sample: Option<&[u8]>,
  work: u64,
  retained: u64,
) -> (Assembled<H264Header, ()>, Result<Mapped, Limit>, Budget) {
  let bytes = stream_record();
  let (record_header, record_ending) = parsed(configuration(binding), &bytes);
  let mut budget = Budget::new(&Limits::new().with_work_units(work).with_retained_data(retained));
  let unit = sample.map(|sample| {
    let input = (samples(&record_header), Framing::Packet);
    let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
    let (ending, walk) = walked(&mut budget, input, (sample, &[sample]), true, &truncated);
    (walk, ending.unwrap())
  });
  let unit = unit.as_ref().map(|(walk, ending)| (walk, ending));
  let (state, mapped) = combined(&record_header, &record_ending, &bytes, unit, &mut budget);
  (state, mapped, budget)
}

#[test]
fn the_state_and_the_limit_of_the_walk_stand_whatever_the_retained_data_holds() {
  // The record alone; beside its whole sample; beside one that 20 work units cut before its slice; and beside one whose
  // message names a set that the record lacks, whose bytes read damage the stream, the work units cut after it or not.
  // Under every retained data too small for the mapping, one that holds the sequence parameter sets and not the picture
  // parameter sets among them, nothing is kept and no charge is left, the walk's limit stays marked beside the retained
  // data, a header that is read whole falls short for the retained data, and any other keeps its state and its reason.
  let whole = long_sample();
  let mut data = vec![0xaa; 1_000];
  data.push(0x80);
  let damaged = prefixed(4, &[&message(5), &unit(0, 12, &data), &slice(0)]);
  let ample = 1_000_000;
  let read = HeaderState::Parsed;
  let cases = [
    Case::new(None, ample, read.clone(), &[]),
    Case::new(Some(&whole), ample, read, &[]),
    Case::new(
      Some(&whole),
      20,
      HeaderState::PartiallyParsedForLackOfBytes,
      &[Limit::WorkUnits],
    ),
    Case::new(Some(&damaged), ample, HeaderState::Malformed, &[]),
    Case::new(Some(&damaged), 29, HeaderState::Malformed, &[]),
  ];
  let lost = Reason::exhausted(Limit::RetainedData);
  for binding in BINDINGS.into_iter().take(2) {
    for (index, case) in cases.iter().enumerate() {
      let Case {
        sample,
        work,
        state,
        marked,
      } = case;
      let (settled, mapped, budget) = joined_within(binding, *sample, *work, AMPLE);
      let (status, charge) = (settled.status(), budget.usage().retained_data());
      assert!(mapped.is_ok() && charge > 0, "{binding:?} {index}");
      assert_eq!(
        (status.state(), budget.exhausted().as_slice()),
        (state, *marked),
        "{index}"
      );
      let all = u64::try_from(size_of::<H264SequenceParameterSetDetails>()).unwrap();
      assert!(all < charge, "{index}");
      for retained in (0..charge).step_by(16).chain([all, charge.checked_sub(1).unwrap()]) {
        let (state, mapped, budget) = joined_within(binding, *sample, *work, retained);
        assert_eq!(mapped.err(), Some(Limit::RetainedData), "{index} {retained}");
        assert_eq!(budget.usage().retained_data(), 0, "{index} {retained}");
        let expected = [marked, &[Limit::RetainedData][..]].concat();
        assert!(
          expected.iter().all(|limit| budget.exhausted().contains(limit)),
          "{index}"
        );
        assert_eq!(budget.exhausted().len(), expected.len(), "{index} {retained}");
        if status.is_final() {
          let short = state.status();
          assert_eq!(short.state(), &HeaderState::PartiallyParsedForLackOfBytes, "{index}");
          assert_eq!(short.reason(), Some(&lost), "{index} {retained}");
        } else {
          assert_eq!(state.status(), status, "{index} {retained}");
        }
      }
      let (state, mapped, budget) = joined_within(binding, *sample, *work, charge);
      assert!(mapped.is_ok() && state == settled, "{index}");
      assert_eq!(budget.exhausted(), *marked, "{index}");
    }
  }
}

#[test]
fn a_list_that_the_allocator_refuses_is_marked_and_leaves_no_charge() {
  // The allocator refuses the list of the picture parameter sets once that of the sequence parameter sets is charged
  // and reserved: beside a whole sample the header falls short for the working memory, and beside one that the work
  // units cut it keeps their reason, while each limit is marked and nothing stays charged, as for a record mapped
  // alone.
  let bytes = stream_record();
  let (record_header, record_ending) = parsed(configuration(Binding::RecordOnly), &bytes);
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  let sample = long_sample();
  for (work, reason, marked) in [
    (1_000_000, Limit::WorkingMemory, &[Limit::WorkingMemory][..]),
    (20, Limit::WorkUnits, &[Limit::WorkingMemory, Limit::WorkUnits]),
  ] {
    let mut budget = Budget::new(&Limits::new().with_work_units(work));
    let input = (samples(&record_header), Framing::Packet);
    let (ending, walk) = walked(&mut budget, input, (&sample, &[&sample]), true, &truncated);
    let ending = ending.unwrap();
    budget.refuse_lists_of::<H264PictureParameterSetDetails>();
    let unit = Some((&walk, &ending));
    let (state, mapped) = combined(&record_header, &record_ending, &bytes, unit, &mut budget);
    assert_eq!(mapped.err(), Some(Limit::WorkingMemory));
    assert_eq!(state.status().reason(), Some(&Reason::exhausted(reason)));
    assert_eq!(state.status().state(), &HeaderState::PartiallyParsedForLackOfBytes);
    assert_eq!(
      (budget.usage().retained_data(), budget.exhausted().as_slice()),
      (0, marked)
    );
  }
  let mut budget = Budget::new(&Limits::new());
  budget.refuse_lists_of::<H264PictureParameterSetDetails>();
  let mapped = record_header.mapped(&record_ending, &bytes, &mut budget, 0);
  assert_eq!(mapped.err(), Some(Limit::WorkingMemory));
  assert_eq!(budget.usage().retained_data(), 0);
  assert_eq!(budget.exhausted(), [Limit::WorkingMemory]);
}

#[test]
fn a_profile_that_the_retained_data_cannot_hold_marks_it() {
  // The lists fit, and the last text of the normalized fields, the level's code, does not: the retained data is marked
  // exhausted as for a list, and the lists' charges return.
  let bytes = stream_record();
  let (header, ending) = parsed(configuration(Binding::RecordOnly), &bytes);
  let mut budget = Budget::new(&Limits::new());
  header.mapped(&ending, &bytes, &mut budget, 0).unwrap();
  let charge = budget.usage().retained_data();
  let mut budget = Budget::new(&Limits::new().with_retained_data(charge.checked_sub(1).unwrap()));
  let mapped = header.mapped(&ending, &bytes, &mut budget, 0);
  assert_eq!(mapped.err(), Some(Limit::RetainedData));
  assert_eq!(budget.usage().retained_data(), 0);
  assert_eq!(budget.exhausted(), [Limit::RetainedData]);
}

#[test]
fn the_candidates_read_where_they_lie_are_those_of_the_details() {
  // A record of 31 sequence parameter sets and 255 picture parameter sets, the most that its counts hold, one sequence
  // parameter set of which holds an emulation prevention byte before its identifier, beside a sample with sets of its
  // own: the identifiers read without a list are those that the details' lists give, in their order.
  let escaped = sequence_unit(3, &plain_sequence(7, 0, 0, 120));
  assert_eq!(escaped[1..5], [0x00, 0x00, 0x03, 0x00]);
  let numbered = |count: u32| (0..count).map(|index| index.checked_mul(7).unwrap() % 32);
  let mut sequences: Vec<Vec<u8>> = numbered(30)
    .map(|identifier| sequence_unit(3, &decoder_sequence(identifier, 1, 24)))
    .collect();
  sequences.insert(11, escaped);
  let picture = |identifier, sequence| unit(3, 8, &baseline_picture(identifier, sequence).trailed());
  let pictures: Vec<Vec<u8>> = (0..255_u32)
    .zip(numbered(255))
    .map(|(index, sequence)| picture(index.checked_mul(5).unwrap() % 256, sequence))
    .collect();
  let lists: (Vec<&[u8]>, Vec<&[u8]>) = (
    sequences.iter().map(Vec::as_slice).collect(),
    pictures.iter().map(Vec::as_slice).collect(),
  );
  let bytes = record(100, 0, 40, (&lists.0, &lists.1), &[]);
  let (header, ending) = parsed(configuration(Binding::SamplesToo), &bytes);
  assert!(matches!(ending, Assembled::Parsed(_)), "{ending:?}");
  let own = [sequence_unit(3, &decoder_sequence(3, 1, 24)), picture(9, 3), slice(9)];
  let sample = prefixed(4, &[&own[0], &own[1], &own[2]]);
  let (ending, walk, _) = offered(units(4), Framing::Packet, &sample, &[&sample], true);
  let source = Source {
    record: Some((&header, &bytes)),
    walk: Some(&walk),
    record_missing: false,
  };
  let mut budget = Budget::new(&Limits::new());
  let unit = ending.as_ref().map(|ending| (&walk, ending));
  let (_, mapped) = combined(&header, &Assembled::Parsed(header.clone()), &bytes, unit, &mut budget);
  let mapped = mapped.unwrap();
  let details = details(&mapped);
  let named: Vec<Option<u32>> = details
    .sequence_parameter_sets()
    .iter()
    .map(H264SequenceParameterSetDetails::sequence_parameter_set_identifier)
    .collect();
  assert_eq!((named.len(), named[11]), (32, Some(7)));
  assert_eq!(source.sequence_identifiers().collect::<Vec<_>>(), named);
  let named: Vec<(Option<u32>, Option<u32>)> = details
    .picture_parameter_sets()
    .iter()
    .map(|set| {
      (
        set.picture_parameter_set_identifier(),
        set.sequence_parameter_set_identifier(),
      )
    })
    .collect();
  assert_eq!(named.len(), 256);
  assert_eq!(source.picture_identifiers().collect::<Vec<_>>(), named);
}
