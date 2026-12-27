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

//! The `cc-media-probe` command-line tool, to the contract of `docs/design/cli.md`, which G2.3 approved: it reads
//! its command line, probes or detects each input with the library's default options, and writes one JSON document
//! or a text summary for people, with the exit status of its results.
//!
//! - `arguments` reads the command line in the order of the contract's section 3;
//! - `tool` runs what the command line asks for over any standard input, standard output and standard error, and
//!   with any prober, so that the tests drive it in process;
//! - `text` lays out each result for people;
//! - `process` gives the tool the process's own arguments and streams, and the default prober.

mod arguments;
mod constants;
mod process;
mod text;
mod tool;

#[cfg(test)]
mod tests;

fn main() -> std::process::ExitCode {
  process::run()
}
