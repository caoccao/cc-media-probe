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

//! Typed details of an AV1 sequence header OBU (AV1 Bitstream & Decoding Process Specification, version 1.0.0 with
//! Errata 1, sections 5.3 and 5.5), with its operating points, and of the AV1 codec configuration record before it
//! (`aom-av1-isobmff` 2.3).

mod configuration;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod constants;
mod fields;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod form;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) mod layout;
mod operating_point;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) mod rate;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod validation;
mod values;

pub use configuration::Av1CodecConfigurationDetails;
pub use fields::Av1Details;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use fields::Av1Values;
pub use operating_point::Av1OperatingPoint;
pub(crate) use values::{Av1CodecConfigurationValues, Av1OperatingPointValues};
