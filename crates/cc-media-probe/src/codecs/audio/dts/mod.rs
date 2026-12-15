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

//! DTS: the core frame header and the extension substream header of a frame, and the DTS specific box. ETSI TS 102
//! 114 V1.6.1, sections 5.4.2, 7.4, 7.5.2 and 7.5.3, annex E section E.2.2.3.

mod asset;
mod boxes;
mod constants;
mod core;
mod details;
mod due;
mod extent;
mod layout;
mod map;
mod parser;
mod profile;
mod substream;
#[cfg(test)]
mod tests;
mod walk;

pub(crate) use parser::{DtsHeader, Format};
