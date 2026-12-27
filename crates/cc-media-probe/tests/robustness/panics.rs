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

//! The sweeps' panic boundary: `caught` runs a probe or its checks, and gives a panic of either as a failure, with
//! the place where it panicked, which the sweeps count and list among the first 50 (`sweep.rs`). The standard
//! library runs the panic hook before `catch_unwind` returns, and the default hook writes each panic's message, and
//! its backtrace where `RUST_BACKTRACE` asks for one, to standard error, so a regression that panicked in every probe
//! wrote past the bound of the list, as the second review of plan Phase 3, task 19, found. The sweeps' hook, installed
//! by the first `caught`, notes only the place of a panic that `caught` catches, and hands every other panic, such as
//! the sweeps' own failure at the end, to the hook that was there before.

#![cfg(cc_media_probe_repository)]

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;

thread_local! {
  /// Whether this thread runs work that `caught` catches.
  static CATCHING: Cell<bool> = const { Cell::new(false) };
  /// The place of the last panic that `caught` caught on this thread, as the default hook writes it.
  static PLACE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Installs the sweeps' hook, once.
static HOOK: Once = Once::new();

/// What `work` gives, which `what` names.
///
/// # Errors
///
/// Returns the panic's place and message where `work` panicked: the library's code never may on any input (plan
/// section 7.6), its writing and strict reading of the records that the checks run included, as the review of plan
/// Phase 3, task 19, found.
pub fn caught<Output>(what: &str, work: impl FnOnce() -> Output) -> Result<Output, String> {
  HOOK.call_once(install);
  let outer = CATCHING.replace(true);
  let result = panic::catch_unwind(AssertUnwindSafe(work));
  CATCHING.set(outer);
  result.map_err(|payload| panicked(what, payload.as_ref()))
}

/// Puts the sweeps' hook in front of the one that is there.
fn install() {
  let previous = panic::take_hook();
  panic::set_hook(Box::new(move |information| {
    if CATCHING.get() {
      PLACE.set(information.location().map(ToString::to_string));
    } else {
      previous(information);
    }
  }));
}

/// The place and message of a panic of `payload` in what `what` names.
fn panicked(what: &str, payload: &(dyn Any + Send)) -> String {
  let message = payload
    .downcast_ref::<&str>()
    .map(ToString::to_string)
    .or_else(|| payload.downcast_ref::<String>().cloned())
    .unwrap_or_default();
  match PLACE.take() {
    Some(place) => format!("{what} panicked at {place}: {message}"),
    None => format!("{what} panicked: {message}"),
  }
}
