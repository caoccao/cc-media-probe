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

//! The `CRC-32` element, the first of a master element, over everything that follows it there (RFC 8794, section
//! 11.3.1).
//!
//! The walk hands over each byte that it reads, and the checksum takes in those that it covers. A mismatch leaves the
//! element's values standing, beside a warning, as the maintainer chose at plan Phase 5's first part. The walk reads
//! what it passes over in an element that it entered for the checksum alone, since the checksum decides which of two
//! copies a report takes: the review of plan revision 308 read a corrupted `Tracks` win over an intact one behind it
//! for a byte of padding in both. The rest of an element behind damage is read for it too, as the review of revision
//! 309 asked, which found damage in a track to hide itself from the checksum around. What the walk passes over as a
//! whole is not checked, such as a cluster.

use super::constants::CHECKSUM_LENGTH;
use crate::utilities::{Crc32, EBML_CRC, widen};

/// What a checksum says of its master element, once the walk left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
  /// The bytes are those that were written.
  Matches,
  /// They are not.
  Differs,
  /// The walk did not read them all.
  Unread,
}

/// The checksum of a master element, as far as its bytes were read.
#[derive(Clone, Debug)]
pub(crate) struct Checksum {
  /// The value stored.
  stored: u32,
  /// The value of the bytes read so far.
  running: Crc32,
  /// The position of the next byte that it covers.
  next: u64,
}

impl Checksum {
  /// The checksum `stored`, least significant byte first, over the bytes from `next` on.
  pub(super) fn new(stored: [u8; CHECKSUM_LENGTH], next: u64) -> Checksum {
    Checksum {
      stored: u32::from_le_bytes(stored),
      running: Crc32::new(&EBML_CRC),
      next,
    }
  }

  /// Takes in `bytes`, read at `position`, as far as they are the next that it covers. The walk reads a header again
  /// that ended an element of unknown size, so the bytes before those are passed over. Bytes past the next one leave a
  /// gap, which nothing fills later.
  pub(super) fn observe(&mut self, position: u64, bytes: &[u8]) {
    let Some(known) = self.next.checked_sub(position) else {
      return;
    };
    let fresh = usize::try_from(known).ok().and_then(|known| bytes.get(known..));
    if let Some(fresh) = fresh {
      self.running.update(fresh);
      self.next = self.next.saturating_add(widen(fresh.len()));
    }
  }

  /// Whether the byte at `position` is the next that it covers, so that it can still tell something.
  pub(super) fn awaits(&self, position: u64) -> bool {
    self.next == position
  }

  /// What it says of a master element that ends at `end`.
  pub(super) fn verdict(&self, end: u64) -> Verdict {
    if self.next != end {
      Verdict::Unread
    } else if self.running.value() == self.stored {
      Verdict::Matches
    } else {
      Verdict::Differs
    }
  }
}
