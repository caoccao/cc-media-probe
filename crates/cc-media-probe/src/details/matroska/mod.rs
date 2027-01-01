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

//! The first segment of a Matroska or WebM document (RFC 9559 sections 5.1 and 23.2).

#[cfg(all(feature = "serde", cc_media_probe_repository))]
mod consistency;
#[cfg(feature = "serde")]
mod constants;
mod duration;
mod flags;
#[cfg(feature = "serde")]
mod form;
mod segment;
mod track;
mod version_note;

pub(crate) use duration::{rate_of_bytes, seconds_of_ticks};
pub use segment::{FurtherSegment, LinkedSegment, MatroskaDetails};
pub use track::MatroskaTrackDetails;
pub(crate) use track::kind_of_codec;
pub use version_note::ElementVersionNote;
