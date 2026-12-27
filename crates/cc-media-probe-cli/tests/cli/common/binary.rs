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

//! The binary's run in a test's folder, with the outputs wired as the test asks: each captured apart; standard
//! output or standard error a pipe whose read end is closed before the tool starts, which fails its first write on
//! every run, wherever buffering puts that write (`docs/design/cli.md` section 10); or both on one pipe, whose bytes
//! show which output was written first. Standard input is written from a thread of its own while the outputs are
//! read, as the standard library's `std::process` advises: a tool that fills an output's pipe before it reads its
//! input then never waits on the test while the test waits on it.

use std::ffi::OsStr;
use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::process::{Child, Command, Stdio};
use std::thread;

use super::Folder;

/// What a run of the binary wrote and its exit status.
pub(crate) struct Outputs {
  /// Standard output, or both outputs where they share one pipe.
  pub(crate) output: Vec<u8>,
  /// Standard error, empty where it shares standard output's pipe or is closed.
  pub(crate) errors: Vec<u8>,
  /// The exit status.
  pub(crate) status: i32,
}

/// How a run's outputs are wired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wiring {
  /// Each output captured apart.
  Apart,
  /// Standard output a pipe whose read end is closed before the tool starts.
  ClosedOutput,
  /// Standard error a pipe whose read end is closed before the tool starts.
  ClosedErrors,
  /// Both outputs on one pipe.
  Together,
}

/// Runs the binary in `folder` with `arguments`, no standard input and each output captured apart.
pub(crate) fn run(folder: &Folder, arguments: &[impl AsRef<OsStr>]) -> Outputs {
  run_with(folder, arguments, b"", Wiring::Apart)
}

/// Runs the binary in `folder` with `arguments`, `standard_input` on its standard input, and its outputs wired as
/// `wiring` says.
pub(crate) fn run_with(
  folder: &Folder,
  arguments: &[impl AsRef<OsStr>],
  standard_input: &[u8],
  wiring: Wiring,
) -> Outputs {
  let (mut child, shared) = spawn(folder, arguments, wiring);
  let input = child.stdin.take();
  thread::scope(|scope| {
    if let Some(mut input) = input {
      scope.spawn(move || {
        // A tool that reads no standard input, or not all of it, may have exited already; its closed pipe changes
        // nothing here. The pipe closes when the thread ends.
        let _ignored = input.write_all(standard_input);
      });
    }
    let mut together = Vec::new();
    if let Some(mut reader) = shared {
      reader.read_to_end(&mut together).unwrap();
    }
    let finished = child.wait_with_output().unwrap();
    Outputs {
      output: if wiring == Wiring::Together {
        together
      } else {
        finished.stdout
      },
      errors: finished.stderr,
      status: finished.status.code().unwrap(),
    }
  })
}

/// Starts the binary in `folder` with `arguments`, its standard input a pipe and its outputs wired as `wiring` says,
/// and gives the read end of the pipe that both outputs share where they are together.
pub(crate) fn spawn(folder: &Folder, arguments: &[impl AsRef<OsStr>], wiring: Wiring) -> (Child, Option<PipeReader>) {
  let mut command = Command::new(env!("CARGO_BIN_EXE_cc-media-probe"));
  command
    .args(arguments)
    .current_dir(folder.path())
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
  let mut shared = None;
  match wiring {
    Wiring::Apart => {}
    Wiring::ClosedOutput => {
      command.stdout(closed_pipe().0);
    }
    Wiring::ClosedErrors => {
      command.stderr(closed_pipe().0);
    }
    Wiring::Together => {
      let (reader, writer) = io::pipe().unwrap();
      command.stdout(writer.try_clone().unwrap()).stderr(writer);
      shared = Some(reader);
    }
  }
  let child = command.spawn().unwrap();
  // The command keeps the pipes' write ends, so the shared pipe would never reach its end while it lives.
  drop(command);
  (child, shared)
}

/// The error of a write to a pipe whose read end is closed, which the tool reports when its output is one: the
/// operating system's own message, which the snapshot holds as a placeholder (`cli.md` section 10).
pub(crate) fn closed_pipe_error() -> io::Error {
  closed_pipe().1
}

/// The write end of a pipe whose read end is closed, and the error of a write to it. A process that another test
/// starts at the same moment can take a copy of the read end with it: until it runs its program, which closes the
/// copy, or for its whole life where it took the copy before the end was marked to close then, which the standard
/// library does only after it makes the pipe on some platforms, macOS among them. While a copy is open, a write
/// succeeds, so the test writes until one fails: no copy of the read end is left then, and none can be taken again.
fn closed_pipe() -> (PipeWriter, io::Error) {
  let (reader, mut writer) = io::pipe().unwrap();
  drop(reader);
  loop {
    // Once the pipe is full, a write waits until the last copy closes, and then fails.
    if let Err(error) = writer.write_all(b"cc-media-probe") {
      return (writer, error);
    }
  }
}
