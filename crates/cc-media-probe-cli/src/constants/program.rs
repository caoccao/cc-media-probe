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

//! The program's names, version and exit statuses (`docs/design/cli.md` sections 4 to 6).

/// The program's name, a constant rather than the first argument, so that a renamed binary writes the same bytes
/// (`cli.md` section 4), as the GNU coding standards ask of `--version`.
pub(crate) const PROGRAM_NAME: &str = "cc-media-probe";

/// The name of the generator of every JSON document: the package (plan section 8.9).
pub(crate) const GENERATOR_NAME: &str = env!("CARGO_PKG_NAME");

/// The version of the package, which `--version` and every document's generator carry (`cli.md` section 5).
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The exit status of a run whose every result requires 0, and of help and the version once written (R21).
pub(crate) const SUCCESS_STATUS: u8 = 0;

/// The exit status of an input that failed, of a strict run that met a partial result, and of a standard output
/// that could not be written (R21; `cli.md` section 9).
pub(crate) const FAILURE_STATUS: u8 = 1;

/// The exit status of a usage error, also when its document cannot be written (R21; `cli.md` section 4).
pub(crate) const USAGE_STATUS: u8 = 2;

/// The line feed that ends every line and the JSON document, on every platform (`cli.md` sections 1 and 7).
pub(crate) const LINE_FEED: &str = "\n";
