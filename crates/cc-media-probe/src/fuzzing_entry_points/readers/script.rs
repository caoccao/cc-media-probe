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

//! The script that a seed of the readers' target must hold (`docs/design/test-kit.md` section 6.2): whole reads, at
//! least one, which, where every read gives a value, move past the first bit of the bytes, so that the seed reads
//! them. The entry point takes any script, as the fuzzer makes them, and passes over a last byte without its
//! parameter; a seed whose script held no read gave `read` without reading a byte, as the second review of plan
//! Phase 3, task 20, found, and so did one whose reads took no byte or no bit, as its third review found.

use super::constants::{CHECKSUMS, PIECE_LENGTH, READ, SCRIPT_READ_LENGTH};
use super::entry::ran;

/// Whether `script` holds at least one whole read of `reader`, and nothing but whole reads: two bytes each for a
/// reader, and one, a piece's length, for the checksums.
pub(crate) fn has_whole_reads(reader: u8, script: &[u8]) -> bool {
  let read_length = if reader == CHECKSUMS {
    PIECE_LENGTH
  } else {
    SCRIPT_READ_LENGTH
  };
  !script.is_empty() && script.len().is_multiple_of(read_length)
}

/// Whether `script`, run with `reader` over `bytes`, moves past their first bit where every read gives a value, as
/// the maintainer chose on 2026-12-08: a read of no byte or no bit gives a value without reading one, and a skip
/// counts, since it passes over bytes. A script that ends short or invalid has met the bytes' end or a code in them.
pub(crate) fn reads_bytes(reader: u8, script: &[u8], bytes: &[u8]) -> bool {
  ran(reader, script, bytes).is_some_and(|ran| ran.outcome != READ || ran.moved)
}

#[cfg(test)]
mod tests {
  use super::{has_whole_reads, reads_bytes};
  use crate::fuzzing_entry_points::readers::constants::{
    BYTE_READER, CHECKSUMS, LEAST_SIGNIFICANT_FIRST, MOST_SIGNIFICANT_FIRST, UNESCAPING,
  };

  #[test]
  fn a_script_of_whole_reads_at_least_one_is_a_seeds() {
    for reader in [BYTE_READER, UNESCAPING] {
      assert!(has_whole_reads(reader, &[0, 8]), "{reader}");
      assert!(has_whole_reads(reader, &[0, 8, 1, 16]), "{reader}");
      assert!(!has_whole_reads(reader, &[]), "{reader}");
      assert!(!has_whole_reads(reader, &[0]), "{reader}");
      assert!(!has_whole_reads(reader, &[0, 8, 1]), "{reader}");
    }
    assert!(has_whole_reads(CHECKSUMS, &[4]));
    assert!(has_whole_reads(CHECKSUMS, &[4, 1, 2]));
    assert!(!has_whole_reads(CHECKSUMS, &[]));
  }

  #[test]
  fn a_seeds_script_that_gives_every_value_moves_past_the_first_bit() {
    // A take or a skip of no bytes, and a field or a skip of no bits, gave `read` over bytes that they never read, as
    // the third review of plan Phase 3, task 20, found.
    assert!(!reads_bytes(BYTE_READER, &[20, 0], b"ab"));
    assert!(!reads_bytes(BYTE_READER, &[21, 0, 20, 0], b"ab"));
    for reader in [MOST_SIGNIFICANT_FIRST, UNESCAPING] {
      assert!(!reads_bytes(reader, &[1, 0], b"ab"), "{reader}");
      assert!(!reads_bytes(reader, &[4, 0], b"ab"), "{reader}");
      assert!(reads_bytes(reader, &[1, 1], b"ab"), "{reader}");
    }
    assert!(!reads_bytes(LEAST_SIGNIFICANT_FIRST, &[1, 0, 2, 0], b"ab"));
    // A read that moves, before or after one that does not, and a skip, which passes over the bytes.
    assert!(reads_bytes(BYTE_READER, &[20, 0, 0, 0], b"ab"));
    assert!(reads_bytes(BYTE_READER, &[20, 2, 22, 0], b"ab"));
    assert!(reads_bytes(BYTE_READER, &[21, 1], b"ab"));
    assert!(reads_bytes(LEAST_SIGNIFICANT_FIRST, &[2, 3], b"ab"));
    // A script that ran past the bytes or met an invalid code is not refused for moving nowhere, and the checksums
    // take every byte that there is.
    assert!(reads_bytes(BYTE_READER, &[20, 3], b"ab"));
    assert!(reads_bytes(MOST_SIGNIFICANT_FIRST, &[1, 65], b"ab"));
    assert!(reads_bytes(CHECKSUMS, &[0], b"ab"));
    assert!(!reads_bytes(CHECKSUMS, &[0], b""));
    assert!(!reads_bytes(5, &[0, 8], b"ab"));
  }
}
