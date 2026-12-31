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

//! The codec registry (plan milestone 4D): one table for each namespace of `0.1.0`, which maps a code that a
//! container stores to the codec that it names, each entry with its source (plan section 5.5). An entry is in one of
//! five states: it names a codec, whose header a pair of `0.1.0` parses, or a later release parses, or nothing parses;
//! it is an alias of another entry; a code of another namespace, which the container stores apart, names its codec,
//! as the maintainer chose at plan Phase 4, task 2, with the most support that the codec named there may have, as
//! they chose at its third review; or the configuration that the container stores with it names its codec, as they
//! chose at its first review. Only a code of a codec of plan section 4.2 has an entry, beside the aliases, the codes
//! that point elsewhere and those that their configuration names; any other code takes the fallback, an unknown codec
//! whose raw identifier keeps the code.
//!
//! The registry is compiled in repository builds and for fuzzing, with the values' fuzz target its caller, until a
//! container of the published build reads a code, as the maintainer chose on 2026-12-10.

mod code;
mod constants;
mod entry;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod iso_sample_entry;
mod lookup;
mod matroska;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod mpeg4_object_type;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod quicktime;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod riff_video;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod wave_format;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod wave_subformat;

pub(crate) use code::{Code, matroska_characters};
pub(crate) use constants::LONGEST_MATROSKA_CODE;
pub(crate) use entry::Support;
pub(crate) use lookup::{Found, identify};
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use wave_subformat::wave_format_tag;

#[cfg(any(fuzzing, cc_media_probe_repository))]
#[cfg(test)]
mod tests;
