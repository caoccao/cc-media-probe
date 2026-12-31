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

//! EBML under Matroska (RFC 8794; plan Phase 5, task 1), over bytes that the walk has read: nothing here reads the
//! input, so the segment walk gives each header, value and checksum its bytes, and the family's
//! fuzz target gives them from memory.
//!
//! - `header`: an element's header, its ID and its size.
//! - `value`: the value of an element's data, by its row of the schema.
//! - `checksum`: the `CRC-32` element, checked as the walk reads what it covers.
//! - `element`: what the walk finds at a position, and `open`, a master element that it is inside.
//! - `document`: what a document's header says of the elements behind it, and what the documents break of its rules.
//! - `navigator`: the place of the walk among those, which goes on past damage as the maintainer chose.

mod checksum;
pub(super) mod constants;
mod document;
mod element;
mod header;
mod navigator;
mod open;
mod value;

#[cfg(test)]
mod tests;

pub(crate) use checksum::Verdict;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use document::Breaches;
pub(crate) use element::{Closed, Damaged, Element, Ignored, IgnoredCause, Next, Step};
pub(crate) use header::Damage;
pub(crate) use header::ElementHeader;
pub(super) use header::{HeaderStop, big_endian};
pub(crate) use navigator::Navigator;
pub(crate) use value::{Value, read_value};
pub(super) use value::{ValueFault, before_null, can_hold, stored_value};
