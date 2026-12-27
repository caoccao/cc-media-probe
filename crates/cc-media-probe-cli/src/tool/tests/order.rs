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

//! The order of a report and its warning (`docs/design/cli.md` sections 8.6 and 10): two snapshots taken apart are
//! the same whichever output was written first, so both outputs record each write and each flush in one log, in
//! the order made. The report's bytes and a flush come before its warning; a flush that fails there is an output
//! failure, after which the input writes no line to standard error but the failure's own.

use std::cell::RefCell;
use std::rc::Rc;

use super::harness::{fixture, run_into};
use super::writers::{Event, LoggedErrors, LoggedOutput};
use crate::tool::Status;

/// The events of a text-mode run of an incomplete toy report, whose warning follows its block, with standard
/// output failing its `failing_flush`th flush where one is given.
fn logged(failing_flush: Option<usize>) -> (Status, Vec<Event>) {
  let log = Rc::new(RefCell::new(Vec::new()));
  let mut output = LoggedOutput {
    log: Rc::clone(&log),
    failing_flush,
    flushes: 0,
  };
  let mut errors = LoggedErrors { log: Rc::clone(&log) };
  let bytes = fixture("toy/reference-behind-window");
  let status = run_into(&["-"], &mut &bytes[..], &mut output, &mut errors);
  (status, log.take())
}

#[test]
fn a_report_and_a_flush_come_before_its_warning() {
  let (status, events) = logged(None);
  assert_eq!(status, Status::SUCCESS);
  let first_error = events
    .iter()
    .position(|event| matches!(event, Event::Errors(_)))
    .unwrap();
  let (before, after) = events.split_at(first_error);
  // Every byte of the block was written, and then flushed, before the warning.
  assert!(
    before
      .iter()
      .any(|event| matches!(event, Event::Output(text) if text.starts_with('-')))
  );
  assert_eq!(before.last(), Some(&Event::OutputFlush(true)));
  assert!(!after.iter().any(|event| matches!(event, Event::Output(_))));
  let Event::Errors(warning) = &after[0] else {
    panic!("a warning");
  };
  assert!(warning.starts_with("-: warning: toy.range_unavailable: "), "{warning}");
}

#[test]
fn a_flush_that_fails_before_the_warning_is_an_output_failure() {
  let (status, events) = logged(Some(1));
  assert_eq!(status, Status::FAILURE);
  let errors: Vec<&Event> = events
    .iter()
    .filter(|event| matches!(event, Event::Errors(_)))
    .collect();
  let failure = Event::Errors("cc-media-probe: standard output failed: broken pipe\n".to_owned());
  assert_eq!(errors, [&failure]);
  let flush = events
    .iter()
    .position(|event| *event == Event::OutputFlush(false))
    .unwrap();
  assert_eq!(events[flush.saturating_add(1)..], [failure]);
}
