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

//! What the tests of H.264's, H.265's and H.266's parameter sets build: a raw byte sequence payload written field by
//! field with its Exp-Golomb codes, a NAL unit with its emulation prevention bytes, and an SEI message.

use crate::codecs::reading::Writer;

/// A payload written field by field, most significant bit first.
#[derive(Clone, Default)]
pub(crate) struct Payload(Writer);

impl Payload {
  /// A field of `width` bits.
  pub(crate) fn bits(&mut self, width: u32, value: u64) -> &mut Self {
    self.0.put(&[(width, value)]);
    self
  }

  /// A flag.
  pub(crate) fn flag(&mut self, value: bool) -> &mut Self {
    self.bits(1, u64::from(value))
  }

  /// An unsigned Exp-Golomb code, `ue(v)` (section 9.1).
  pub(crate) fn unsigned(&mut self, value: u32) -> &mut Self {
    let code = u64::from(value).checked_add(1).unwrap();
    let width = code.bit_width();
    self.bits(width.checked_sub(1).unwrap(), 0).bits(width, code)
  }

  /// A signed Exp-Golomb code, `se(v)` (section 9.1.1).
  pub(crate) fn signed(&mut self, value: i32) -> &mut Self {
    let doubled = value.unsigned_abs().checked_mul(2).unwrap();
    let code = if value > 0 {
      doubled.checked_sub(1).unwrap()
    } else {
      doubled
    };
    self.unsigned(code)
  }

  /// The fields of `payload` after those written.
  pub(crate) fn append(&mut self, payload: &Self) -> &mut Self {
    self.0.join(&payload.0);
    self
  }

  /// Zero bits up to the next byte.
  pub(crate) fn align(&mut self) -> &mut Self {
    self.0.align();
    self
  }

  /// Whether the last byte written is not whole.
  pub(crate) fn unaligned(&self) -> bool {
    !self.0.length().is_multiple_of(8)
  }

  /// The payload with `rbsp_trailing_bits()`.
  pub(crate) fn trailed(&self) -> Vec<u8> {
    let mut writer = self.0.clone();
    writer.put(&[(1, 1)]).align();
    writer.bytes()
  }

  /// The payload as written, without trailing bits.
  pub(crate) fn bare(&self) -> Vec<u8> {
    self.0.bytes()
  }
}

/// A NAL unit of `header` and the payload `rbsp`, with each emulation prevention byte inserted (ITU-T H.264, section
/// 7.4.1; ITU-T H.265, section 7.4.2; ITU-T H.266, section 7.4.2).
pub(crate) fn escaped(header: &[u8], rbsp: &[u8]) -> Vec<u8> {
  let mut unit = header.to_vec();
  let mut zeros = 0_u8;
  for &byte in rbsp {
    if zeros >= 2 && byte <= 3 {
      unit.push(3);
      zeros = 0;
    }
    unit.push(byte);
    zeros = if byte == 0 { zeros.checked_add(1).unwrap() } else { 0 };
  }
  unit
}

/// One message of `payload_type` with `payload`.
pub(crate) fn message(payload_type: u8, payload: &[u8]) -> Vec<u8> {
  let mut bytes = vec![payload_type, u8::try_from(payload.len()).unwrap()];
  bytes.extend(payload);
  bytes
}

/// The payload of a mastering display of the P3 primaries at 1000 and 0.005 candelas per square meter.
pub(crate) fn display_payload() -> Vec<u8> {
  let mut payload = Vec::new();
  for value in [13250_u16, 34500, 7500, 3000, 34000, 16000, 15635, 16450] {
    payload.extend(value.to_be_bytes());
  }
  payload.extend(10_000_000_u32.to_be_bytes());
  payload.extend(50_u32.to_be_bytes());
  payload
}
