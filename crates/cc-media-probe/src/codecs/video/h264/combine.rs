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

//! The step that joins a stream's configuration record with its first access unit, which the maintainer chose at plan
//! Phase 4, task 8: the record is the header, so the stream takes the record's state, and an initialization segment
//! without samples is parsed; the first access unit, read to its first slice's `pic_parameter_set_id`, adds the sets
//! that it holds and the activation, resolved among the record's sets and its own, and can only make the state
//! malformed, where its walk is malformed or its activation damages the stream (`api.md` section 11.5). A record that
//! this version did not read whole stands alone, since the stream's own data follows a record read whole. A container
//! of plan Phases 5, 6 and 13 calls it with the record and the first sample, frame or packet that it reads.

use super::map::source_mapped;
use super::parser::H264Header;
use super::source::Source;
use crate::Limit;
use crate::codecs::Assembled;
use crate::codecs::reading::Mapped;
use crate::input::Budget;

/// The state of a stream's header and its mapping: its configuration record's reader, which ended as `record_ending`
/// after reading `record_bytes`, beside the walk of its first access unit and how that walk ended, where the container
/// read one.
pub(crate) fn combined(
  record: &H264Header,
  record_ending: &Assembled<H264Header, ()>,
  record_bytes: &[u8],
  unit: Option<(&H264Header, &Assembled<H264Header, ()>)>,
  budget: &mut Budget,
) -> Result<(Assembled<H264Header, ()>, Mapped), Limit> {
  let unit = unit.filter(|_| matches!(record_ending, Assembled::Parsed(_)));
  let source = Source {
    record: Some((record, record_bytes)),
    walk: unit.map(|(walk, _)| walk),
    record_missing: false,
  };
  let mut state = if unit.is_some_and(|(_, ending)| *ending == Assembled::Malformed) {
    Assembled::Malformed
  } else {
    record_ending.clone()
  };
  let (mapped, damaged) = source_mapped(&source, &state, budget)?;
  if damaged {
    state = Assembled::Malformed;
  }
  Ok((state, mapped))
}
