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

//! Matroska and WebM (RFC 9559; the WebM Container Guidelines), documents of EBML, the Extensible Binary Meta Language
//! (RFC 8794), a tree of elements that each have an ID, a size and data.
//!
//! - `ebml`: an element's header, the values of its data and its checksum, and the place of a walk among the
//!   elements that it is inside, whatever the elements mean.
//! - `schema`: what the elements are, by the element schema of Matroska and the EBML header.
//! - `reading` and `walk`: the bounded traversal of the first segment and the search for subsequent documents.
//! - `seek`: comparison of the index with the walk and recovery after structural damage.
//! - `staging`: a copy of Info or Tracks while another can still take its place, with its memory.
//! - `information`, `mapping` and `timing`: the fields of each copy and the normalized report.
//! - `numbers`: which tracks the numbers of the blocks can name.
//! - `version_notes`: per-occurrence version decisions for the selected tracks.
//! - `probe` and `notices`: public outcomes and diagnostics.

pub(crate) mod ebml;
pub(crate) mod schema;

mod constants;
mod information;
mod mapping;
mod notices;
mod numbers;
mod probe;
mod reading;
mod seek;
mod staging;
mod timing;
mod version_notes;
mod walk;

pub(crate) use walk::Walk;
