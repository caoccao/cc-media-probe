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

//! The budget of a probe (D16, plan section 7.5): `Budget`, its one account; the buffers of working memory, charged
//! before they are reserved, in the three cases of their growth; `Segments`, the list in fixed-size segments;
//! `Room`, what gives back optional memory, `Sparing`, a source's room for a read, and `Rooms`, two that give back
//! in order; `Workspace`, the budget and the room of a conversion; and the text and the lists that the report keeps,
//! charged to the retained data.

mod account;
mod constants;
mod growth;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod limbs;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod lists;
mod room;
mod segments;
mod text;

pub(crate) use account::Budget;
pub(crate) use constants::PART_REASON_CHARGE;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use constants::{
  DIAGNOSTIC_CHARGE, EXACT_INPUT_CHARGE, EXACT_VALUE_CHARGE, POSITION_CHARGE, RAW_CODEC_IDENTIFIER_CHARGE,
  REFERENCE_CHARGE, STREAM_CHARGE, TAG_CHARGE, TAG_SET_CHARGE, UNDECODED_TEXT_CHARGE,
};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use limbs::Workspace;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use lists::Unlisted;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use room::Rooms;
pub(crate) use room::{NoOptionalMemory, Room, Sparing};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use segments::Drain;
pub(crate) use segments::{Cursor, Segments};
#[cfg(all(not(windows), any(fuzzing, cc_media_probe_repository)))]
pub(crate) use text::lossy_length;

#[cfg(test)]
mod tests;
