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

//! The readers' target (`docs/design/test-kit.md` sections 6.2 and 6.3): its entry point, which runs a script of
//! reads with one of the readers of `utilities` over the input's bytes, or takes the bytes into both CRC-32
//! checksums. Until a format of the published build reads with them, it is the caller of every read in repository
//! builds and fuzzing, as the maintainer chose on 2026-11-30.
//!
//! Each read runs on the reader and, in lockstep, on a model of it, written apart from it to the same specifications:
//! the model indexes the bits of a payload that it unescaped beforehand, as far as the script's reads can reach, where
//! the reader loads one byte at a time and skips as it goes, and builds an integer one byte after another, where the reader converts an array. A
//! value, a short read's total or an invalid code on which the two disagree is a `mismatch`, as the maintainer chose
//! on 2026-11-30, after the review of plan Phase 3, task 9, found that a wrong byte order or a wrong Exp-Golomb value
//! gave the same outcome as the right one.

mod bit_model;
mod bit_reads;
mod byte_model;
mod byte_reads;
mod checksums;
mod compared;
mod constants;
mod entry;
mod script;

pub(crate) use constants::READER_REPRESENTATIONS;
pub use entry::readers;
pub(crate) use script::{has_whole_reads, reads_bytes};

#[cfg(test)]
mod tests;
