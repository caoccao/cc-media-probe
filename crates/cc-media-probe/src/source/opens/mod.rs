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

//! Which companions' sources were opened, by the source table and the usage that counts them together (`api.md`
//! sections 5.3, 5.4 and 6.14).
//!
//! The entries tell most of it (`count`), and what a report says elsewhere tells more, and can need one of them to
//! have been (`told`). The bytes are counted as the opens are (`bytes`). So one count answers them all (`readings`).

mod bytes;
mod count;
mod readings;
#[cfg(test)]
mod tests;
mod told;

pub(crate) use count::{led_to_again, lookup_counted, opens_leave};
pub(crate) use readings::{Openings, Reading, opens_explain};
pub(crate) use told::{LastRequest, Need, Told, needed_by};
