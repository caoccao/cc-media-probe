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

//! The parser's description of the command line of `docs/design/cli.md` section 2. The parser's own help and
//! version flags are off, `--help` and `--version` are plain flags whose text the tool writes, and the parser has
//! neither its help nor its usage feature, so it never writes to an output (section 12). A repeated option is the
//! same as one (section 2).

use std::ffi::OsString;

use clap::{Arg, ArgAction, Command, value_parser};

use crate::constants::command_line::{DETECT_NAME, HELP_NAME, INPUT_NAME, JSON_NAME, STRICT_NAME, VERSION_NAME};
use crate::constants::program::PROGRAM_NAME;

/// The command line: the options in the order of the option table, then the inputs.
pub(super) fn command() -> Command {
  [JSON_NAME, DETECT_NAME, STRICT_NAME, HELP_NAME, VERSION_NAME]
    .into_iter()
    .fold(base(), |command, name| command.arg(flag(name)))
    .arg(inputs())
}

/// The program, which is not given its own name among the arguments.
fn base() -> Command {
  Command::new(PROGRAM_NAME)
    .no_binary_name(true)
    .disable_help_flag(true)
    .disable_version_flag(true)
    .args_override_self(true)
}

/// An option without a value, whose long name is its identifier.
fn flag(name: &'static str) -> Arg {
  Arg::new(name).long(name).action(ArgAction::SetTrue)
}

/// The inputs, kept as the operating system gave them, so that a path that is not valid Unicode can still be opened.
fn inputs() -> Arg {
  Arg::new(INPUT_NAME)
    .action(ArgAction::Append)
    .value_parser(value_parser!(OsString))
}
