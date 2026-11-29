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

//! The toy codec `TCOD` of `docs/design/toy-format.md` section 3: a pure parser over byte slices that follows the
//! parsing contract of plan section 7.4 (D17), with a header of two units in which the second needs a fact of the
//! first, in two representations. The walker declares its streams; the header assembler of plan Phase 3, task 16,
//! offers it their packets.

mod constants;
mod parser;
mod types;

pub(crate) use parser::parse;
pub(crate) use types::{Context, Continuation, Framing, Input, Representation};

#[cfg(test)]
mod tests;
