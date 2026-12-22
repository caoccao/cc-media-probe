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

//! H.264/AVC (plan Phase 4, task 8): the readers of its three representations, the decoder configuration record,
//! length-prefixed NAL units and the start-code byte stream (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, 7.3.3,
//! D.1.2, E.1.1, E.1.2 and Annex B; the committed description of ISO/IEC 14496-15, sections 2 and 4), with the details
//! that they keep (part 8a); and the first picture's activation, resolved among the candidates, which gives the
//! primary set or shows the stream damaged, the candidates' agreement, the record's declared values and the step that
//! joins a record and its first access unit (part 8b; `api.md` section 11.5).

mod activation;
mod agreement;
mod candidates;
mod combine;
mod constants;
mod contents;
mod declared;
mod delays;
mod details;
mod escaping;
mod extension;
mod finding;
mod identifiers;
mod links;
mod map;
mod message;
mod names;
mod normalized;
mod parser;
mod picture;
mod prefixed;
mod rbsp;
mod reading;
mod record;
mod recovery;
mod resolution;
mod sequence;
mod slice;
mod source;
mod storage;
mod stream;
mod string;
mod suffixes;
#[cfg(test)]
mod tests;
mod unit;
mod usability;
mod warnings;

pub(crate) use combine::combined;
pub(crate) use constants::CODEC_STRING_ENTRIES;
pub(crate) use finding::H264Finding;
pub(crate) use parser::{Binding, Format, H264Header};
pub(crate) use string::codec_string;
