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

//! The toy container's walker (`docs/design/toy-format.md` section 2.4), written once as `async` code over the
//! internal source (D8): one traversal in file order with an explicit stack, which declares the streams and keeps
//! the titles, the companions, the diagnostics and the reasons that each part that the walk finds fell short, the
//! last two through the recording that every format's walk shares (plan Phase 3, task 13). Its decisions are plain
//! code in `Walk`, and only the reads are in the traversal, which awaits only a read that must wait, as G3.1 approved
//! the I/O spike's walker on that condition.

mod catalog;
#[cfg(feature = "zlib")]
mod compressed;
mod constants;
mod cursor;
mod element_action;
mod findings;
mod identifier_set;
mod keeping;
mod navigation;
mod packets;
mod state;
mod walk;

pub(crate) use findings::FindingKind;
#[cfg(test)]
pub(crate) use state::{Declaration, DeclaredStream};
pub(crate) use state::{KeptStream, StreamHeader, ToyAssembler, Walk};
pub(crate) use walk::walk_file;

#[cfg(test)]
mod tests;
