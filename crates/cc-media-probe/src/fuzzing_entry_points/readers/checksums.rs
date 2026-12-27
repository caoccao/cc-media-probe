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

//! The checksums of the readers' target: both CRC-32 checksums of the bytes, taken in pieces and whole.

use super::constants::READ;
use crate::fuzzing_entry_points::constants::MISMATCH;
use crate::utilities::{Crc32, EBML_CRC, OGG_CRC};

/// Whether both CRCs of `bytes`, taken in the pieces whose lengths `script` gives and then the rest, are those of the
/// bytes taken whole: `read` where they are, and `mismatch` otherwise.
pub(super) fn checksums(script: &[u8], bytes: &[u8]) -> &'static str {
  let agree = [&EBML_CRC, &OGG_CRC].into_iter().all(|parameters| {
    let mut whole = Crc32::new(parameters);
    whole.update(bytes);
    let mut pieces = Crc32::new(parameters);
    let mut rest = bytes;
    for length in script {
      let (piece, after) = rest.split_at_checked(usize::from(*length)).unwrap_or((rest, &[]));
      pieces.update(piece);
      rest = after;
    }
    pieces.update(rest);
    whole.value() == pieces.value()
  });
  if agree { READ } else { MISMATCH }
}
