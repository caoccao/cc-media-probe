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

//! DV (plan Phase 4, task 7): the reader of a DV frame's DIF header block and of the video and audio auxiliary packs of
//! its first DIF sequence (`iec-61834-2.md`, the description of IEC 61834-2, with SMPTE ST 314 and US 5,907,444; RFC
//! 6469 section 2.1), as an ISO or QuickTime sample, an AVI chunk or a raw stream holds it, and its normalized fields,
//! the video's with the audio embedded in it.

mod constants;
mod map;
mod parser;
mod reader;
#[cfg(test)]
mod tests;

pub(crate) use parser::{DvHeader, Format};
