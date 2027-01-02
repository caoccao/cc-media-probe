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

//! The header assembler of plan section 7.4 (D17): the contract that every codec parser follows, and the assembler of
//! one stream, which a walk feeds with pieces of packets or of a byte stream in one traversal for all streams, which
//! holds what the parser still needs within the per-stream header limit, and which ends each stream's search with its
//! header status (`api.md` section 5.4).

mod assembler;
mod constants;
mod contract;
mod ending;
mod pending;
mod stopping;
mod storage;

pub(crate) use assembler::Assembler;
pub(crate) use constants::{PACKET_FINISHED, PACKET_UNFINISHED, PIECE_LENGTH};
pub(crate) use contract::{Consumption, Context, Framing, HeaderParser, Outcome, ParseResult};
pub(crate) use ending::{Assembled, SearchEnd};

#[cfg(test)]
mod tests;
