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

//! What a command line asks for, run (`docs/design/cli.md` section 3): help, the version, a usage error, or the
//! inputs in JSON mode or in text mode.

use std::ffi::{OsStr, OsString};

use super::environment::Environment;
use super::help_and_version::{help, version};
use super::status::Status;
use super::usage_error::usage_error;
use super::{json_mode, text_mode};
use crate::arguments::{Invocation, Settings, parse};

/// Reads `arguments`, without the program's name, runs what they ask for, and gives the exit status.
pub(crate) fn run(arguments: &[OsString], environment: &mut Environment<'_>) -> Status {
  match parse(arguments) {
    Invocation::Help => help(environment),
    Invocation::Version { json } => version(json, environment),
    Invocation::UsageError { json, message } => usage_error(json, &message, environment),
    Invocation::Run { settings, inputs } => run_inputs(settings, inputs.iter().map(OsString::as_os_str), environment),
  }
}

/// Runs `inputs` in order, each taken only once the one before it was written, so that a test can record which
/// inputs an output failure left untaken (`cli.md` section 10).
pub(crate) fn run_inputs<'input>(
  settings: Settings,
  inputs: impl IntoIterator<Item = &'input OsStr>,
  environment: &mut Environment<'_>,
) -> Status {
  if settings.json {
    json_mode::run(settings, inputs, environment)
  } else {
    text_mode::run(settings, inputs, environment)
  }
}
