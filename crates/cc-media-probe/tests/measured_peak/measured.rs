/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The probes of the measured peak of plan section 7.5: the budget's charges are the library's own account, so they cannot reveal
//! an allocation that it forgot. This test binary runs toy probes under the allocation-tracking allocator
//! `peak_alloc`, approved at G1.3, whose counters are global, so it is a binary of its own with one sequence of
//! probes and no test harness, whose threads would allocate beside them. For each probe the real peak of live heap
//! memory stays within the peak working memory and the retained data that the usage gives, and within the limits
//! together, plus the stated fixed overhead (plan section 9.4, "Measured heap peak"). The toy format exists in
//! repository builds alone, as the entry points that reach it do.
//!
//! Each probe must also have done the work whose peak it measures: walked its file into a report of the titles and
//! work units stated, or been stopped by the limit stated. An upper bound alone holds for a probe that does nothing,
//! as the review of plan Phase 3, task 7, found with the toy format left out.

use std::io::Cursor;

use cc_media_probe::model::Usage;
use cc_media_probe::repository_entry_points::with_toy_format;
use cc_media_probe::{Error, Limit, Limits, MediaReport, Prober};
use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming};
use peak_alloc::PeakAlloc;

#[global_allocator]
static ALLOCATOR: PeakAlloc = PeakAlloc;

/// The stated fixed overhead: what a probe allocates outside the budget's account, each part bounded by a constant
/// that no input or limit moves, the report's record and its list of reasons under construction among them, and the
/// error's own box (`docs/design/limits.md` section 5).
const OVERHEAD: u64 = 64 * 1_024;

/// What a probe must have done for its peak to stand for a workload.
enum Workload {
  /// A report of this many titles, after this many work units.
  Walked {
    /// The titles of the report's tag sets.
    titles: usize,
    /// The work units that the probe charged.
    work_units: u64,
  },
  /// A report or an error whose record holds this limit exhausted.
  Stopped(Limit),
}

impl Workload {
  /// Checks that `outcome`, the outcome of the probe `name`, did this work.
  fn check(&self, name: &str, outcome: &Result<MediaReport, Error>) {
    match (self, outcome) {
      (Workload::Walked { titles, work_units }, _) => {
        let walked = outcome.as_ref().ok().map(|report| {
          let kept: usize = report.tag_sets().iter().map(|set| set.tags().len()).sum();
          (kept, report.usage().work_units())
        });
        let error = outcome.as_ref().err().map(ToString::to_string);
        assert_eq!(walked, Some((*titles, *work_units)), "{name}: {error:?}");
      }
      (Workload::Stopped(limit), Ok(report)) => {
        assert!(report.completeness().record().exhausted(limit), "{name}: {limit:?}");
      }
      (Workload::Stopped(limit), Err(error)) => assert!(error.record().exhausted(limit), "{name}: {error}"),
    }
  }
}

/// A probe's measured peak beside its usage and the limits that it ran under.
struct Measured {
  name: &'static str,
  peak: u64,
  usage: Usage,
  limits: Limits,
}

/// The usage of a probe's outcome.
fn usage(outcome: &Result<MediaReport, Error>) -> Usage {
  match outcome {
    Ok(report) => report.usage().clone(),
    Err(error) => error.usage().clone(),
  }
}

/// Runs `probe` alone and measures the peak of the heap memory that it allocated beyond what was live before it,
/// with its outcome still held, which must show `workload`.
fn measure(
  name: &'static str,
  limits: &Limits,
  workload: &Workload,
  probe: impl FnOnce(&Prober) -> Result<MediaReport, Error>,
) -> Measured {
  let prober = with_toy_format(Prober::new()).with_limits(limits.clone());
  let before = ALLOCATOR.current_usage();
  ALLOCATOR.reset_peak_usage();
  let outcome = probe(&prober);
  let peak = ALLOCATOR.peak_usage().saturating_sub(before);
  workload.check(name, &outcome);
  let usage = usage(&outcome);
  drop(outcome);
  Measured {
    name,
    peak: u64::try_from(peak).unwrap_or(u64::MAX),
    usage,
    limits: limits.clone(),
  }
}

