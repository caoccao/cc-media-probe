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

//! The names of the command line (`docs/design/cli.md` section 2).

/// The argument that ends the options, and the start of every long option (POSIX utility syntax guideline 10).
pub(crate) const SEPARATOR: &str = "--";

/// The sign between a long option and a value given to it, as in `--json=yes`.
pub(crate) const VALUE_SIGN: char = '=';

/// The characters of a short option: the sign `-` and one letter, the first of a group of letters behind one sign
/// (POSIX utility syntax guidelines 3 and 5).
pub(crate) const SHORT_OPTION_CHARACTERS: usize = 2;

/// The input that names standard input, wherever it appears (POSIX utility syntax guideline 13).
pub(crate) const STANDARD_INPUT: &str = "-";

/// The exact argument that turns JSON mode on, before any separator (plan section 8.9).
pub(crate) const JSON_ARGUMENT: &str = "--json";

/// The exact argument that asks for help, before any separator (plan section 8.9).
pub(crate) const HELP_ARGUMENT: &str = "--help";

/// The long name, and the parser's identifier, of the option of JSON mode.
pub(crate) const JSON_NAME: &str = "json";

/// The long name, and the parser's identifier, of the option of detection only.
pub(crate) const DETECT_NAME: &str = "detect";

/// The long name, and the parser's identifier, of the option that fails a partial result.
pub(crate) const STRICT_NAME: &str = "strict";

/// The long name, and the parser's identifier, of the option of help.
pub(crate) const HELP_NAME: &str = "help";

/// The long name, and the parser's identifier, of the option of the version.
pub(crate) const VERSION_NAME: &str = "version";

/// The parser's identifier of the inputs.
pub(crate) const INPUT_NAME: &str = "input";
