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

//! A run of the binary whose standard input stays open, as a writer that has sent nothing yet keeps it, until
//! standard output has received what the test waits for, until the tool ends, or until a time limit: what the tool
//! wrote before it could take that input, and whether it ended without it (`docs/design/cli.md` sections 7 and 9).
//! Standard output is read as it arrives and the tool's end is awaited on threads of their own, and the time limit
//! makes a tool that waits for its input fail the test instead of holding it forever.

use std::io::Read;
use std::process::Output;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

use super::binary::{Outputs, Wiring, spawn};
use super::folder::Folder;

/// How long a run holds standard input open while it waits.
const LIMIT: Duration = Duration::from_secs(60);

/// The most bytes of standard output that one read takes.
const CHUNK: usize = 4096;

/// What a run whose standard input stayed open wrote.
pub(crate) struct Held {
  /// What standard output received while standard input was open.
  pub(crate) before_input_closed: Vec<u8>,
  /// Whether the tool ended while standard input was open.
  pub(crate) ended_while_open: bool,
  /// The whole run, after standard input was closed.
  pub(crate) outputs: Outputs,
}

/// What the threads of a held run report.
enum Event {
  /// Bytes that standard output received.
  Output(Vec<u8>),
  /// The tool ended.
  Ended,
}

/// Runs the binary in `folder` with `arguments` and its outputs wired as `wiring` says, apart or with standard
/// output closed, and holds its standard input open until what standard output received is `enough`, until it ends,
/// or until the time limit. Then it closes standard input and lets the run finish.
pub(crate) fn run_holding_input(
  folder: &Folder,
  arguments: &[&str],
  wiring: Wiring,
  enough: impl Fn(&[u8]) -> bool,
) -> Held {
  let (mut child, _together) = spawn(folder, arguments, wiring);
  let input = child.stdin.take();
  let output = child.stdout.take();
  let (sender, events) = mpsc::channel();
  let reader = {
    let sender = sender.clone();
    thread::spawn(move || {
      if let Some(output) = output {
        forward(output, &sender);
      }
    })
  };
  let waiter = thread::spawn(move || {
    let finished = child.wait_with_output().unwrap();
    let _ignored = sender.send(Event::Ended);
    finished
  });
  let deadline = Instant::now().checked_add(LIMIT).unwrap();
  let mut received = Vec::new();
  let mut ended = false;
  while !ended && !enough(&received) {
    match events.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
      Ok(Event::Output(bytes)) => received.extend(bytes),
      Ok(Event::Ended) => ended = true,
      Err(_) => break,
    }
  }
  let before_input_closed = received.clone();
  drop(input);
  for event in events {
    if let Event::Output(bytes) = event {
      received.extend(bytes);
    }
  }
  reader.join().unwrap();
  let finished: Output = waiter.join().unwrap();
  Held {
    before_input_closed,
    ended_while_open: ended,
    outputs: Outputs {
      output: received,
      errors: finished.stderr,
      status: finished.status.code().unwrap(),
    },
  }
}

/// Sends what `output` gives, as it arrives, until its end.
fn forward(mut output: impl Read, sender: &Sender<Event>) {
  loop {
    let mut chunk = vec![0; CHUNK];
    match output.read(&mut chunk) {
      Ok(0) | Err(_) => return,
      Ok(count) => {
        chunk.truncate(count);
        if sender.send(Event::Output(chunk)).is_err() {
          return;
        }
      }
    }
  }
}
