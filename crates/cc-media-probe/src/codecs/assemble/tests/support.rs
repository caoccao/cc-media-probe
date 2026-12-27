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

//! What the assembler's tests share: a toy stream's assembler, the toy codec's units, and the deliveries of a packet
//! in pieces.

use cc_media_probe_testkit::builder::toy::{ToyRepresentation, toy_parameters_body, toy_setup_body, toy_unit};

use super::super::{Assembled, Assembler, Framing, HeaderParser};
use crate::input::{Budget, NoOptionalMemory};
use crate::toy::{Header, Input, Representation, Setup, ToyCodec};

/// The assembler of a toy stream.
pub(super) type Toy = Assembler<ToyCodec>;

/// How a toy stream's search can end.
pub(super) type Ending = Assembled<Header, Setup>;

/// The stated size of the toy codec's continuation value, which counts toward the per-stream header limit.
pub(super) const CONTINUATION: u64 = ToyCodec::CONTINUATION_SIZE as u64;

/// The assembler of a stream in `framing` with one-byte lengths.
pub(super) fn toy(framing: Framing) -> Toy {
  Toy::new(Input {
    framing,
    representation: Representation::OneByteLengths,
  })
}

/// A setup unit of 320 by 240 with `count` parameters, with one-byte lengths.
pub(super) fn setup(count: u8) -> Vec<u8> {
  toy_unit(
    ToyRepresentation::OneByteLengths,
    1,
    &toy_setup_body(320, 240, count, 0),
  )
  .unwrap()
}

/// A parameters unit of `values`, with one-byte lengths.
pub(super) fn parameters(values: &[u16]) -> Vec<u8> {
  toy_unit(ToyRepresentation::OneByteLengths, 2, &toy_parameters_body(values)).unwrap()
}

/// A payload unit of `length` bytes, with one-byte lengths.
pub(super) fn payload(length: usize) -> Vec<u8> {
  toy_unit(ToyRepresentation::OneByteLengths, 0, &vec![9; length]).unwrap()
}

/// The setup of 320 by 240 with `count` parameters and no flag.
pub(super) fn fields(count: u8) -> Setup {
  Setup {
    width: 320,
    height: 240,
    parameter_count: count,
    flags: 0,
  }
}

/// A header parsed with the setup of `count` parameters whose sum is `sum`.
pub(super) fn parsed(count: u8, sum: u32) -> Ending {
  Assembled::Parsed(Header {
    setup: fields(count),
    parameter_sum: sum,
  })
}

/// Offers `packet`, of a known length, in pieces cut at `cuts`, the last of which ends it, and says whether the
/// stream wants more of it.
pub(super) fn offer_packet(assembler: &mut Toy, budget: &mut Budget, packet: &[u8], cuts: &[usize]) -> bool {
  assembler.start_packet(budget, Some(packet.len())) && offer_cut(assembler, budget, packet, cuts, true)
}

/// Offers `bytes` of a stream in deliveries cut at `cuts`, and says whether the stream wants more.
pub(super) fn offer_stream(assembler: &mut Toy, budget: &mut Budget, bytes: &[u8], cuts: &[usize]) -> bool {
  assembler.start_packet(budget, None) && offer_cut(assembler, budget, bytes, cuts, false)
}

/// Offers `bytes` in pieces cut at `cuts`, the last of which ends the packet where `ends` says so.
fn offer_cut(assembler: &mut Toy, budget: &mut Budget, bytes: &[u8], cuts: &[usize], ends: bool) -> bool {
  let mut start = 0;
  for end in cuts.iter().copied().chain([bytes.len()]) {
    let last = end == bytes.len();
    if !assembler.offer(budget, &mut NoOptionalMemory, &bytes[start..end], ends && last) {
      return false;
    }
    start = end;
  }
  true
}
