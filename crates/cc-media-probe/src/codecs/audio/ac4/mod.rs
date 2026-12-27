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

//! AC-4: the AC-4 specific box `dac4` and its decoder specific information. ETSI TS 103 190-2 V1.3.1, annex E sections
//! E.5 to E.13, and ETSI TS 103 190-1 V1.4.1, annex E sections E.4 to E.4b.

mod constants;
mod details;
mod group;
mod map;
mod most;
mod parser;
mod presentation;
mod reach;
mod sink;
mod string;
mod summary;
mod syntax;
#[cfg(test)]
mod tests;

pub(crate) use parser::{Ac4Header, Format};
pub(crate) use string::codec_string;
