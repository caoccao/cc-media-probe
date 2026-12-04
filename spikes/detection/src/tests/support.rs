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

//! What the tests share: a writer of bits, the index of an entry by name, and the detection of whole bytes.

use crate::{Counter, Cut, Hints, INVENTORY, Input, Kind, Outcome, Reason, classify};

/// The limit of the read allowance, which cuts the inputs of the tests that a limit cuts.
pub const LIMIT: Cut = Cut::Limit(Counter::BytesRead);
/// The reason of a detection that the read allowance cut short.
pub const LIMIT_EXHAUSTED: Reason = Reason::LimitExhausted(Counter::BytesRead);
/// A seekable source that states its length.
pub const SEEKABLE: Kind = Kind::Seekable { length_stated: true };

/// Writes fields most significant bit first, as the specifications' syntax tables give them.
#[derive(Default)]
pub struct BitWriter {
  bytes: Vec<u8>,
  bits: usize,
}

impl BitWriter {
  pub fn new() -> Self {
    Self::default()
  }

  /// Writes `value` in `width` bits.
  pub fn write(mut self, width: u32, value: u64) -> Self {
    for shift in (0..width).rev() {
      if self.bits.is_multiple_of(8) {
        self.bytes.push(0);
      }
      let bit = u8::try_from((value >> shift) & 1).unwrap();
      let last = self.bytes.last_mut().unwrap();
      *last |= bit << 7_usize.saturating_sub(self.bits % 8);
      self.bits = self.bits.saturating_add(1);
    }
    self
  }

  /// The bytes written, the last one padded with zero bits.
  pub fn bytes(self) -> Vec<u8> {
    self.bytes
  }
}

/// The index of the entry named `name`.
pub fn entry(name: &str) -> usize {
  INVENTORY
    .iter()
    .position(|entry| entry.name == name)
    .unwrap_or_else(|| panic!("no entry {name}"))
}

/// The detection of `bytes`, the whole input, without hints.
pub fn detect(bytes: &[u8]) -> Outcome {
  classify(&Input::new(bytes, Cut::InputEnd), &Hints::default())
}

/// `bytes` followed by `count` bytes of `filler`.
pub fn padded(mut bytes: Vec<u8>, count: usize, filler: u8) -> Vec<u8> {
  bytes.extend(std::iter::repeat_n(filler, count));
  bytes
}

/// `unit` repeated `count` times.
pub fn repeated(unit: &[u8], count: usize) -> Vec<u8> {
  unit.repeat(count)
}
