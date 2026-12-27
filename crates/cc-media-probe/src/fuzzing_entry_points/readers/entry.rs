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

//! The entry point of the readers' target (`docs/design/test-kit.md` sections 6.2 and 6.3).

use super::bit_model::BitModel;
use super::bit_reads::{least_significant_first_reads, most_significant_first_reads, reach};
use super::byte_model::ByteModel;
use super::byte_reads::byte_reads;
use super::checksums::checksums;
use super::compared::{Ran, run};
use super::constants::{BYTE_READER, CHECKSUMS, LEAST_SIGNIFICANT_FIRST, MOST_SIGNIFICANT_FIRST, UNESCAPING};
use crate::fuzzing_entry_points::reached::{Parser, Reached};
use crate::utilities::{BitOrder, BitReader, ByteReader};

/// The readers' entry point. The input is one byte that names the reader, one byte of the script's length, the script,
/// and the bytes that the reader reads. 0 names the byte reader, 1 the bit reader most significant bit first, 2 the
/// bit reader least significant bit first, 3 the bit reader of a NAL unit's payload, which skips each emulation
/// prevention byte, and 4 the checksums. Each read of the script is two bytes: the first, modulo the reader's number
/// of reads, chooses the read, and the second is its width or count, which a read without one passes over. Each read
/// runs on the reader and on its model, and the outcome is `read` once every read gave a value, `short` at the first
/// that ran past the bytes, `invalid` at the first that met a code that no syntax allows, and `mismatch` at the first
/// on which the reader and its model disagree, in the value, the bytes that a short read needed or the read's
/// validity. The checksums take the bytes in the pieces whose lengths the script's bytes give, and the outcome is
/// `read` where each CRC is that of the bytes taken whole, and `mismatch` otherwise. An input that names no reader,
/// or whose script runs past it, is rejected before any reader.
#[must_use]
pub fn readers(input: &[u8]) -> Reached {
  let mut encoding = ByteReader::new(input);
  let (Ok(reader), Ok(length)) = (encoding.byte(), encoding.byte()) else {
    return Reached::malformed_input();
  };
  let Ok(script) = encoding.take(usize::from(length)) else {
    return Reached::malformed_input();
  };
  match ran(reader, script, encoding.rest()) {
    Some(ran) => Reached::at(Parser::Readers, ran.outcome, Vec::new()),
    None => Reached::malformed_input(),
  }
}

/// Runs `script` with the reader whose code is `reader` over `bytes`, and gives what it did, or none for a code
/// that names no reader. The checksums move past the first byte wherever there is one, since they take every byte.
pub(crate) fn ran(reader: u8, script: &[u8], bytes: &[u8]) -> Option<Ran> {
  let ran = match reader {
    BYTE_READER => run(
      script,
      &byte_reads(),
      &mut ByteReader::new(bytes),
      &mut ByteModel::new(bytes),
    ),
    MOST_SIGNIFICANT_FIRST => {
      let mut model = BitModel::new(bytes, BitOrder::MostSignificantFirst);
      run(
        script,
        &most_significant_first_reads(),
        &mut BitReader::most_significant_first(bytes),
        &mut model,
      )
    }
    LEAST_SIGNIFICANT_FIRST => {
      let mut model = BitModel::new(bytes, BitOrder::LeastSignificantFirst);
      run(
        script,
        &least_significant_first_reads(),
        &mut BitReader::least_significant_first(bytes),
        &mut model,
      )
    }
    UNESCAPING => {
      let mut model = BitModel::unescaped(bytes, reach(script));
      run(
        script,
        &most_significant_first_reads(),
        &mut BitReader::unescaping(bytes),
        &mut model,
      )
    }
    CHECKSUMS => Ran {
      outcome: checksums(script, bytes),
      moved: !bytes.is_empty(),
    },
    _ => return None,
  };
  Some(ran)
}
