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

//! The probes of the measured peak of plan section 7.5: the budget's charges are the library's own account, so they cannot reveal
//! an allocation that it forgot. This test binary runs Matroska and toy probes under the allocation-tracking allocator
//! `peak_alloc`, approved at G1.3, whose counters are global, so it is a binary of its own with one sequence of
//! probes and no test harness, whose threads would allocate beside them. For each probe the real peak of live heap
//! memory stays within the peak working memory and the retained data that the usage gives, and within the limits
//! together, plus the stated fixed overhead (plan section 9.4, "Measured heap peak"). The toy format exists in
//! repository builds alone, as the entry points that reach it do.
//!
//! The files of compressed elements run in every build, the library's own tests with and without the `zlib` feature
//! among them: with it, the inflater's state and window; without it, a reason of each stream whose packets are
//! compressed, which the review of plan Phase 3, task 14, measured 71,160 bytes above the charged memory, 5,624 beyond
//! the fixed overhead, when the recorder held them uncharged. Their reports must show what they hold: the streams and
//! the output inflated with the feature, the reasons of the streams' headers without it, as the second review of that
//! task asked, which read the probes pass with plain declarations and no compressed element. Each stream of compressed
//! packets has a packet that holds its header, which the header assembler of plan Phase 3, task 16, parses from the
//! packet's inflated bytes with the feature, and the file of waiting streams keeps the assemblers of all 256 streams
//! active at the same time, each holding a setup whose parameters a later packet brings (plan section 7.5,
//! "Memory").
//!
//! Each probe must also have done the work whose peak it measures: walked its file into a report of the titles and
//! work units stated, or been stopped by the limit stated. An upper bound alone holds for a probe that does nothing,
//! as the review of plan Phase 3, task 7, found with the toy format left out.

use std::io::Cursor;

use cc_media_probe::completeness::Feature;
use cc_media_probe::model::Usage;
use cc_media_probe::repository_entry_points::with_toy_format;
use cc_media_probe::{Error, Limit, Limits, MediaReport, Prober};
use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming, ToyRepresentation};
use cc_media_probe_testkit::builder::zlib_stored;
use peak_alloc::PeakAlloc;

#[global_allocator]
pub(super) static ALLOCATOR: PeakAlloc = PeakAlloc;

/// The stated fixed overhead: what a probe allocates outside the budget's account, each part bounded by a constant
/// that no input or limit moves, the report's record and its list of reasons under construction among them, and the
/// error's own box (`docs/design/limits.md` section 6).
pub(super) const OVERHEAD: u64 = 64 * 1_024;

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
  /// The workload of the first, by a report that holds what the second says.
  Showing(Box<Workload>, Shown),
}

/// What a report of a file of compressed elements holds, which shows that its probe held the allocations under
/// measure.
#[derive(Debug, PartialEq, Eq)]
struct Shown {
  /// The streams of the report.
  streams: usize,
  /// The output that the probe inflated.
  decompressed_output: u64,
  /// The reasons of the report's list that name a stream.
  stream_reasons: usize,
  /// The reasons of the report's list for the disabled `zlib` feature.
  disabled: usize,
}

impl Shown {
  /// What `report` holds.
  fn of(report: &MediaReport) -> Shown {
    let reasons = report.completeness().reasons();
    Shown {
      streams: report.streams().len(),
      decompressed_output: report.usage().decompressed_output(),
      stream_reasons: reasons.iter().filter(|reason| reason.stream().is_some()).count(),
      disabled: reasons
        .iter()
        .filter(|reason| reason.reason().feature() == Some(&Feature::Zlib))
        .count(),
    }
  }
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
      (Workload::Showing(workload, shown), _) => {
        workload.check(name, outcome);
        assert_eq!(outcome.as_ref().ok().map(Shown::of).as_ref(), Some(shown), "{name}");
      }
    }
  }
}

/// A probe's measured peak beside its usage and the limits that it ran under.
pub(super) struct Measured {
  pub(super) name: &'static str,
  pub(super) peak: u64,
  pub(super) usage: Usage,
  pub(super) limits: Limits,
}

