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

//! The check of an MLP sync: the exclusive or of its nibbles, which `check_nibble` makes 0xF over every item that a
//! minor sync has, the substream directory among them and `major_sync_info()` left out (the Dolby TrueHD high-level
//! bitstream description, section 4.1).

use super::constants::{NIBBLE_BITS, NIBBLE_MASK};

/// The nibbles of `bytes` combined by exclusive or.
pub(crate) fn nibbles(bytes: &[u8]) -> u32 {
  bytes.iter().fold(0_u32, |combined, byte| {
    combined ^ u32::from(byte.checked_shr(NIBBLE_BITS).unwrap_or_default()) ^ u32::from(byte & NIBBLE_MASK)
  })
}

#[cfg(test)]
mod tests {
  use super::nibbles;

  #[test]
  fn combines_every_nibble() {
    assert_eq!(nibbles(&[]), 0);
    assert_eq!(nibbles(&[0x80, 0x40, 0x12, 0x34]), 0x8 ^ 0x4 ^ 0x1 ^ 0x2 ^ 0x3 ^ 0x4);
    assert_eq!(nibbles(&[0xFF]), 0);
  }
}
