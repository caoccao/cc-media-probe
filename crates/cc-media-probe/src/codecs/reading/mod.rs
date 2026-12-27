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

//! What the codecs' header parsers share to read one bounded record (plan section 7.4): the record and its stops, its
//! bit fields, the places of its bytes that a parser keeps, the lists of records that its details take, and the
//! adapter of its fields to the parser contract with what a header gives the report. The audio codecs' parsers were its
//! first users, and the video codecs' share it from plan Phase 4, task 6, so it moved out of `audio/` then (R29). The
//! tests build their structures with `Writer`, and run a record with the helpers of `tests/`.

mod bits;
mod fields;
mod lists;
mod record;
mod span;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod writer;

pub(crate) use bits::Bits;
pub(crate) use fields::{BuildDetails, Fields, MapHeader, Mapped, Parser};
pub(crate) use lists::{charged, filled, reserved};
pub(crate) use record::{Record, Stop};
pub(crate) use span::{Place, Span};
#[cfg(test)]
pub(crate) use tests::{
  alike_under_limits, assemble, deliver, faulty_from, fits_status, fixture, gives_nothing_under_less_work,
  never_hidden, offered, read, storage, unstated, unstated_work, verify,
};
#[cfg(test)]
pub(crate) use writer::Writer;
