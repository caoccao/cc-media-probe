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

//! What the tests of the binary share: a folder of inputs for each test, the binary's run with its outputs, a run
//! whose standard input stays open, and the snapshots.

mod binary;
mod cases;
mod folder;
mod held;
mod snapshot;

pub(crate) use binary::{Outputs, Wiring, closed_pipe_error, run, run_with};
pub(crate) use folder::Folder;
pub(crate) use held::run_holding_input;
pub(crate) use snapshot::{Placeholder, check};
