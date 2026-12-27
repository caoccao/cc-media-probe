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

//! The tests of the run in process, through the module that `main` hands over to (`docs/design/cli.md` section 10):
//! the toy format's reports through standard input with a prober that knows it, which only repository builds have;
//! outputs that fail at a chosen byte, inputs that record each one taken, and one ordered log of the writes and
//! flushes of both outputs; and the writer's document against `Document::from_results`.

#[cfg(cc_media_probe_repository)]
mod directory;
#[cfg(cc_media_probe_repository)]
mod failures;
#[cfg(cc_media_probe_repository)]
mod harness;
#[cfg(cc_media_probe_repository)]
mod order;
#[cfg(cc_media_probe_repository)]
mod reports;
#[cfg(cc_media_probe_repository)]
mod writer;
#[cfg(cc_media_probe_repository)]
mod writers;
