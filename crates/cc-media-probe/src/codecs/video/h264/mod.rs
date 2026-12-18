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

//! H.264/AVC (plan Phase 4, task 8, part 8a): the readers of its three representations, the decoder configuration
//! record, length-prefixed NAL units and the start-code byte stream (ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2,
//! E.1.1, E.1.2 and Annex B; the committed description of ISO/IEC 14496-15, sections 2 and 4), with the details that
//! they keep and the normalized fields of a sole candidate. The rules of activation are part 8b's.

mod constants;
mod details;
mod map;
mod names;
mod parser;
mod picture;
mod prefixed;
mod rbsp;
mod reading;
mod record;
mod sequence;
mod storage;
mod stream;
mod string;
#[cfg(test)]
mod tests;
mod unit;
mod usability;
mod warnings;

pub(crate) use constants::CODEC_STRING_ENTRIES;
pub(crate) use parser::{Binding, Format, H264Header};
pub(crate) use storage::Chroma;
pub(crate) use string::codec_string;
