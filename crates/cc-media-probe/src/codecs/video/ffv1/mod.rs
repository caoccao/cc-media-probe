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

//! FFV1 (plan Phase 4, task 7): the reader of its parameters (RFC 9043, sections 3.8.1, 4.1 to 4.4), in a version 3
//! configuration record, as Matroska private data, an ISO `glbl` box or an AVI stream format's extra bytes hold it,
//! or at the start of a version 0 or 1 key frame, with the range decoder that codes them, and their normalized fields.

mod constants;
mod details;
mod map;
mod parameters;
mod parser;
mod range;
#[cfg(test)]
mod tests;

pub(crate) use parser::{Ffv1Header, Format};
