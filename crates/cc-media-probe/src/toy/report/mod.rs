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

//! The mapping of a toy walk onto the library's report model (`docs/design/toy-format.md` section 5), as the
//! maintainer chose on 2026-11-29: no type of its own beyond the hidden `Format::Toy`, `Codec::Toy` and
//! `CodecNamespace::ToyCodecCode`.

mod charges;
mod completeness;
mod constants;
mod contents;
mod diagnostics;
mod streams;

pub(crate) use charges::{diagnostic_charge, exact_length_charge, reference_charge, stream_charge, title_charge};
pub(crate) use completeness::{error_record, reason};
pub(crate) use contents::report;
pub(crate) use diagnostics::diagnostic;

#[cfg(test)]
mod tests;
