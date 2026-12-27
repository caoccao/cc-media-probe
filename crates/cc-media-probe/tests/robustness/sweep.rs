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

//! The truncation and mutation sweeps of plan section 9.2 (plan Phase 3, task 19). Each fixture of the test kit is
//! cut short and mutated at the places of its bytes that the harness sweeps: every byte of a fixture of at most
//! 64 KiB, and the bytes outside the repeats and at each repeat's first and last repetition of a longer one; at each
//! place a cut, each of the eight bits flipped, and the byte set to each of nine values, the boundaries of 8-bit
//! arithmetic, other than its own. Each variant is probed under the fixture's default case and each of its cases,
//! from the prober of the golden tests and the fuzz targets, through bytes in memory, a seekable reader and a
//! forward-only reader, as the maintainer chose on 2026-12-07. Each probe must not panic, and must show what
//! `checks.rs` lists, whose checks must not panic either, the probe and its checks within the watchdog's bound of
//! plan section 9.4. The sweeps run every probe, count those that failed, keep the first 50 failures, then list them
//! and fail. A mutation changes one byte of a copy of the fixture that the sweeps keep, and gives it back after the
//! three adapters, rather than copying the fixture for each variant.

#![cfg(cc_media_probe_repository)]

use cc_media_probe::Prober;
use cc_media_probe::fuzzing_entry_points::prober;
use cc_media_probe_testkit::fixture::{Fixture, names};
use cc_media_probe_testkit::sweep::{places, variants};

use crate::checks::check;
use crate::conditions::{Conditions, conditions};
use crate::panics::caught;
use crate::probes::{Adapter, probe};
use crate::watchdog::Watchdog;

/// How many failures the sweeps keep and list: each may hold a whole record and its text, and a regression can fail
/// every probe, so the sweeps count the rest alone, as the review of plan Phase 3, task 19, found.
const LISTED: usize = 50;

/// Runs the sweeps over every fixture, and fails with the probes that broke a rule.
pub fn run() {
  let watchdog = Watchdog::start();
  let mut listed = Vec::new();
  let (mut count, mut failed) = (0_u64, 0_u64);
  for name in names().unwrap() {
    let fixture = Fixture::load(&name).unwrap();
    let places = places(&fixture.body);
    let cases = conditions(&fixture).unwrap_or_else(|message| panic!("{name}: {message}"));
    let mut copy = fixture.body.bytes.clone();
    for conditions in &cases {
      let prober = prober(conditions.hint.clone().map(Into::into)).with_limits(conditions.limits.clone());
      for variant in variants(&fixture.body.bytes, &places) {
        let input = variant.apply(&mut copy);
        for adapter in Adapter::ALL {
          let description = format!("{name}, case {}, {variant}, {adapter}", conditions.case);
          watchdog.begin(description.clone());
          let checked = checked(&prober, &input, conditions, adapter);
          if let Err(message) = checked.and(watchdog.end()) {
            failed = failed.saturating_add(1);
            if listed.len() < LISTED {
              listed.push(format!("{description}: {message}"));
            }
          }
          count = count.saturating_add(1);
        }
      }
    }
  }
  println!("the sweeps ran {count} probes, of which {failed} failed");
  for failure in &listed {
    println!("{failure}");
  }
  assert_eq!(failed, 0, "{failed} of {count} probes failed");
}

/// Probes `input` through `adapter` with `prober` under `conditions`, and checks the probe.
///
/// # Errors
///
/// Returns what the probe broke, or the message of a panic of the probe or of its checks.
fn checked(prober: &Prober, input: &[u8], conditions: &Conditions, adapter: Adapter) -> Result<(), String> {
  let measured = probe(prober, input, &conditions.pieces, adapter)?;
  caught("the checks", || check(&measured, &conditions.limits))?
}
