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

//! `Crc32Parameters`, what sets one CRC-32 apart from another: the order in which each byte's bits enter the register,
//! the register's value before the first byte and the value that the last is combined with, and the table that the
//! order and the generator polynomial give, built once, at its first use.
//!
//! In the direct algorithm a byte enters at the register's high end, its most significant bit first, and the
//! polynomial is subtracted where the highest bit leaves. Reflected, a byte enters at the low end, its least
//! significant bit first, with the polynomial's bits reversed, so that the coefficient of x^31 is the register's
//! lowest bit, as RFC 2083 section 3.4 defines it.

use std::sync::LazyLock;

use super::constants::{GENERATOR_POLYNOMIAL, HIGHEST_BIT, TABLE_LENGTH};
use crate::utilities::BitOrder;

/// The parameters of a CRC-32.
#[derive(Debug)]
pub(crate) struct Crc32Parameters {
  /// The order in which a byte's bits enter the register.
  pub(super) order: BitOrder,
  /// The register before the first byte.
  pub(super) initial: u32,
  /// What the register is combined with, by exclusive or, after the last byte.
  pub(super) final_exclusive_or: u32,
  /// The register's change for each value of the byte that enters it.
  pub(super) table: LazyLock<[u32; TABLE_LENGTH]>,
}

impl Crc32Parameters {
  /// The parameters of a CRC whose bytes enter the register in `order`, from `initial`, and whose register is
  /// combined with `final_exclusive_or` at the end.
  pub(crate) const fn new(order: BitOrder, initial: u32, final_exclusive_or: u32) -> Crc32Parameters {
    let build: fn() -> [u32; TABLE_LENGTH] = match order {
      BitOrder::MostSignificantFirst => direct_table,
      BitOrder::LeastSignificantFirst => reflected_table,
    };
    Crc32Parameters {
      order,
      initial,
      final_exclusive_or,
      table: LazyLock::new(build),
    }
  }
}

/// The table of the direct algorithm.
fn direct_table() -> [u32; TABLE_LENGTH] {
  table(BitOrder::MostSignificantFirst)
}

/// The table of the reflected algorithm.
fn reflected_table() -> [u32; TABLE_LENGTH] {
  table(BitOrder::LeastSignificantFirst)
}

/// The register's change for each byte value, which enters an empty register in `order` and is divided by the
/// polynomial one bit at a time.
fn table(order: BitOrder) -> [u32; TABLE_LENGTH] {
  std::array::from_fn(|index| {
    let byte = u8::try_from(index).unwrap_or_default();
    let start = match order {
      BitOrder::MostSignificantFirst => u32::from_be_bytes([byte, 0, 0, 0]),
      BitOrder::LeastSignificantFirst => u32::from(byte),
    };
    (0..u8::BITS).fold(start, |register, _| divided(register, order))
  })
}

/// `register` after one more bit of division in `order`: shifted toward the end that a bit leaves from, and the
/// polynomial subtracted where the bit that left was set.
fn divided(register: u32, order: BitOrder) -> u32 {
  match order {
    BitOrder::MostSignificantFirst => {
      let shifted = register.wrapping_shl(1);
      if register & HIGHEST_BIT == 0 {
        shifted
      } else {
        shifted ^ GENERATOR_POLYNOMIAL
      }
    }
    BitOrder::LeastSignificantFirst => {
      let shifted = register.wrapping_shr(1);
      if register & 1 == 0 {
        shifted
      } else {
        shifted ^ GENERATOR_POLYNOMIAL.reverse_bits()
      }
    }
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
#[cfg(test)]
mod tests {
  use super::Crc32Parameters;
  use crate::utilities::BitOrder;
  use crate::utilities::crc32::constants::{EBML_CRC, GENERATOR_POLYNOMIAL, OGG_CRC};

  #[test]
  fn builds_the_tables_of_the_direct_and_the_reflected_algorithm() {
    let direct = Crc32Parameters::new(BitOrder::MostSignificantFirst, 0, 0);
    let reflected = Crc32Parameters::new(BitOrder::LeastSignificantFirst, u32::MAX, u32::MAX);
    assert_eq!(*direct.table, *OGG_CRC.table);
    assert_eq!(*reflected.table, *EBML_CRC.table);
    // x^32 divided by the polynomial leaves the polynomial without its x^32 term: the entry of the byte whose one
    // set bit enters first at x^24, and reflected, at the lowest bit after eight shifts.
    assert_eq!((direct.table[0], direct.table[1]), (0, GENERATOR_POLYNOMIAL));
    assert_eq!(reflected.table[0x80], GENERATOR_POLYNOMIAL.reverse_bits());
    assert_eq!(GENERATOR_POLYNOMIAL.reverse_bits(), 0xedb8_8320);
  }
}
