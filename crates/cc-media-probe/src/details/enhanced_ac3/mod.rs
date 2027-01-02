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

//! Typed details of an E-AC-3 stream's syncframes or the E-AC-3 specific box. ETSI TS 102 366 annex E sections E.1.2
//! and E.1.3.1 and annex F section F.6.

pub(crate) mod constants;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod extent;
mod fields;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod form;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod record;
mod substream;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod validation;
mod values;

pub use fields::EnhancedAc3Details;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use fields::EnhancedAc3Values;
pub use substream::EnhancedAc3Substream;
pub(crate) use values::EnhancedAc3SubstreamValues;
