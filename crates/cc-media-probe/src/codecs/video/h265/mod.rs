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

//! H.265/HEVC (plan Phase 4, task 9, parts 9a and 9b): the readers of its three representations, the decoder
//! configuration record, length-prefixed NAL units and the start-code byte stream (the committed description of ISO/IEC
//! 14496-15, sections 3 and 4; ITU-T H.265, Annex B), with the video, sequence and picture parameter sets that they
//! hold, each read as ITU-T H.265 gives it (sections 7.3.1.2, 7.3.2, 7.3.3 and E.2), and the two SEI messages that give
//! the mastering display and the content light level (sections 7.3.5, D.2.28 and D.2.35); the first picture's
//! activation, which its first slice makes and which gives the primary set or shows the stream damaged; the details
//! that they keep, and the normalized fields of the primary set, of the candidates that agree, or that the record
//! declares.

mod access_unit;
mod activation;
mod conformance;
mod constants;
mod contents;
mod declared;
mod finding;
mod map;
mod message;
mod names;
mod normalized;
mod parser;
mod picture;
mod profile;
mod record;
mod runs;
mod sequence;
mod slice;
mod storage;
#[cfg(test)]
mod tests;
mod unit;
mod usability;
mod video;
mod walk;

pub(crate) use finding::H265Finding;
pub(crate) use parser::{Binding, Format, H265Header};