/// The usage of a probe's outcome.
pub(super) fn usage(outcome: &Result<MediaReport, Error>) -> Usage {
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

/// A setup of 320 by 240 with `count` parameters, a toy codec unit (`docs/design/toy-format.md` section 3.1).
fn setup(count: u8) -> [u8; 8] {
  [1, 6, 1, 64, 0, 240, count, 0]
}

/// A file of 256 streams whose packets are compressed, the most that a stream number names, each with a packet whose
/// zlib stream holds a whole header, a setup without parameters, and a companion.
fn compressed_packets() -> Vec<u8> {
  let compressed =
    |number| ToyElement::compressed_stream(number, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD");
  let streams = (0..=255).fold(ToyFile::new(), |file, number| file.element(compressed(number)));
  (0..=255)
    .fold(streams, |file, number| {
      file.element(ToyElement::packet(number, &zlib_stored(&setup(0))))
    })
    .element(ToyElement::companion("subtitles"))
    .build()
    .unwrap_or_default()
}

/// A file of 256 streams in packet mode, then a packet of each whose setup counts one parameter, and then a packet of
/// each with that parameter, so that the assemblers of all 256 streams wait at once, each with its setup.
fn waiting_streams() -> Vec<u8> {
  let streams = (0..=255).fold(ToyFile::new(), |file, number| {
    file.element(ToyElement::toy_stream(number, ToyFraming::Packet))
  });
  let setups = (0..=255).fold(streams, |file, number| {
    file.element(ToyElement::packet(number, &setup(1)))
  });
  (0..=255)
    .fold(setups, |file, number| {
      file.element(ToyElement::packet(number, &[2, 2, 0, 7]))
    })
    .build()
    .unwrap_or_default()
}

/// A file of a title, compressed declarations of 256 streams and a companion, whose last byte is cut, so that each of
/// the streams, none of which has a packet, has a reason: in the whole file none has, since nothing was cut short (the
/// gate review of plan revision 370).
fn compressed_declarations() -> Vec<u8> {
  let declarations: Vec<ToyElement> = (0..=255)
    .map(|number| ToyElement::toy_stream(number, ToyFraming::Packet))
    .collect();
  let mut file = ToyFile::new()
    .element(ToyElement::title("Before"))
    .element(ToyElement::compressed_declarations(&declarations))
    .element(ToyElement::companion("subtitles"))
    .build()
    .unwrap_or_default();
  file.pop();
  file
}

/// Runs the probes of the files of compressed elements under `defaults` and `tight`, and checks what their reports
/// hold: with the `zlib` feature, the streams declared and the output inflated; without it, the reason of each stream
/// whose header compression left unread, and compressed declarations after the first element passed over unread.
fn measure_compressed(defaults: &Limits, tight: &Limits) -> Vec<Measured> {
  let (packets, declarations, waiting) = (compressed_packets(), compressed_declarations(), waiting_streams());
  assert!(
    !packets.is_empty() && !declarations.is_empty() && !waiting.is_empty(),
    "a file was not built"
  );
  let zlib = cfg!(feature = "zlib");
  let unless_zlib = |count: usize| if zlib { 0 } else { count };
  // each declaration, packet and the companion, and with the feature the 8 bytes of each header that its parser
  // examined
  let packets_whole = Workload::Showing(
    Box::new(Workload::Walked {
      titles: 0,
      work_units: if zlib { 2_561 } else { 513 },
    }),
    Shown {
      streams: 256,
      decompressed_output: if zlib { 2_048 } else { 0 },
      stream_reasons: unless_zlib(256),
      disabled: unless_zlib(256),
    },
  );
  let packets_tight = Workload::Showing(
    Box::new(Workload::Stopped(Limit::RetainedData)),
    // with the feature the inflated header of each stream that the report kept, which the packets of the others
    // are not offered for
    Shown {
      streams: 5,
      decompressed_output: if zlib { 40 } else { 0 },
      stream_reasons: unless_zlib(5),
      disabled: unless_zlib(5),
    },
  );
  let declarations_whole = Workload::Showing(
    // the title, the element and the companion, and with the feature each declaration, as plan section 7.5 has it
    Box::new(Workload::Walked {
      titles: 1,
      work_units: if zlib { 259 } else { 3 },
    }),
    Shown {
      streams: if zlib { 256 } else { 0 },
      decompressed_output: if zlib { 1_792 } else { 0 },
      // each stream declared, which no packet reached before the input was cut
      stream_reasons: if zlib { 256 } else { 0 },
      disabled: unless_zlib(1),
    },
  );
  // each declaration and packet, and the 12 bytes of each header that its parser examined
  let waiting_whole = Workload::Showing(
    Box::new(Workload::Walked {
      titles: 0,
      work_units: 3_840,
    }),
    Shown {
      streams: 256,
      decompressed_output: 0,
      stream_reasons: 0,
      disabled: 0,
    },
  );
  vec![
    measure("waiting streams", defaults, &waiting_whole, |prober| {
      prober.probe_bytes(&waiting)
    }),
    measure("compressed packets", defaults, &packets_whole, |prober| {
      prober.probe_bytes(&packets)
    }),
    measure("compressed packets, tight", tight, &packets_tight, |prober| {
      prober.probe_bytes(&packets)
    }),
    measure("compressed declarations", defaults, &declarations_whole, |prober| {
      prober.probe_stream(Cursor::new(declarations.as_slice()))
    }),
  ]
}

/// Runs every probe and checks its workload and its measured peak. Under the default limits each walks its whole
/// file: the crowded one's 15,321 elements with 5,001 titles, past the diagnostics limit, and the spread one's three.
/// Under the tight limits the crowded file stops at the working memory and the retained data, and a forward-only
/// reader of either file finds no room for its window's chunk, while a seekable reader of the spread file still
/// walks it whole. The files of compressed elements walk to their end under the default limits, and the one of
/// compressed packets stops at the retained data under the tight ones, in every build.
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
  measured.extend(super::matroska::measured());
  measured.extend(measure_compressed(&defaults, &tight));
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
