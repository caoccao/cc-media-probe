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

//! The messages and texts of the tool (`docs/design/cli.md` sections 3 to 5 and 9).

/// The message of an unknown option, before the argument as written (`cli.md` section 3).
pub(crate) const UNKNOWN_OPTION: &str = "unknown option";

/// The message of a value given to an option that takes none, after the option (`cli.md` section 3).
pub(crate) const TAKES_NO_VALUE: &str = "takes no value";

/// The message of a command line without an input (`cli.md` section 3).
pub(crate) const NO_INPUT: &str = "no input was named";

/// The message of standard input named more than once, as plan section 8.9 writes it.
pub(crate) const STANDARD_INPUT_TWICE: &str = "standard input (-) was named twice";

/// The message of any other error that the parser reports, which no command line of the spike reached (`cli.md`
/// section 3).
pub(crate) const UNREADABLE: &str = "the command line could not be read";

/// The second line of a usage error on standard error (`cli.md` section 4).
pub(crate) const USAGE_LINE: &str = "Usage: cc-media-probe [OPTIONS] <INPUT>...";

/// The third line of a usage error on standard error (`cli.md` section 4).
pub(crate) const TRY_HELP_LINE: &str = "Try 'cc-media-probe --help' for more information.";

/// The words of the line of an output failure, before the error's message (`cli.md` section 9).
pub(crate) const OUTPUT_FAILED: &str = "standard output failed";

/// The help text, with its last line feed, wrapped at 80 columns (`cli.md` section 5). It holds no version, so it
/// changes only when the contract does.
pub(crate) const HELP_TEXT: &str = "Inspect multimedia files and report what they contain.

Usage: cc-media-probe [OPTIONS] <INPUT>...

Arguments:
  <INPUT>...  A file to probe, or - for standard input

Options:
  --json      Write one JSON document to standard output
  --detect    Detect the format only
  --strict    Treat an incomplete or inconclusive result as a failure
  --help      Print this help
  --version   Print the version

Exit status: 0 if every input succeeded and the output was written, 1 if an
input failed or the output could not be written, 2 for a usage error.
";
