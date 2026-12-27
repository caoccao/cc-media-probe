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

//! The owner of an entry of the typed details and its stream (`api.md` section 11.3; `json-output.md` section 8):
//! `stream` is the owner's index exactly when the owner is a stream, so a conflict, an observed bound and an exact
//! value never name two entities, as the review of the third slice's first part found. A report checks that every
//! owner names one of its entities, and observations that they name none, since no entity is known before an
//! inventory.

use super::{Conflict, ExactValue, ObservedBound, SharedDetails};
use crate::model::{EntityKind, EntityLocation};

/// The owners of the entries of a detail record: its conflicts, its observed bounds and its exact values.
pub(crate) fn detail_owners(details: &dyn SharedDetails) -> impl Iterator<Item = &EntityLocation> {
  details
    .conflicts()
    .iter()
    .filter_map(Conflict::owner)
    .chain(details.observed_lower_bounds().iter().filter_map(ObservedBound::owner))
    .chain(details.exact_values().iter().filter_map(ExactValue::owner))
}

/// The stream that an entry names: its owner's index when the owner is a stream, and none otherwise.
fn owner_stream(owner: Option<&EntityLocation>) -> Option<usize> {
  owner
    .filter(|owner| matches!(owner.kind(), EntityKind::Stream))
    .map(EntityLocation::index)
}

/// Whether the entry's `stream` is its owner's index exactly when the owner is a stream.
pub(super) fn check_owner(owner: Option<&EntityLocation>, stream: Option<usize>) -> Result<(), &'static str> {
  if stream == owner_stream(owner) {
    Ok(())
  } else {
    Err(super::constants::OWNER_STREAM_MESSAGE)
  }
}
