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

//! The measurement of each probe: the median time of `RUNS` runs, the usage, and the real heap peak under
//! `peak_alloc`, printed as Markdown tables.

use std::io::Cursor;
use std::time::Instant;

use cc_media_probe::model::Usage;
use cc_media_probe::repository_entry_points::with_toy_format;
use cc_media_probe::{Error, Limit, Limits, MediaReport, Prober};
use peak_alloc::PeakAlloc;

use crate::constants::{
  BYTES_INPUT, CELL, COLUMNS, COUNTERS, DEFAULT_TITLE, EDGE, FILE_NAMES, HEADING, INPUTS, LIST_SEPARATOR,
  MEDIAN_DIVISOR, MILLISECONDS_PER_SECOND, NANOSECONDS_PER_MILLISECOND, READER_INPUT, RULE, RUNS, UNBOUNDED_TITLE,
};
use crate::files::{crowded, packets, references, spread, titles, unknown};

#[global_allocator]
static ALLOCATOR: PeakAlloc = PeakAlloc;

/// What a probe's outcome says of its limits: the usage, and the limits that it exhausted.
fn accounted(outcome: &Result<MediaReport, Error>) -> (Usage, Vec<String>) {
  let (usage, record) = match outcome {
    Ok(report) => (report.usage(), report.completeness().record()),
    Err(error) => (error.usage(), error.record()),
  };
  let exhausted = COUNTERS
    .iter()
    .filter(|limit| record.exhausted(limit))
    .map(|limit| limit.as_str().to_owned())
    .collect();
  (usage.clone(), exhausted)
}

/// The probe of `bytes` through `input` with `prober`.
fn probe(prober: &Prober, input: &str, bytes: &[u8]) -> Result<MediaReport, Error> {
  match input {
    BYTES_INPUT => prober.probe_bytes(bytes),
    READER_INPUT => prober.probe_reader(Cursor::new(bytes)),
    _ => prober.probe_stream(Cursor::new(bytes)),
  }
}

/// One measured probe: its median time in milliseconds, its usage, its exhausted limits and its heap peak.
struct Measured {
  milliseconds: f64,
  usage: Usage,
  exhausted: Vec<String>,
  heap_peak: usize,
}

/// Measures the probe of `bytes` through `input` under `limits`.
fn measured(limits: &Limits, input: &str, bytes: &[u8]) -> Measured {
  let prober = with_toy_format(Prober::new()).with_limits(limits.clone());
  let mut times: Vec<f64> = (0..RUNS)
    .map(|_| {
      let start = Instant::now();
      let outcome = probe(&prober, input, bytes);
      let elapsed = start.elapsed();
      drop(outcome);
      elapsed.as_secs_f64() * MILLISECONDS_PER_SECOND
    })
    .collect();
  times.sort_by(f64::total_cmp);
  let before = ALLOCATOR.current_usage();
  ALLOCATOR.reset_peak_usage();
  let outcome = probe(&prober, input, bytes);
  let heap_peak = ALLOCATOR.peak_usage().saturating_sub(before);
  let (usage, exhausted) = accounted(&outcome);
  Measured {
    milliseconds: times.get(RUNS / MEDIAN_DIVISOR).copied().unwrap_or_default(),
    usage,
    exhausted,
    heap_peak,
  }
}

/// The nanoseconds per work unit of `probe`.
fn per_unit(probe: &Measured) -> f64 {
  let units = u32::try_from(probe.usage.work_units()).unwrap_or(u32::MAX);
  if units == 0 {
    return 0.0;
  }
  probe.milliseconds * NANOSECONDS_PER_MILLISECOND / f64::from(units)
}

/// Prints the table of `files` under `limits`.
fn table(title: &str, limits: &Limits, files: &[(&str, Vec<u8>)]) {
  println!("{HEADING}{title}\n");
  println!("{COLUMNS}");
  println!("{RULE}");
  for (name, bytes) in files {
    for input in INPUTS {
      let probe = measured(limits, input, bytes);
      let cells = [
        (*name).to_owned(),
        bytes.len().to_string(),
        input.to_owned(),
        format!("{:.2}", probe.milliseconds),
        format!("{:.1}", per_unit(&probe)),
        probe.usage.bytes_read().to_string(),
        probe.usage.peak_working_memory().to_string(),
        probe.usage.retained_data().to_string(),
        probe.usage.work_units().to_string(),
        probe.heap_peak.to_string(),
        probe.exhausted.join(LIST_SEPARATOR),
      ];
      println!("{EDGE} {} {EDGE}", cells.join(CELL));
    }
  }
}

/// Measures every file through every input under the default limits and under limits without bounds.
pub fn run() {
  let builders: [fn() -> Vec<u8>; FILE_NAMES.len()] = [packets, unknown, titles, references, crowded, spread];
  let files: Vec<(&str, Vec<u8>)> = FILE_NAMES.into_iter().zip(builders.map(|build| build())).collect();
  table(DEFAULT_TITLE, &Limits::new(), &files);
  let unbounded = [
    Limit::BytesRead,
    Limit::WorkingMemory,
    Limit::RetainedData,
    Limit::WorkUnits,
    Limit::Diagnostics,
  ]
  .iter()
  .fold(Limits::new(), |limits, limit| limits.with(limit, u64::MAX));
  table(UNBOUNDED_TITLE, &unbounded, &files);
}
