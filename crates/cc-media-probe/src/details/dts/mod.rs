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

//! Typed details of a DTS frame's core frame header and first extension substream, or of the DTS specific box. ETSI
//! TS 102 114 V1.6.1, sections 5.4.2, 7.5.2 and 7.5.3, annex E section E.2.2.3.

mod asset;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod constants;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod extension;
mod fields;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod form;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) mod least;
mod presentation;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod record;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod validation;
mod values;

pub use asset::DtsAsset;
pub use fields::DtsDetails;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use fields::DtsValues;
pub use presentation::DtsPresentation;
pub(crate) use values::{DtsAssetValues, DtsPresentationValues};
