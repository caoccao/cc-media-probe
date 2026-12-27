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

//! MPEG-1 and MPEG-2 video (plan Phase 4, task 7): the reader of a sequence header with its extensions (ITU-T H.262,
//! sections 6.2.2.1 to 6.2.2.5; the description of ISO/IEC 11172-2), from the start codes of a video sequence's bytes,
//! a packet or a stream of them, or of a container's configuration that holds the headers, and its normalized fields.
//! The bitstream tells MPEG-2, whose sequence header a sequence extension follows at once, from MPEG-1, whatever the
//! container names (the maintainer's choice at plan Phase 4, task 7).

mod constants;
mod map;
mod parser;
mod region;
mod scan;
#[cfg(test)]
mod tests;
mod walk;

pub(crate) use parser::{Format, MpegVideoHeader, Named};
