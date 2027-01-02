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

//! What the reader and its mapping keep under the budget: the rooms of the walk's sets, the state of a header that a
//! limit ends, and a mapping kept whole or not at all.

use super::super::parser::{Binding, Format, H265Header};
use super::super::storage::Sets;
use super::builders::{SAMPLE, joined, picture, record_of, sample, sequence, slice, stream, video, whole};
use super::support::{details, display_payload, message, supplemental};
use crate::codecs::reading::{Fields, offered, storage};
use crate::codecs::video::parameter_sets::combined;
use crate::codecs::{Assembled, Framing};
use crate::completeness::{Reason, ReasonKind};
use crate::input::Budget;
use crate::{Limit, Limits};

/// The sets of a stream, one of each kind.
fn sets() -> Vec<Vec<u8>> {
  vec![video(), sequence(0, 1920), picture(0, 0)]
}

#[test]
fn the_charge_covers_the_state_and_the_rooms_of_its_sets() {
  let mut budget = Budget::new(&Limits::new());
  let mut header = H265Header::initial(SAMPLE);
  header.reserve(&mut budget).unwrap();
  let rooms = usize::try_from(budget.working_memory()).unwrap();
  let state = size_of::<H265Header>();
  assert!(state + rooms <= H265Header::CHARGE, "{state} {rooms}");
  assert!(state <= 1_024, "{state}");
  // A record's reader keeps no set, and every room goes back whole.
  let mut record = H265Header::initial(Format::ConfigurationRecord(Binding::RecordOnly));
  record.reserve(&mut budget).unwrap();
  assert_eq!(usize::try_from(budget.working_memory()).unwrap(), rooms);
  header.release(&mut budget);
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn a_room_that_the_working_memory_refuses_leaves_no_charge() {
  let mut budget = Budget::new(&Limits::new());
  Sets::default().reserve(&mut budget).unwrap();
  let whole = budget.working_memory();
  for limit in [0, 1, whole / 2, whole - 1] {
    let mut budget = Budget::new(&Limits::new().with_working_memory(limit));
    let mut refused = Sets::default();
    assert_eq!(refused.reserve(&mut budget), Err(Limit::WorkingMemory), "{limit}");
    assert_eq!(
      (budget.working_memory(), refused.sequences.sets().len()),
      (0, 0),
      "{limit}"
    );
  }
}

#[test]
fn sets_beyond_the_rooms_are_counted_with_their_findings() {
  // 17 sequence parameter sets, the last of a picture without samples across, whose finding stands though it is not
  // kept, and 65 picture parameter sets.
  let mut units = vec![video()];
  units.extend(std::iter::repeat_n(sequence(0, 1920), 16));
  units.push(sequence(1, 0));
  units.extend(std::iter::repeat_n(picture(0, 0), 65));
  units.push(slice(0));
  let (header, ending) = whole(Framing::Packet, SAMPLE, &sample(&units));
  assert!(matches!(ending, Assembled::Parsed(_)));
  let sets = &header.sets;
  assert_eq!((sets.sequences.sets().len(), sets.sequences.omitted), (16, 1));
  assert_eq!((sets.pictures.sets().len(), sets.pictures.omitted), (64, 1));
  assert!(sets.sequences.omitted_identifiers.contains(1) && sets.pictures.omitted_identifiers.contains(0));
  let (_, mapped) = joined(Binding::SamplesToo, &record_of(&[]), Some(&sample(&units)));
  let codes = super::support::codes(&mapped);
  assert!(
    codes.contains(&"h265.picture_size") && codes.contains(&"h265.omitted_parameter_sets"),
    "{codes:?}"
  );
  let details = details(&mapped);
  assert_eq!(details.omitted_sequence_parameter_sets(), Some(1));
  assert_eq!(
    (
      details.omitted_picture_parameter_sets(),
      details.primary_sequence_parameter_set()
    ),
    (Some(1), None)
  );
}

#[test]
fn a_limit_that_ends_the_sample_ends_the_header_and_not_the_records_values() {
  let record = record_of(&sets());
  let mut units = sets();
  units.push(slice(0));
  let bytes = sample(&units);
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  // A sample whose work units end within its sets
  let limits = Limits::new().with_work_units(60);
  let (ending, walk, _) = offered::<H265Header>(SAMPLE, Framing::Packet, Some(bytes.len()), &singles, &limits);
  let ending = ending.unwrap();
  let limited = Reason::exhausted(Limit::WorkUnits);
  assert!(
    matches!(&ending, Assembled::Ended { reason, .. } if *reason == limited),
    "{ending:?}"
  );
  let (header, parsed) = whole(
    Framing::Packet,
    Format::ConfigurationRecord(Binding::RecordOnly),
    &record,
  );
  let mut budget = Budget::new(&Limits::new());
  let (state, mapped) = combined(&header, &parsed, &record, Some((&walk, &ending)), &mut budget);
  assert!(
    matches!(&state, Assembled::Ended { reason, fields: true, .. } if *reason == limited),
    "{state:?}"
  );
  assert_eq!(budget.exhausted(), [Limit::WorkUnits]);
  assert!(mapped.unwrap().video.profile.is_some());
  // Damage that kept the first sample from the walk cuts the header short too, and a track without a sample, or whose
  // samples start no access unit, has its record (the review of plan revision 371).
  let walk = H265Header::initial(SAMPLE);
  let truncated = Reason::of_kind(ReasonKind::TruncatedInput);
  let mut beside = |ending| combined(&header, &parsed, &record, Some((&walk, &ending)), &mut budget).0;
  assert_eq!(beside(Assembled::Unreachable).status().reason(), Some(&truncated));
  for packets in [false, true] {
    assert_eq!(beside(Assembled::Absent { packets }), parsed, "{packets}");
  }
  // The header storage ends a byte stream within a set that it holds.
  let bytes = stream(&units);
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  let limits = storage::<H265Header>(20);
  let (ending, walk, _) = offered::<H265Header>(Format::ByteStream, Framing::Stream, None, &singles, &limits);
  let limited = Reason::exhausted(Limit::HeaderBytesPerStream);
  assert!(matches!(ending, Some(Assembled::Ended { reason, .. }) if reason == limited));
  assert!(walk.activation.picture.is_none());
}

#[test]
fn a_mapping_that_does_not_fit_is_not_kept_and_leaves_no_charge() {
  let mut units = sets();
  units.push(supplemental(&[message(137, &display_payload())]));
  units.push(slice(0));
  let record = record_of(&sets());
  let sample = sample(&units);
  let (header, parsed) = whole(
    Framing::Packet,
    Format::ConfigurationRecord(Binding::SamplesToo),
    &record,
  );
  let (walk, ending) = whole(Framing::Packet, SAMPLE, &sample);
  let run = |budget: &mut Budget| combined(&header, &parsed, &record, Some((&walk, &ending)), budget);
  let mut budget = Budget::new(&Limits::new());
  let (state, mapped) = run(&mut budget);
  assert!(matches!(state, Assembled::Parsed(_)) && mapped.is_ok());
  let charge = budget.usage().retained_data();
  for retained in [0, charge / 3, charge - 1] {
    let mut budget = Budget::new(&Limits::new().with_retained_data(retained));
    let (state, mapped) = run(&mut budget);
    assert_eq!(mapped.err(), Some(Limit::RetainedData), "{retained}");
    let kind = match &state {
      Assembled::Ended { reason, .. } => reason.kind().clone(),
      _ => panic!("{state:?}"),
    };
    assert_eq!(
      (kind, budget.usage().retained_data()),
      (ReasonKind::LimitExhausted, 0),
      "{retained}"
    );
  }
  let mut budget = Budget::new(&Limits::new().with_retained_data(charge));
  assert!(run(&mut budget).1.is_ok());
}
