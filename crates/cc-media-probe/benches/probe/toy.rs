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

//! The toy format's group: `probe_bytes` through a prober with the toy format (`repository_entry_points`,
//! `docs/design/test-kit.md` section 7) over three inputs in memory: the sample `toy/setup-and-parameters`, a file
//! of two packets; `toy/interleaved-streams`, of 1 MiB, whose first stream's header waits across a packet of 1 MiB of
//! payload; and a file built here whose header arrives one byte a packet, 264 packets, so that the cost of each
//! packet shows. Each input's report is checked once before it is measured, every stream's header parsed, so that
//! an input that went wrong is never timed, as the third review of plan Phase 3, task 20, found the file of one byte
//! a packet in packet mode, which the codec read as malformed at its first packet, timed. A probe of bytes in memory
//! skips what it does not read, so the time of an input is no throughput of its bytes, and none is given.

#![cfg(cc_media_probe_repository)]

use std::hint::black_box;

use cc_media_probe::Prober;
use cc_media_probe::completeness::HeaderState;
use cc_media_probe::repository_entry_points::with_toy_format;
use cc_media_probe_testkit::builder::toy::{
  ToyElement, ToyFile, ToyFraming, ToyRepresentation, toy_parameters_body, toy_setup_body, toy_unit,
};
use cc_media_probe_testkit::fixture::Fixture;
use criterion::Criterion;

/// The fixtures that the group measures.
const FIXTURES: [&str; 2] = ["toy/setup-and-parameters", "toy/interleaved-streams"];

/// A toy file of one stream in stream mode whose header, a setup of 127 parameters and the parameters, 264 bytes, its
/// packets bring one byte each. Stream mode joins the packets into one byte stream, where packet mode takes each
/// packet as one unit, which a byte cannot hold.
fn many_packets() -> Vec<u8> {
  let representation = ToyRepresentation::OneByteLengths;
  let parameters: Vec<u16> = (0..127).collect();
  let header = [
    toy_unit(representation, 1, &toy_setup_body(320, 240, 127, 0)).unwrap(),
    toy_unit(representation, 2, &toy_parameters_body(&parameters)).unwrap(),
  ]
  .concat();
  assert_eq!(header.len(), 264);
  header
    .iter()
    .fold(
      ToyFile::new().element(ToyElement::toy_stream(1, ToyFraming::Stream)),
      |file, byte| file.element(ToyElement::packet(1, &[*byte])),
    )
    .build()
    .unwrap()
}

/// Measures each input's probe.
pub fn run() {
  let mut criterion = Criterion::default().configure_from_args();
  let prober = with_toy_format(Prober::new());
  let mut inputs: Vec<(String, Vec<u8>)> = FIXTURES
    .iter()
    .map(|name| {
      (
        name.trim_start_matches("toy/").to_owned(),
        Fixture::load(name).unwrap().body.bytes,
      )
    })
    .collect();
  inputs.push(("many-packets".to_owned(), many_packets()));
  let mut group = criterion.benchmark_group("toy");
  for (name, bytes) in &inputs {
    let report = prober.probe_bytes(bytes).unwrap();
    assert!(!report.streams().is_empty(), "{name}");
    for stream in report.streams() {
      assert_eq!(stream.header_status().state(), &HeaderState::Parsed, "{name}");
    }
    group.bench_function(name, |bencher| bencher.iter(|| prober.probe_bytes(black_box(bytes))));
  }
  group.finish();
  criterion.final_summary();
}
