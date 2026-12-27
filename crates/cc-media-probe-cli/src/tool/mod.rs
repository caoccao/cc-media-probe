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

//! The tool's run, which `main` hands over to through `process` (R30): what the command line asks for, over any
//! standard input, standard output and standard error and with any prober, so that the tests drive it in process
//! with outputs that fail at a chosen byte or record each write in one log (`docs/design/cli.md` section 10).

mod document;
mod environment;
mod flush;
mod help_and_version;
mod inputs;
mod json_mode;
mod run;
mod shared_output;
mod status;
mod terminal;
mod text_mode;
mod usage_error;

#[cfg(test)]
mod tests;

pub(crate) use environment::Environment;
pub(crate) use run::run;
#[cfg(all(test, cc_media_probe_repository))]
pub(crate) use run::run_inputs;
pub(crate) use status::Status;
