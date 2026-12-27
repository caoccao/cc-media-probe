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

//! A range encoder of binary and nonbinary values, written as the inverse of the decoder that RFC 9043 section 3.8.1
//! defines ("Encoding is defined as any process that produces a decodable bytestream"), with which the tests build
//! parameters: each value narrows the Range as the decoder's does, and the Low that it adds carries into the bytes
//! already written.

use super::super::constants::{DEFAULT_STATE_TRANSITION, INITIAL_RANGE};

/// The default state after a binary value of 1, and after one of 0 (Figures 22 to 24).
fn moved(state: u8, value: bool) -> u8 {
  let one = |index: usize| DEFAULT_STATE_TRANSITION[index];
  if value {
    one(usize::from(state))
  } else {
    let mirrored = one(256_usize.checked_sub(usize::from(state)).unwrap());
    u8::try_from(256_u16.checked_sub(u16::from(mirrored)).unwrap()).unwrap()
  }
}

/// A range encoder.
pub(super) struct Encoder {
  bytes: Vec<u8>,
  low: u32,
  range: u32,
}

impl Encoder {
  pub(super) fn new() -> Self {
    Self {
      bytes: Vec::new(),
      low: 0,
      range: INITIAL_RANGE,
    }
  }

  /// Encodes a binary value of `state`.
  pub(super) fn bit(&mut self, state: &mut u8, value: bool) {
    let share = self.range.checked_mul(u32::from(*state)).unwrap() >> 8;
    if value {
      self.low = self.low.checked_add(self.range.checked_sub(share).unwrap()).unwrap();
      self.range = share;
    } else {
      self.range = self.range.checked_sub(share).unwrap();
    }
    *state = moved(*state, value);
    if self.low >= 0x1_0000 {
      for byte in self.bytes.iter_mut().rev() {
        let (sum, carried) = byte.overflowing_add(1);
        *byte = sum;
        if !carried {
          break;
        }
      }
      self.low = self.low.checked_sub(0x1_0000).unwrap();
    }
    if self.range < 0x100 {
      self.range <<= 8;
      self.low <<= 8;
      self.bytes.push(u8::try_from(self.low >> 16).unwrap());
      self.low &= 0xffff;
    }
  }

  /// Encodes a nonbinary value of the context `states` (Figure 21).
  pub(super) fn value(&mut self, states: &mut [u8; 32], value: i64, signed: bool) {
    if value == 0 {
      self.bit(&mut states[0], true);
      return;
    }
    self.bit(&mut states[0], false);
    let magnitude = value.unsigned_abs();
    let exponent = 63_u32.checked_sub(magnitude.leading_zeros()).unwrap();
    let offset =
      |first: usize, index: u32, largest: u32| first.checked_add(usize::try_from(index.min(largest)).unwrap()).unwrap();
    for index in 0..exponent {
      self.bit(&mut states[offset(1, index, 9)], true);
    }
    self.bit(&mut states[offset(1, exponent, 9)], false);
    for index in (0..exponent).rev() {
      self.bit(&mut states[offset(22, index, 9)], (magnitude >> index) & 1 == 1);
    }
    if signed {
      self.bit(&mut states[offset(11, exponent, 10)], value < 0);
    }
  }

  /// The bytes written, with the Low's two bytes, which the decoder reads first.
  pub(super) fn finish(mut self) -> Vec<u8> {
    self.bytes.push(u8::try_from(self.low >> 8).unwrap());
    self.bytes.push(u8::try_from(self.low & 0xff).unwrap());
    self.bytes
  }
}
