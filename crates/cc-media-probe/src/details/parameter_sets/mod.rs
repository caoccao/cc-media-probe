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

//! What the details of H.264's, H.265's and H.266's parameter sets share (R36): the accessors of their fields, the
//! numbers that the form writes as text, the record of a set's fields, with where it was read where a header has two
//! places for it, the fields that several sets hold alike, the walk over the fields in the order of the syntax, and the
//! links of the first picture's activation among the sets listed.

mod accessors;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod activation;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod constants;
mod decimal;
mod entries;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod groups;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod layout;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod order;
mod origin_record;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod sets;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod signal;
mod stored_record;

pub(crate) use accessors::{entries_accessors, identifier_accessors, stored_accessors};
pub(crate) use decimal::Decimal;
pub(crate) use entries::Entries;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use groups::{ProfileTierLevel, ProfileTierLevelValues, VideoSignal, VideoSignalValues};
pub(crate) use origin_record::origin_record;
pub(crate) use stored_record::{detail_values, record_form, stored_record};
