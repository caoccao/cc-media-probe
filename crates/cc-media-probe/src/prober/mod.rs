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

//! `Prober` and its options (plan section 7.2; `api.md` sections 4.2 to 4.5): the builder, its blocking methods,
//! the limits and the names of their counters, and the two option enums. The crate root re-exports `Prober`,
//! `Limits` and `Limit`, and `model` the option enums. Repository and fuzz builds also have `requests`, the
//! sections that the caller asked for, which every format's walk reads (plan Phase 3, task 13).
//!
//! The procedure that every entry point ends in connects each input to the internal source in repository and fuzz
//! builds, through `inputs`, and a published build, which reads no input before plan Phase 3, task 18, gives each
//! input back unread, through `unconnected` under the same names.

mod attachment_handling;
mod blocking;
mod builder;
mod constants;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) mod inputs;
mod limit;
mod limits;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod procedure;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod requests;
mod section_request;
#[cfg(not(any(fuzzing, cc_media_probe_repository)))]
pub(crate) mod unconnected;

pub use attachment_handling::AttachmentHandling;
pub use builder::Prober;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use inputs as connect;
pub use limit::Limit;
pub use limits::Limits;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use requests::Requests;
pub use section_request::SectionRequest;
#[cfg(not(any(fuzzing, cc_media_probe_repository)))]
pub(crate) use unconnected as connect;

#[cfg(test)]
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod tests;
