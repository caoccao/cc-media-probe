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

//! The FLAC codec header (RFC 9639; `xiph-flac-in-isobmff` 3.3.2): its parser, which reads the streaminfo metadata
//! block, the FLAC-specific box around it where the ISO binding carries it, and the channel mask of the Vorbis comment
//! block; its mapping to the normalized model; and its typed details (plan Phase 4, task 1).

mod comment;
mod constants;
mod details;
mod finding;
mod map;
mod parser;
mod stream_information;
#[cfg(test)]
mod tests;
mod types;

pub(crate) use constants::MINIMUM_BITS_PER_SAMPLE;
pub(crate) use details::details;
pub(crate) use finding::FlacFinding;
pub(crate) use map::audio_header;
pub(crate) use parser::{FlacCodec, parse};
pub(crate) use types::{Continuation, Input, Representation};
