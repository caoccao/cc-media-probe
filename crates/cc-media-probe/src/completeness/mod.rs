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

//! What a probe established, what it did not, and why (`api.md` sections 5.3 to 5.5; R23): `Completeness`, the
//! header status of a stream, the statuses, parts and reasons, and the fixed-size `LimitRecord`; and, in repository
//! builds and for fuzzing, the recording that every format's walk shares, from which they are built (`recording`).

#[cfg(feature = "serde")]
mod agreement;
mod constants;
#[cfg(feature = "serde")]
mod endings;
mod feature;
mod header_state;
mod header_status;
#[cfg(feature = "serde")]
mod lacking;
#[cfg(feature = "serde")]
mod lookup;
#[cfg(feature = "serde")]
mod omissions;
#[cfg(feature = "serde")]
mod order;
mod part;
mod part_reason;
mod reason;
mod reason_kind;
mod record;
mod recording;
mod statuses;
mod summary;
#[cfg(feature = "serde")]
mod ways;

#[cfg(feature = "serde")]
pub(crate) use agreement::{Shortfall, shortfalls};
#[cfg(feature = "serde")]
pub(crate) use constants::{COMPANION_LOOKUP_MESSAGE, NAME_UNAVAILABLE, SOURCE_FAILED, STORAGE_LIMITS};
#[cfg(all(feature = "serde", cc_media_probe_repository))]
pub(crate) use constants::{DAMAGED_STRUCTURE, END_NOT_OBSERVED, FURTHER_SEGMENTS, TRUNCATED_INPUT};
#[cfg(feature = "serde")]
pub(crate) use endings::Requested;
pub use feature::Feature;
pub use header_state::{HeaderState, Identification};
pub use header_status::HeaderStatus;
#[cfg(feature = "serde")]
pub(crate) use lacking::Lacking;
#[cfg(all(feature = "serde", cc_media_probe_repository))]
pub(crate) use lacking::Missing;
#[cfg(feature = "serde")]
pub(crate) use lookup::{fell_short_for, last_request, lasting_causes, lookup_agrees, tells_of_a_request};
#[cfg(all(feature = "serde", cc_media_probe_repository))]
pub(crate) use omissions::stores;
#[cfg(feature = "serde")]
pub(crate) use omissions::{
  Finder, Stated, StatedReason, can_have_refused, headers_of_the_unrequested, lookup_off, of_the_unrequested,
  omitted_at_least, stands_for_an_unrequested, stated_reasons_not_kept, unrequested_not_given,
};
#[cfg(feature = "serde")]
pub(crate) use order::{Counted, Course, Evidence, Streams, Tries};
pub use part::Part;
pub use part_reason::PartReason;
#[cfg(feature = "serde")]
pub(crate) use reason::Cause;
pub use reason::Reason;
pub use reason_kind::ReasonKind;
pub use record::LimitRecord;
pub(crate) use record::Omitted;
pub(crate) use recording::Baseline;
pub(crate) use recording::{Shortfalls, insufficient_reason};
pub use statuses::{CompanionStatus, DetectionStatus, DiscoveryStatus, HeadersStatus, SectionStatus, TimingStatus};
pub use summary::Completeness;
pub(crate) use summary::Statuses;
#[cfg(feature = "serde")]
pub(crate) use ways::Way;
