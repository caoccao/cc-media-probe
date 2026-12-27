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

//! H.266/VVC in its start-code byte stream (plan Phase 4, task 9, part 9c; ITU-T H.266, Annex B), the one representation
//! of it that an approved source describes: its video, sequence and picture parameter sets, as far as they describe the
//! format (sections 7.3.2.3 to 7.3.2.5, 7.3.3 and 7.3.5), with the VUI of ITU-T H.274 (section 7.2), and the two SEI
//! messages that give the mastering display and the content light level; the first picture's activation, which its
//! picture header makes and which gives the primary set or shows the stream damaged; the details that they keep, and the
//! normalized fields of the primary set, or of the candidates that agree.

mod activation;
mod conformance;
mod constants;
mod contents;
mod map;
mod normalized;
mod parser;
mod picture_header;
mod sequence;
mod sets;
#[cfg(test)]
mod tests;
mod timing;
mod tools;
mod unit;
mod usability;
mod walk;

pub(crate) use constants::FINDING_CODES;
pub(crate) use parser::{Format, H266Header};
