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

//! The EBML target (`docs/design/test-kit.md` sections 6.2 and 6.3): its entry point, which walks the elements that the
//! input's bytes hold, from the root of a document on, reads each value and checks each `CRC-32`. Until the walk of
//! plan Phase 5's second part reads them from an input, it is the caller of `containers::matroska`'s EBML layer and
//! schema in repository builds and fuzzing, as the maintainer chose of every parser without a container at plan Phase
//! 4, task 1.
//!
//! What the walk finds is held to the bytes themselves (`Walked`): an element's ID is that of the bytes at its
//! position, it lies inside the one that holds it and starts where the one before it ended, a text is what its data
//! begin with, and a checksum that covers bytes read without a gap says of them what a sum over the whole slice says.
//! What the documents say of themselves and break is held to a model of its own (`Documents`). Anything else is a
//! `mismatch`, as the readers' target's are.

mod constants;
mod documents;
mod entry;
mod walked;

pub use entry::ebml;

#[cfg(test)]
mod tests;
