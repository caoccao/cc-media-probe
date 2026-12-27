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

//! `with_toy_format` and `with_source_counter`, the two repository-only options of a prober
//! (`docs/design/test-kit.md` section 7).

use super::SourceCounter;
use crate::Prober;

/// `prober` with the toy format added to its detection (`docs/design/toy-format.md` section 4), so that every
/// method of `Prober` reaches the toy walker: the blocking ones, and those of the `tokio()`, `futures()` and
/// `asynchronous()` handles. `fuzzing_entry_points::prober` adds the toy format through the same private function.
#[must_use]
pub fn with_toy_format(prober: Prober) -> Prober {
  prober.add_toy_format()
}

/// `prober` with `counter` counting the reads of every source that the library opens itself: the file of
/// `probe_file` and `detect_file`, blocking and async, by the source's identifier. A test keeps a clone of `counter`
/// and reads its counts after the probe.
#[must_use]
pub fn with_source_counter(prober: Prober, counter: SourceCounter) -> Prober {
  prober.count_sources(counter)
}
