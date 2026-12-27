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

//! The tests of the procedure behind every entry point, blocking and async, through a prober with the toy format
//! (plan section 8.7; `api.md` sections 4.4 and 9.3): every input reaches the toy walker, the source protocol's
//! promises hold, and a source that fails ends the probe with what it established. They take over the I/O spike's
//! cases that the golden tests do not hold (plan Phase 3, task 6), and the source protocol's of
//! `docs/design/deferred-cases.md` section 5, and the I/O spike's cases of the budget, which waited there for plan
//! Phase 3, task 7. The toy format exists in repository and fuzz builds alone, so these tests do too.

mod asynchronous;
mod blocking;
mod failures;
mod headers;
mod limits;
mod lists;
mod memory;
mod protocol;
mod retained;
mod support;
