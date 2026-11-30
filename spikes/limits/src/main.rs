/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The measurements of the toy walker for gate G3.3 (plan Phase 3, task 7): the time and the usage of probes of toy
//! files at the scale of each default limit, through bytes in memory, a seekable reader and a forward-only reader,
//! with the real heap peak beside the budget's charges. `cargo run --release` prints the tables that
//! `docs/design/limits.md` section 6 holds.

mod constants;
mod files;
mod measure;

fn main() {
  measure::run();
}