/// A file with many of each structure that the walk keeps: 256 streams, the most that a stream number names,
/// thousands of titles and companions, a nesting at the default limit, and diagnostics past their limit.
fn crowded() -> Vec<u8> {
  let mut file = ToyFile::new();
  for number in 0..=255 {
    file = file.element(ToyElement::toy_stream(number, ToyFraming::Packet));
  }
  for index in 0..5_000 {
    file = file
      .element(ToyElement::title(&format!("Title {index}")))
      .element(ToyElement::companion(&format!("c{index}")))
      .element(ToyElement::new(*b"JUNK", &[]));
  }
  file
    .element(ToyElement::nested_lists(64, ToyElement::title("Deep")))
    .build()
    .unwrap_or_default()
}

/// A file of a title, a packet larger than a cache block and another title, which a seekable reader reads in two
/// blocks.
fn spread() -> Vec<u8> {
  ToyFile::new()
    .element(ToyElement::title("Before"))
    .element(ToyElement::packet(1, &vec![0; 200_000]))
    .element(ToyElement::title("After"))
    .build()
    .unwrap_or_default()
}

/// Runs every probe and checks its workload and its measured peak. Under the default limits each walks its whole
/// file: the crowded one's 15,321 elements with 5,001 titles, past the diagnostics limit, and the spread one's three.
/// Under the tight limits the crowded file stops at the working memory and the retained data, and a forward-only
/// reader of either file finds no room for its window's chunk, while a seekable reader of the spread file still
/// walks it whole.
pub fn run() {
  let (crowded, spread) = (crowded(), spread());
  assert!(!crowded.is_empty() && !spread.is_empty(), "a file was not built");
  let defaults = Limits::new();
  let tight = Limits::new().with_working_memory(80_000).with_retained_data(20_000);
  let crowded_whole = Workload::Walked {
    titles: 5_001,
    work_units: 15_321,
  };
  let spread_whole = Workload::Walked {
    titles: 2,
    work_units: 3,
  };
  let (memory, retained) = (
    Workload::Stopped(Limit::WorkingMemory),
    Workload::Stopped(Limit::RetainedData),
  );
  let cases = [
    (
      &defaults,
      [
        &crowded_whole,
        &crowded_whole,
        &crowded_whole,
        &spread_whole,
        &spread_whole,
      ],
    ),
    (&tight, [&retained, &retained, &memory, &spread_whole, &memory]),
  ];
  let mut measured = Vec::new();
  for (limits, [bytes, reader, stream, spread_reader, spread_stream]) in cases {
    measured.push(measure("crowded bytes", limits, bytes, |prober| {
      prober.probe_bytes(&crowded)
    }));
    measured.push(measure("crowded reader", limits, reader, |prober| {
      prober.probe_reader(Cursor::new(crowded.as_slice()))
    }));
    measured.push(measure("crowded stream", limits, stream, |prober| {
      prober.probe_stream(Cursor::new(crowded.as_slice()))
    }));
    measured.push(measure("spread reader", limits, spread_reader, |prober| {
      prober.probe_reader(Cursor::new(spread.as_slice()))
    }));
    measured.push(measure("spread stream", limits, spread_stream, |prober| {
      prober.probe_stream(Cursor::new(spread.as_slice()))
    }));
  }
  for probe in &measured {
    let (usage, limits, name) = (&probe.usage, &probe.limits, probe.name);
    let sum = |values: [u64; 3]| values.into_iter().fold(0, u64::saturating_add);
    let charged = sum([
      usage.peak_working_memory(),
      usage.retained_data(),
      usage.retained_payloads(),
    ]);
    let caps = sum([
      limits.working_memory(),
      limits.retained_data(),
      limits.retained_payloads(),
    ]);
    assert!(
      probe.peak <= charged.saturating_add(OVERHEAD),
      "{name}: {} over {charged}",
      probe.peak
    );
    assert!(
      probe.peak <= caps.saturating_add(OVERHEAD),
      "{name}: {} over the caps {caps}",
      probe.peak
    );
  }
}
