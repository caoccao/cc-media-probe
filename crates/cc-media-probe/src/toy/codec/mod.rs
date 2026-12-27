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

//! The toy codec `TCOD` of `docs/design/toy-format.md` section 3: a pure parser over byte slices that follows the
//! parsing contract of plan section 7.4 (D17), with a header of two units in which the second needs a fact of the
//! first, in two representations. The walker declares its streams and offers their packets to the header assembler
//! (`codecs::Assembler`), which drives the parser (plan Phase 3, task 16).

mod constants;
mod parser;
mod types;

pub(crate) use parser::{ToyCodec, parse};
pub(crate) use types::{Continuation, Input, Representation, framing_of_code};
#[cfg(test)]
pub(crate) use types::{Header, Setup};

#[cfg(test)]
mod tests;
