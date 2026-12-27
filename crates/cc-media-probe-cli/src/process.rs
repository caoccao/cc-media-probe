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

//! The tool's run on the process's own arguments and streams, with the library's default options (`cli.md`
//! section 6.2). Standard output is buffered, and the tool flushes it where the contract asks (sections 7 and 8.6);
//! standard error is not, so that each of its lines goes out as it is written. On Unix the Rust runtime ignores the
//! signal of a closed pipe before `main` runs, so a write to a closed pipe returns an error, which the tool reports
//! (section 9).
//!
//! When the run ends, the buffer is taken apart without a flush (`BufWriter::into_parts`) and what it still holds is
//! discarded. A run whose output never failed flushed all that it wrote, so only a failure leaves bytes there, and
//! dropping the buffer would try to write them once more, after the failure's line went to standard error: a reader
//! that drained a full pipe in the meantime would still receive them (section 9).

use std::env;
use std::ffi::OsString;
use std::io::{self, BufWriter, Read, Write};
use std::process::ExitCode;

use cc_media_probe::Prober;

use crate::tool::{Environment, Status, run as run_tool};

/// Runs the tool on the process's arguments, without the program's name, and gives its exit status.
pub(crate) fn run() -> ExitCode {
  let arguments: Vec<OsString> = env::args_os().skip(1).collect();
  let status = run_buffered(
    &arguments,
    &Prober::new(),
    &mut io::stdin().lock(),
    io::stdout().lock(),
    &mut io::stderr().lock(),
  );
  ExitCode::from(status.code())
}

/// Runs the tool on `arguments` with `prober` and the streams given, standard output through a buffer whose
/// unwritten bytes are discarded when the run ends, and gives its status.
fn run_buffered(
  arguments: &[OsString],
  prober: &Prober,
  standard_input: &mut dyn Read,
  output: impl Write,
  errors: &mut dyn Write,
) -> Status {
  let mut output = BufWriter::new(output);
  let mut environment = Environment {
    prober,
    standard_input,
    output: &mut output,
    errors,
  };
  let status = run_tool(arguments, &mut environment);
  let (_standard_output, _discarded) = output.into_parts();
  status
}

#[cfg(test)]
mod tests {
  use std::ffi::OsString;
  use std::io::{self, Write};

  use cc_media_probe::Prober;

  use super::run_buffered;
  use crate::tool::Status;

  /// The line of the failure of `RecoveringOutput`.
  const WOULD_BLOCK_LINE: &str = "cc-media-probe: standard output failed: operation would block\n";

  /// Standard output as a full pipe that does not block gives it: its first write fails, and once its reader has
  /// drained it, it takes every byte.
  #[derive(Default)]
  struct RecoveringOutput {
    /// Whether the first write failed.
    failed: bool,
    /// The bytes taken after it.
    taken: Vec<u8>,
  }

  impl Write for RecoveringOutput {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
      if !self.failed {
        self.failed = true;
        return Err(io::Error::from(io::ErrorKind::WouldBlock));
      }
      self.taken.extend_from_slice(bytes);
      Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
      Ok(())
    }
  }

  /// The command lines of the tests: in JSON mode the flush before the first input, which the run never opens, and
  /// the flushes of help, the version and its document.
  const COMMAND_LINES: [&[&str]; 4] = [
    &["--json", "missing.mkv"],
    &["--help"],
    &["--version"],
    &["--json", "--version"],
  ];

  /// Runs `arguments` with the default prober into `output`, and gives the status and standard error.
  fn run_into(arguments: &[&str], output: impl Write) -> (Status, String) {
    let arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    let mut errors = Vec::new();
    let status = run_buffered(&arguments, &Prober::new(), &mut &b""[..], output, &mut errors);
    (status, String::from_utf8(errors).unwrap())
  }

  #[test]
  fn what_a_failure_leaves_in_the_buffer_is_never_written() {
    for arguments in COMMAND_LINES {
      let mut output = RecoveringOutput::default();
      let outcome = run_into(arguments, &mut output);
      assert_eq!(outcome, (Status::FAILURE, WOULD_BLOCK_LINE.to_owned()), "{arguments:?}");
      assert_eq!(String::from_utf8(output.taken).unwrap(), "", "{arguments:?}");
    }
  }

  #[test]
  fn a_run_whose_output_never_fails_writes_all_of_it() {
    for arguments in &COMMAND_LINES[1..] {
      let mut output = Vec::new();
      assert_eq!(run_into(arguments, &mut output), (Status::SUCCESS, String::new()));
      let text = String::from_utf8(output).unwrap();
      assert!(text.ends_with('\n') && text.len() > 1, "{arguments:?}: {text}");
    }
  }
}
