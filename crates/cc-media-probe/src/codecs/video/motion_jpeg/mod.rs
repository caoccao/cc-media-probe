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

//! Motion JPEG (plan Phase 4, task 7): the reader of a JPEG image's markers to its frame header (ITU-T T.81, Annex B),
//! as a Matroska block, an ISO or QuickTime sample or an AVI chunk holds it, with the JFIF and OpenDML application
//! segments before it (ITU-T T.871 section 6.3; OpenDML AVI File Format Extensions 1.02, section 7.0), and its
//! normalized fields. QuickTime's Motion-JPEG format B, whose fields hold no markers, is plan Phase 6's.

mod constants;
mod map;
mod parser;
mod reader;
#[cfg(test)]
mod tests;

pub(crate) use parser::{Format, MotionJpegHeader};
