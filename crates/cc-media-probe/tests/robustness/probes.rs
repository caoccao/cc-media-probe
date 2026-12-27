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

//! One probe of a variant through one adapter, its heap peak measured by the allocation-tracking allocator
//! `peak_alloc`, approved at G1.3, as the measured peak's binary measures its probes (plan section 7.5). The three
//! adapters are those that the maintainer chose on 2026-12-07: bytes in memory, read in place; a seekable reader,
//! read through the block cache; and a forward-only reader, read through the window. The readers deliver in the
//! case's pieces, which the case made once and its probes' readers share, and count what they deliver; bytes in
//! memory have no reader.

#![cfg(cc_media_probe_repository)]

use std::fmt;
use std::io::Cursor;

use cc_media_probe::{Error, MediaReport, Prober};
use cc_media_probe_testkit::readers::{CountingReader, Counts, FaultingReader, Pieces};
use peak_alloc::PeakAlloc;

use crate::panics::caught;

#[global_allocator]
static ALLOCATOR: PeakAlloc = PeakAlloc;

/// An adapter that the sweeps probe each variant through.
#[derive(Debug, Clone, Copy)]
pub enum Adapter {
  /// Bytes in memory, `probe_bytes`.
  Bytes,
  /// A seekable reader, `probe_reader`.
  Reader,
  /// A forward-only reader, `probe_stream`.
  Stream,
}

impl Adapter {
  /// Every adapter of the sweeps, in the order that they run.
  pub const ALL: [Adapter; 3] = [Adapter::Bytes, Adapter::Reader, Adapter::Stream];
}

impl fmt::Display for Adapter {
  /// Writes the adapter's name, as the golden tests' files key it.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let name = match self {
      Adapter::Bytes => "bytes",
      Adapter::Reader => "reader",
      Adapter::Stream => "stream",
    };
    formatter.write_str(name)
  }
}

/// A probe's outcome, with the reads that its reader counted, where one did, and the peak of the heap memory that
/// it allocated beyond what was live before it, its outcome still held.
pub struct Probed {
  /// The report or the error.
  pub outcome: Result<MediaReport, Error>,
  /// The reads that the reader counted; none for bytes in memory.
  pub counts: Option<Counts>,
  /// The measured heap peak, in bytes.
  pub peak: u64,
}

/// Probes `bytes` through `adapter` with `prober`, the readers delivering in `pieces`, and measures the probe's
/// heap peak.
///
/// # Errors
///
/// Returns the panic's place and message where the probe panicked, which the library never may on any input (plan
/// section 7.6).
pub fn probe(prober: &Prober, bytes: &[u8], pieces: &Pieces, adapter: Adapter) -> Result<Probed, String> {
  let mut reader = (!matches!(adapter, Adapter::Bytes))
    .then(|| CountingReader::new(FaultingReader::new(Cursor::new(bytes)).with_shared_pieces(pieces.clone())));
  let before = ALLOCATOR.current_usage();
  ALLOCATOR.reset_peak_usage();
  let outcome = caught("the probe", || match (adapter, reader.as_mut()) {
    (Adapter::Reader, Some(reader)) => prober.probe_reader(reader),
    (Adapter::Stream, Some(reader)) => prober.probe_stream(reader),
    _ => prober.probe_bytes(bytes),
  })?;
  let peak = ALLOCATOR.peak_usage().saturating_sub(before);
  let counts = reader.map(|reader| reader.counts());
  Ok(Probed {
    outcome,
    counts,
    peak: u64::try_from(peak).unwrap_or(u64::MAX),
  })
}
