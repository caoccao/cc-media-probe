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

use super::super::parser::{Format, H266Header};
use super::builders::{
  alike_at, codes, details, display_payload, message, parsed, picture, sequence, slice, stream, supplemental, unit,
  video, whole,
};
use crate::codecs::reading::{Fields, MapHeader, never_hidden, offered};
use crate::codecs::{Assembled, Framing};
use crate::completeness::Reason;
use crate::input::Budget;
use crate::{Limit, Limits};

/// The units of a stream of one set of each kind, both messages and its first slice.
fn units() -> Vec<Vec<u8>> {
  vec![
    video(1),
    sequence(0, 1920),
    picture(0, 0),
    supplemental(&[message(137, &display_payload())]),
    slice(0),
  ]
}

#[test]
fn the_charge_covers_the_state_and_the_rooms_of_its_sets() {
  let mut budget = Budget::new(&Limits::new());
  let mut header = H266Header::initial(Format::ByteStream);
  header.reserve(&mut budget).unwrap();
  let rooms = usize::try_from(budget.working_memory()).unwrap();
  let state = size_of::<H266Header>();
  assert!(state + rooms <= H266Header::CHARGE, "{state} {rooms}");
  assert!(state <= 1_024, "{state}");
  header.release(&mut budget);
  assert_eq!(budget.working_memory(), 0);
}

#[test]
fn sets_beyond_the_rooms_are_counted_with_their_findings() {
  let mut units = vec![sequence(0, 1920)];
  units.extend(std::iter::repeat_n(sequence(1, 1920), 15));
  units.push(sequence(2, 0));
  units.extend(std::iter::repeat_n(video(1), 17));
  units.push(picture(0, 0));
  units.push(slice(0));
  let mapped = parsed(&units);
  let codes = codes(&mapped);
  assert!(
    codes.contains(&"h266.picture_size") && codes.contains(&"h266.omitted_parameter_sets"),
    "{codes:?}"
  );
  let details = details(&mapped);
  assert_eq!(details.omitted_sequence_parameter_sets(), Some(1));
  assert_eq!(details.omitted_video_parameter_sets(), Some(1));
  assert_eq!(
    details.primary_sequence_parameter_set(),
    details.sequence_parameter_sets().first()
  );
}

#[test]
fn a_limit_ends_the_header_whatever_the_deliveries_were() {
  let bytes = stream(&units());
  alike_at(&bytes, 1..bytes.len());
  let singles: Vec<&[u8]> = bytes.chunks(1).collect();
  let limits = Limits::new().with_work_units(60);
  let (ending, walk, _) = offered::<H266Header>(Format::ByteStream, Framing::Stream, None, &singles, &limits);
  let limited = Reason::exhausted(Limit::WorkUnits);
  assert!(matches!(ending, Some(Assembled::Ended { reason, .. }) if reason == limited));
  assert!(walk.picture.is_none());
}

#[test]
fn no_limit_hides_a_fault() {
  let mut damaged = units();
  damaged.insert(3, unit(16, &[0x00]));
  let bytes = stream(&damaged);
  let held: Vec<usize> = (0..bytes.len()).step_by(7).collect();
  let work: Vec<u64> = (0..400).step_by(13).collect();
  assert!(never_hidden::<H266Header>(Format::ByteStream, &bytes, &held, &work) > 0);
}

#[test]
fn a_mapping_that_does_not_fit_is_not_kept_and_leaves_no_charge() {
  let (header, ending) = whole(Framing::Stream, &stream(&units()));
  assert!(matches!(ending, Assembled::Parsed(_)));
  let mut budget = Budget::new(&Limits::new());
  header.mapped(&ending, &[], &mut budget, 0).unwrap();
  let charge = budget.usage().retained_data();
  for retained in [0, charge / 3, charge - 1] {
    let mut budget = Budget::new(&Limits::new().with_retained_data(retained));
    let refused = header.mapped(&ending, &[], &mut budget, 0);
    assert_eq!(refused.err(), Some(Limit::RetainedData), "{retained}");
    assert_eq!(budget.usage().retained_data(), 0, "{retained}");
  }
  let mut budget = Budget::new(&Limits::new().with_retained_data(charge));
  assert!(header.mapped(&ending, &[], &mut budget, 0).is_ok());
}
