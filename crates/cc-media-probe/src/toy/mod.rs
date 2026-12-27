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

//! The toy format of `docs/design/toy-format.md`, a tiny container format with a codec of its own, defined by this
//! project to measure and test the input layer, the budget and the header assembler (plan Phase 3, task 5). It is
//! compiled only in repository builds and for fuzzing, as its hidden `Format::Toy` and `Codec::Toy` are, so no
//! published build has it (plan section 7.2).
//!
//! The format's constants, headers and companion names; the codec's parser; detection; the walker, written once as
//! `async` code over the internal source of `input/` (D8); and the mapping onto the report. The fuzz targets
//! `toy` and `toy_codec` of `fuzzing_entry_points` reach the walker and the parser over bytes in memory, and every
//! input of the public API reaches them through a prober with the toy format (plan Phase 3, task 6).

mod codec;
mod constants;
mod detection;
mod element;
mod file_header;
mod identifier;
mod probe;
mod report;
mod walker;

pub(crate) use codec::{Continuation, Input, Representation, ToyCodec, framing_of_code, parse};
#[cfg(test)]
pub(crate) use codec::{Header, Setup};
pub(crate) use constants::{ONE_BYTE_LENGTHS, TWO_BYTE_LENGTHS};
pub(crate) use probe::{detect_format, probe};
pub(crate) use walker::Walk;

#[cfg(test)]
mod tests;
