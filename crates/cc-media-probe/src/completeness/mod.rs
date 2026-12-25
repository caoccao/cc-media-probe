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

//! What a probe established, what it did not, and why (`api.md` sections 5.3 to 5.5; R23): `Completeness`, the
//! header status of a stream, the statuses, parts and reasons, and the fixed-size `LimitRecord`; and, in repository
//! builds and for fuzzing, the recording that every format's walk shares, from which they are built (`recording`).

#[cfg(feature = "serde")]
mod agreement;
mod constants;
mod feature;
mod header_state;
mod header_status;
#[cfg(feature = "serde")]
mod lookup;
#[cfg(feature = "serde")]
mod omissions;
mod part;
mod part_reason;
mod reason;
mod reason_kind;
mod record;
mod recording;
mod statuses;
mod summary;

#[cfg(feature = "serde")]
pub(crate) use agreement::{Shortfall, shortfalls};
#[cfg(feature = "serde")]
pub(crate) use constants::{COMPANION_LOOKUP_MESSAGE, NAME_UNAVAILABLE, STORAGE_LIMITS};
pub use feature::Feature;
pub use header_state::{HeaderState, Identification};
pub use header_status::HeaderStatus;
#[cfg(feature = "serde")]
pub(crate) use lookup::{fell_short_for, lookup_agrees, recorded_of_companions, refusals_in_order};
#[cfg(feature = "serde")]
pub(crate) use omissions::{
  Stated, can_have_refused_a_companion, headers_of_the_unrequested, lookup_off, of_the_unrequested, omitted_at_least,
  stands_for_an_unrequested, stated_reasons_not_kept, unrequested_not_given,
};
pub use part::Part;
pub use part_reason::PartReason;
#[cfg(feature = "serde")]
pub(crate) use reason::Cause;
pub use reason::Reason;
pub use reason_kind::ReasonKind;
pub use record::LimitRecord;
pub(crate) use record::Omitted;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use recording::Baseline;
pub(crate) use recording::{Shortfalls, insufficient_reason};
pub use statuses::{CompanionStatus, DetectionStatus, DiscoveryStatus, HeadersStatus, SectionStatus, TimingStatus};
pub use summary::Completeness;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use summary::Statuses;
