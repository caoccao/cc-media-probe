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

//! What the readers of H.264's, H.265's and H.266's parameter sets share (plan Phase 4, tasks 8 and 9; R36): the raw
//! byte sequence payload of a NAL unit, whose emulation prevention the three Recommendations write alike, the fields
//! kept as they are read, the sets that a walk keeps and the links between them, the two messages of the mastering
//! display and the content light level, and the NAL units of the configuration records of ISO/IEC 14496-15.

pub(crate) mod agreement;
mod combine;
pub(crate) mod constants;
pub(crate) mod data_walk;
pub(crate) mod finding;
pub(crate) mod finding_set;
mod header;
pub(crate) mod identifiers;
pub(crate) mod kept;
pub(crate) mod message;
pub(crate) mod normalized;
pub(crate) mod rbsp;
pub(crate) mod reading;
pub(crate) mod record;
pub(crate) mod room;
pub(crate) mod search;
pub(crate) mod signal;
pub(crate) mod source;
#[cfg(test)]
pub(crate) mod tests;

pub(crate) use combine::combined;
pub(crate) use header::{built_from_sets, header_of_sets, joined_from_sets};
