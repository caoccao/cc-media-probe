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

//! PGS, the Presentation Graphic Stream (plan Phase 4, task 10): the reader of its first presentation composition
//! segment (`thescorpius-pgs`), in the segments of a Matroska block or a transport stream's packet, or in a file whose
//! segments have a header of their own, and its normalized fields.

mod constants;
mod map;
mod parser;
#[cfg(test)]
mod tests;

pub(crate) use parser::{Format, PgsHeader};
