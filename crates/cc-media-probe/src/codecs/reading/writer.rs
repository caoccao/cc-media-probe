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

//! Bits written most significant first, from which the tests of the DTS and AC-4 readers build their structures field
//! by field.

/// Bits written most significant first.
#[derive(Clone, Default)]
pub(crate) struct Writer {
  bits: Vec<bool>,
}

impl Writer {
  /// Appends each field of `fields`, a width and a value.
  pub(crate) fn put(&mut self, fields: &[(u32, u64)]) -> &mut Writer {
    for &(width, value) in fields {
      for bit in (0..width).rev() {
        self.bits.push(value.checked_shr(bit).unwrap() & 1 == 1);
      }
    }
    self
  }

  /// Appends the bits of `writer`.
  pub(crate) fn join(&mut self, writer: &Writer) {
    self.bits.extend(&writer.bits);
  }

  /// Zero bits up to the next byte.
  pub(crate) fn align(&mut self) -> &mut Writer {
    while !self.bits.len().is_multiple_of(byte_width()) {
      self.bits.push(false);
    }
    self
  }

  /// The bits written.
  pub(crate) fn length(&self) -> usize {
    self.bits.len()
  }

  /// The bytes, the last padded with zero bits.
  pub(crate) fn bytes(&self) -> Vec<u8> {
    self
      .bits
      .chunks(byte_width())
      .map(|byte_bits| {
        let filled = byte_bits
          .iter()
          .fold(0_u8, |packed, &bit| packed.checked_shl(1).unwrap() | u8::from(bit));
        filled
          .checked_shl(u32::try_from(byte_width().checked_sub(byte_bits.len()).unwrap()).unwrap())
          .unwrap()
      })
      .collect()
  }
}

/// The bits of a byte.
fn byte_width() -> usize {
  usize::try_from(u8::BITS).unwrap()
}
