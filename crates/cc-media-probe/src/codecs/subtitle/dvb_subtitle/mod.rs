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

//! DVB subtitles (plan Phase 4, task 10): the reader of a stream's first page composition segment, with the display
//! definition segment ahead of it (ETSI EN 300 743 V1.6.1), in the segments of a Matroska block or in the data field
//! of a transport stream's PES packets, and its normalized fields.

mod constants;
mod map;
mod parser;
#[cfg(test)]
mod tests;

pub(crate) use parser::{DvbSubtitleHeader, Format, Framed, Pages};
