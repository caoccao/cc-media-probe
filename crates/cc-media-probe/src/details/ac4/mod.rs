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

//! Typed details of the AC-4 specific box `dac4`: its decoder specific information with each presentation, substream
//! group, substream and alternative target. ETSI TS 103 190-2 V1.3.1, annex E sections E.5 to E.12, and ETSI TS 103
//! 190-1 V1.4.1, annex E sections E.4 to E.4b.

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod alone;
pub(crate) mod constants;
mod fields;
mod group;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod immersive;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod least;
mod presentation;
mod substream;
mod target;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod unkept;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod validation;
mod values;

pub use fields::Ac4Details;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use fields::Ac4Values;
pub use group::Ac4SubstreamGroup;
pub use presentation::Ac4Presentation;
pub use substream::Ac4Substream;
pub use target::Ac4Target;
pub(crate) use values::{Ac4PresentationValues, Ac4SubstreamGroupValues, Ac4SubstreamValues, Ac4TargetValues};
