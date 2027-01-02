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

//! Typed details of an MPEG-1 or MPEG-2 video sequence header with its extensions (ITU-T H.262, sections 6.2.2.1 to
//! 6.2.2.5; the description of ISO/IEC 11172-2, section 2).

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) mod constants;
mod fields;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod form;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod validation;

pub use fields::MpegVideoDetails;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use fields::MpegVideoValues;
