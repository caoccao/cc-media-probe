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

//! The watchdog of plan section 9.4, "Termination", which fails a probe that runs longer than 60 seconds. A probe
//! that ends is timed when it ends, so a probe that passes the bound between two of the thread's looks fails too, as
//! the review of plan Phase 3, task 19, found; and a thread that looks once a second ends the run, naming the probe,
//! once a probe that has not ended passes the bound, since a probe that never ends would otherwise hold the run
//! forever.

#![cfg(cc_media_probe_repository)]

use std::process;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// The longest that one probe may run.
const LONGEST_PROBE: Duration = Duration::from_secs(60);
/// How often the watchdog's thread looks.
const INTERVAL: Duration = Duration::from_secs(1);

/// The probe that runs, by its description, and since when; none between probes.
type Current = Arc<Mutex<Option<(String, Instant)>>>;

/// The watchdog's view of the probe that runs.
pub struct Watchdog {
  /// The probe that runs.
  current: Current,
}

impl Watchdog {
  /// Starts the watchdog's thread, which ends the process with a failure once a probe that has not ended passes
  /// 60 seconds.
  pub fn start() -> Watchdog {
    let current: Current = Arc::new(Mutex::new(None));
    let watched = Arc::clone(&current);
    thread::spawn(move || {
      loop {
        thread::sleep(INTERVAL);
        if let Some((description, start)) = &*watched.lock().unwrap_or_else(PoisonError::into_inner)
          && start.elapsed() > LONGEST_PROBE
        {
          eprintln!("the watchdog stopped a probe that ran longer than 60 seconds: {description}");
          process::exit(1);
        }
      }
    });
    Watchdog { current }
  }

  /// Marks the start of the probe that `description` names.
  pub fn begin(&self, description: String) {
    *self.lock() = Some((description, Instant::now()));
  }

  /// Marks the end of the probe that runs, which no longer holds the watchdog.
  ///
  /// # Errors
  ///
  /// Returns how long the probe ran where it ran longer than 60 seconds.
  pub fn end(&self) -> Result<(), String> {
    let Some((_, start)) = self.lock().take() else {
      return Ok(());
    };
    let elapsed = start.elapsed();
    if elapsed > LONGEST_PROBE {
      return Err(format!("the probe ran {elapsed:?}, longer than 60 seconds"));
    }
    Ok(())
  }

  /// The probe that runs, held while it is read or replaced.
  fn lock(&self) -> std::sync::MutexGuard<'_, Option<(String, Instant)>> {
    self.current.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
