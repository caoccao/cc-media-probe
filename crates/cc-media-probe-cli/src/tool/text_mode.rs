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

//! A run in text mode (`docs/design/cli.md` section 8): for each input in turn, its block on standard output, a
//! blank line between two blocks, a flush, and then its lines on standard error, so that a terminal that shows both
//! outputs shows each input's messages below its block (section 8.6). Each input is probed only once the one before
//! it was written, and the first output failure ends the run (section 9).

use std::ffi::OsStr;
use std::io::{self, Write};

use super::environment::Environment;
use super::flush::flush_output;
use super::inputs::entry;
use super::status::Status;
use super::terminal::{after_output, report_refusal, write_lines};
use crate::arguments::Settings;
use crate::constants::program::LINE_FEED;
use crate::text::{escaped_line, render};

/// Writes the blocks and the messages of `inputs` and gives the run's status: the highest that its results
/// require, or 1 after an output failure, which writes no further line of its input to standard error.
pub(super) fn run<'input>(
  settings: Settings,
  inputs: impl IntoIterator<Item = &'input OsStr>,
  environment: &mut Environment<'_>,
) -> Status {
  let Environment {
    prober,
    standard_input,
    output,
    errors,
  } = environment;
  let mut status = Status::SUCCESS;
  let mut wrote_block = false;
  for input in inputs {
    let entry = match entry(input, settings, prober, &mut **standard_input) {
      Ok(entry) => entry,
      Err(refused) => {
        report_refusal(&mut **errors, &refused);
        status = Status::FAILURE;
        break;
      }
    };
    status = status.max(Status::of(&entry, settings.strict));
    let rendered = render(&entry);
    if !rendered.block.is_empty() {
      let written = write_block(&mut **output, &rendered.block, wrote_block);
      if written.is_err() {
        return after_output(written, status, &mut **errors);
      }
      wrote_block = true;
    }
    write_lines(&mut **errors, &rendered.messages);
  }
  let flushed = flush_output(&mut **output);
  after_output(flushed, status, &mut **errors)
}

/// Writes a block, after a blank line when another came before it, and flushes, so that the block reaches the
/// output before its input's lines on standard error.
fn write_block(output: &mut dyn Write, block: &[String], after_another: bool) -> io::Result<()> {
  if after_another {
    output.write_all(LINE_FEED.as_bytes())?;
  }
  for line in block {
    output.write_all(escaped_line(line).as_bytes())?;
  }
  flush_output(output)
}
