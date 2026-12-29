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

//! The measured peak of plan section 7.5, a test binary without a test harness (`measured.rs`). The toy format and
//! the entry points that reach it exist in repository builds alone, so another build runs nothing.

#[cfg(cc_media_probe_repository)]
mod matroska;
#[cfg(cc_media_probe_repository)]
mod measured;

fn main() {
  #[cfg(cc_media_probe_repository)]
  measured::run();
}
