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

//! The value types of the normalized fields (`api.md` section 6.1).
//!
//! Plan Phase 3, task 10, adds what builds them from what a file stores: a media type that a file declares, the
//! instant of a count from a format's epoch, and the stored bytes of a GUID's registry form. They are compiled in
//! repository builds and fuzzing, whose caller is the values' fuzzing entry point until a format of the published
//! build uses them, as the maintainer chose that day.

mod constants;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod declared_media_type;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod epoch;
mod estimate;
mod floating_point;
mod guid;
mod identifier;
mod media_type;
mod provenance;
mod rational;
mod seconds;
mod size;
mod time_range;
mod utc_time;
#[cfg(feature = "serde")]
mod utc_time_form;
#[cfg(feature = "serde")]
mod value_form;

#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use epoch::{Epoch, TimeUnit};
pub use estimate::{Estimate, EstimateMethod};
pub use floating_point::{FloatingPointValue, FloatingPointWidth};
pub use guid::Guid;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use guid::stored_guid;
pub use identifier::Identifier;
pub use media_type::MediaType;
pub use provenance::Provenance;
pub use rational::Rational;
pub use seconds::Seconds;
pub use size::Size;
pub use time_range::TimeRange;
pub use utc_time::UtcTime;
