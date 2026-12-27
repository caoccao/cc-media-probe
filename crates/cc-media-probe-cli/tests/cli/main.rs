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

//! The tests of the command-line tool that run its binary, as plan section 8.9 and `docs/design/cli.md` section 10
//! ask: standard output, standard error and the exit status of each command line compared byte for byte with the
//! snapshots of `tests/snapshots/binary/`, whose platform text the tests fill from errors that they make themselves;
//! a standard output whose read end is closed before the tool starts; a closed standard error; and both outputs on
//! one pipe. The binary is the published one, whose default prober knows no toy format, so its reports wait for the
//! formats of later phases, and the tests in process of `src/` hold the toy format's.

#[cfg(test)]
mod command_line;
#[cfg(test)]
mod common;
#[cfg(test)]
mod detection;
#[cfg(test)]
mod failures;
#[cfg(test)]
mod help_and_version;
#[cfg(test)]
mod inputs;
#[cfg(test)]
mod open_input;
#[cfg(test)]
mod paths;
