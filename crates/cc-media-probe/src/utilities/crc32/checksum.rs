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

//! `Crc32`, a CRC-32 computed over bytes given in one piece or several, such as an Ogg page's header with its CRC field
//! set to zero and then its body (the Ogg framing document, "page checksum"; RFC 3533 erratum 8825).

use super::parameters::Crc32Parameters;
use crate::utilities::BitOrder;

/// A CRC-32 computed so far.
#[derive(Clone, Debug)]
pub(crate) struct Crc32 {
  /// The parameters of the CRC.
  parameters: &'static Crc32Parameters,
  /// The register.
  register: u32,
}

impl Crc32 {
  /// A CRC of no bytes yet, with `parameters`.
  pub(crate) fn new(parameters: &'static Crc32Parameters) -> Crc32 {
    Crc32 {
      parameters,
      register: parameters.initial,
    }
  }

  /// Takes in `bytes`, after the bytes taken in so far.
  pub(crate) fn update(&mut self, bytes: &[u8]) {
    let table = &*self.parameters.table;
    for &byte in bytes {
      // The byte enters at the register's end that its first bit enters at, and the rest of the register moves on.
      let (entering, rest) = match self.parameters.order {
        BitOrder::MostSignificantFirst => {
          let [highest, ..] = self.register.to_be_bytes();
          (highest, self.register.wrapping_shl(u8::BITS))
        }
        BitOrder::LeastSignificantFirst => {
          let [lowest, ..] = self.register.to_le_bytes();
          (lowest, self.register.wrapping_shr(u8::BITS))
        }
      };
      let change = table.get(usize::from(entering ^ byte)).copied().unwrap_or_default();
      self.register = change ^ rest;
    }
  }

  /// The CRC of the bytes taken in.
  pub(crate) fn value(&self) -> u32 {
    self.register ^ self.parameters.final_exclusive_or
  }
}

#[cfg(test)]
mod tests {
  use super::Crc32;
  use crate::utilities::crc32::EBML_CRC;
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  use crate::utilities::crc32::OGG_CRC;
  use crate::utilities::crc32::parameters::Crc32Parameters;

  /// The generator polynomial with its x^32 term.
  const POLYNOMIAL: u64 = 0x1_04c1_1db7;

  /// The remainder of the polynomial of `bits` bits of `dividend`, its highest bit first, divided by the generator
  /// polynomial: the definition of the CRC, without a table.
  fn remainder(dividend: u128, bits: u32) -> u32 {
    let mut register = 0_u64;
    for index in (0..bits).rev() {
      register = (register << 1) | u64::try_from((dividend >> index) & 1).unwrap();
      if register >> 32 == 1 {
        register ^= POLYNOMIAL;
      }
    }
    u32::try_from(register).unwrap()
  }

  /// The Ogg page CRC of `bytes` by the definition: the remainder of the message, each byte most significant bit
  /// first, times x^32.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn ogg_by_definition(bytes: &[u8]) -> u32 {
    let message = bytes
      .iter()
      .fold(0_u128, |message, byte| (message << 8) | u128::from(*byte));
    let bits = u32::try_from(bytes.len().saturating_mul(8)).unwrap();
    remainder(message << 32, bits.saturating_add(32))
  }

  /// The ISO 3309 CRC of `bytes` by RFC 2083 section 3.4: each byte least significant bit first, the first 32 bits
  /// of the message times x^32 inverted for the register "initialized to all 1's", the remainder inverted, and its
  /// coefficient of x^31 as the value's lowest bit.
  fn iso_3309_by_definition(bytes: &[u8]) -> u32 {
    let message = bytes
      .iter()
      .fold(0_u128, |message, byte| (message << 8) | u128::from(byte.reverse_bits()));
    let bits = u32::try_from(bytes.len().saturating_mul(8)).unwrap();
    let preset = u128::from(u32::MAX) << bits;
    !remainder((message << 32) ^ preset, bits.saturating_add(32)).reverse_bits()
  }

  /// The CRC of `bytes` with `parameters`, taken in a piece at a time where they are split at `split`.
  fn computed(parameters: &'static Crc32Parameters, bytes: &[u8], split: usize) -> u32 {
    let mut crc = Crc32::new(parameters);
    let (first, second) = bytes.split_at(split);
    crc.update(first);
    crc.update(second);
    crc.value()
  }

  /// Messages of up to 12 bytes, so that each, times x^32, fits in 128 bits.
  const MESSAGES: [&[u8]; 6] = [
    b"",
    b"\x00",
    b"\xff",
    b"123456789",
    b"\x00\x00\x00\x00",
    b"OggS\x00\x02\x01\x80",
  ];

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  #[test]
  fn computes_the_ogg_page_crc_by_its_definition() {
    for message in MESSAGES {
      for split in 0..=message.len() {
        assert_eq!(
          computed(&OGG_CRC, message, split),
          ogg_by_definition(message),
          "{message:?}"
        );
      }
    }
  }

  #[test]
  fn computes_the_ebml_crc_by_the_iso_3309_definition() {
    for message in MESSAGES {
      for split in 0..=message.len() {
        assert_eq!(
          computed(&EBML_CRC, message, split),
          iso_3309_by_definition(message),
          "{message:?}"
        );
      }
    }
  }

  #[cfg(any(fuzzing, cc_media_probe_repository))]
  #[test]
  fn gives_no_remainder_for_a_message_followed_by_its_ogg_crc() {
    // A message times x^32 plus its remainder is a multiple of the generator polynomial.
    for message in MESSAGES {
      let crc = computed(&OGG_CRC, message, 0);
      let whole = [message, &crc.to_be_bytes()[..]].concat();
      assert_eq!(computed(&OGG_CRC, &whole, 0), 0, "{message:?}");
    }
  }
}
