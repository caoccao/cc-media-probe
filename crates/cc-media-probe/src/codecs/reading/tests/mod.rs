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

//! The helpers with which the codecs' tests run a record through its parser and the assembler, in pieces and under
//! limits.

mod deliveries;
mod limits;

pub(crate) use deliveries::{assemble, deliver, fits_status, fixture, offered, read, unstated, unstated_work, verify};
pub(crate) use limits::{alike_under_limits, faulty_from, gives_nothing_under_less_work, never_hidden, storage};
