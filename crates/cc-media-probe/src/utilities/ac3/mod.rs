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

//! AC-3 and E-AC-3 syncframe sizes and rates shared by detection and the codec headers. ETSI TS 102 366 sections 4.3,
//! 4.4.1 and 4.4.2, table 4.13, annex E sections E.1.2 and E.1.3.1, and annex F section F.4; `ietf-draft-cellar-codec`
//! sections 3.4.12 and 3.4.13 for AC-3's `bsid` 9 and 10.

pub(crate) mod constants;
mod frame;

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use frame::frame_bytes;
pub(crate) use frame::frame_words;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use frame::{nominal_kilobits, sample_rate};
