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

//! The tool's own message for each error that the parser reports (`docs/design/cli.md` section 3). The parser's
//! context names the argument, which needs its `error-context` feature. A long option is named as written, value and
//! all, so `--bogus=value` and `--=x` are named whole, where the parser names `--bogus` and `--`.

use std::borrow::Cow;
use std::ffi::OsString;

use clap::error::{ContextKind, Error, ErrorKind};

use crate::constants::command_line::{SEPARATOR, SHORT_OPTION_CHARACTERS, VALUE_SIGN};
use crate::constants::messages::{TAKES_NO_VALUE, UNKNOWN_OPTION, UNREADABLE};

/// The message of the parser's `error` about `arguments`, built from the decoded argument: an argument that is not
/// valid Unicode shows U+FFFD in place of what cannot be decoded.
pub(super) fn message(error: &Error, arguments: &[OsString]) -> String {
  let argument = error.get(ContextKind::InvalidArg).map(ToString::to_string);
  match (error.kind(), argument) {
    (ErrorKind::UnknownArgument, Some(argument)) => {
      format!("{UNKNOWN_OPTION}: {}", as_written(&argument, arguments))
    }
    (ErrorKind::TooManyValues, Some(argument)) => format!("{argument} {TAKES_NO_VALUE}"),
    _ => UNREADABLE.to_owned(),
  }
}

/// The first argument before the separator that the parser's `name` of a long option stands for: the name itself,
/// or the name with a value after `=`. A group of short letters, such as `-json`, is named by its first letter,
/// `-j`, since no letter is an option.
fn as_written(name: &str, arguments: &[OsString]) -> String {
  if !name.starts_with(SEPARATOR) {
    return first_letter(name);
  }
  arguments
    .iter()
    .map(|argument| argument.to_string_lossy())
    .take_while(|argument| argument != SEPARATOR)
    .find(|argument| {
      argument
        .strip_prefix(name)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(VALUE_SIGN))
    })
    .map_or_else(|| name.to_owned(), Cow::into_owned)
}

/// The parser's `name` of a group of short letters, cut to its sign and its first letter once decoded. The parser
/// names a letter that is valid Unicode alone, but the rest of the group from the first letter that is not, decoded:
/// so the bytes `-`, 0xff and `a` would be named `-\u{fffd}a`, where the same text written as Unicode is named
/// `-\u{fffd}`. Cut, both are named alike.
fn first_letter(name: &str) -> String {
  name.chars().take(SHORT_OPTION_CHARACTERS).collect()
}
