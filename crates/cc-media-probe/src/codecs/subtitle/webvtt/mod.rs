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

//! WebVTT (plan Phase 4, task 10): the reader of the header text that a container carries, in Matroska's private data
//! or in the configuration box `vttC` of an ISO sample entry (WebVTT, section 4.1), and its normalized fields. The
//! header of a file is plan Phase 14's.

mod blocks;
mod constants;
mod map;
mod parser;
mod region;
#[cfg(test)]
mod tests;

pub(crate) use parser::WebVttHeader;
