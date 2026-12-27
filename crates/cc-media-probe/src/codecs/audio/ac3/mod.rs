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

//! AC-3 and E-AC-3: syncframes and the two specific boxes. ETSI TS 102 366 sections 4.3 and 4.4, annex D section
//! D.1.2, annex E sections E.1.2, E.1.3.1 and E.2.8, and annex F sections F.4 and F.6.

mod boxes;
mod constants;
mod details;
mod enhanced;
mod layout;
mod map;
mod parser;
mod syntax;
#[cfg(test)]
mod tests;

pub(crate) use parser::{Ac3Header, Format};
