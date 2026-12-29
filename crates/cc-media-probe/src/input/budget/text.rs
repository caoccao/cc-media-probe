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

//! Text and bytes that the report keeps, read from the input: charged to the retained data before they are reserved
//! and held at exactly their length, so that their charge is their length (plan section 7.5, "Charge before
//! reserving"), and moved into the report later rather than copied ("Changing owner"). A text that a format decodes
//! is decoded by its rules (`crate::utilities::decode_text`), and bytes that do not decode are kept as they are
//! (G3.4); a text read as UTF-8 with U+FFFD is kept at the length that a lossy read gives it.

use super::Budget;
use super::growth::Counter;
use super::growth::Storage;
use crate::Limit;

/// The length of `bytes` read as text with U+FFFD for each sequence that is not UTF-8, as
/// `String::from_utf8_lossy` reads them: the display string of a path that is not Unicode (`api.md` section 6.15).
/// Windows measures such a path by its 16-bit units, so there only what repository and fuzz builds have needs it.
#[cfg(any(not(windows), fuzzing, cc_media_probe_repository))]
pub(crate) fn lossy_length(bytes: &[u8]) -> usize {
  bytes
    .utf8_chunks()
    .map(|chunk| {
      let replaced = if chunk.invalid().is_empty() {
        0
      } else {
        char::REPLACEMENT_CHARACTER.len_utf8()
      };
      chunk.valid().len().saturating_add(replaced)
    })
    .fold(0, usize::saturating_add)
}

impl Budget {
  /// An empty text or byte buffer with room for exactly `length` bytes, charged to the retained data at its real
  /// capacity before it is reserved. Where the charge does not fit, the limit is named and marked; an allocator that
  /// refuses the reservation names the working memory, and the charge is returned either way.
  pub(crate) fn reserve_kept<Buffer: Storage<Item = u8>>(&mut self, length: usize) -> Result<Buffer, Limit> {
    self
      .reserve_counted(Counter::RetainedData, length)
      .inspect_err(|limit| self.exhaust(limit))
  }

  /// An empty text with room for exactly `length` bytes, charged as `reserve_kept` charges it.
  pub(crate) fn reserve_text(&mut self, length: usize) -> Result<String, Limit> {
    self.reserve_kept(length)
  }

  /// What `fill` writes into a text or byte buffer of exactly `length` bytes, charged to the retained data before it
  /// is reserved, beside `entry` bytes for what keeps it. Where a charge does not fit, nothing is kept and the limit
  /// is named and marked; an allocator that refuses the reservation names the working memory, and every charge is
  /// returned either way.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  fn retain<Buffer: Storage<Item = u8>>(
    &mut self,
    entry: u64,
    length: usize,
    fill: impl FnOnce(&mut Buffer),
  ) -> Result<Buffer, Limit> {
    self.charge_retained(entry)?;
    let mut kept = self
      .reserve_kept(length)
      .inspect_err(|_| self.release_retained(entry))?;
    fill(&mut kept);
    Ok(kept)
  }

  /// The text of `bytes`, with U+FFFD for each sequence that is not UTF-8, kept as `retain` keeps it beside `entry`
  /// bytes.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn retain_text(&mut self, bytes: &[u8], entry: u64) -> Result<String, Limit> {
    self.retain(entry, lossy_length(bytes), |text: &mut String| {
      for chunk in bytes.utf8_chunks() {
        text.push_str(chunk.valid());
        if !chunk.invalid().is_empty() {
          text.push(char::REPLACEMENT_CHARACTER);
        }
      }
    })
  }

  /// The bytes `bytes`, kept as `retain` keeps them beside `entry` bytes, such as an undecoded text's.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn retain_bytes(&mut self, bytes: &[u8], entry: u64) -> Result<Vec<u8>, Limit> {
    self.retain(entry, bytes.len(), |kept: &mut Vec<u8>| kept.extend_from_slice(bytes))
  }

  /// A copy of `text` for the report to keep, such as a reason's detail: charged to the retained data at its real
  /// capacity before it is reserved, at exactly its length, or the limit named, without marking it, where it does
  /// not fit, so nothing is copied that no charge covers.
  pub(crate) fn try_retain_copy(&mut self, text: &str) -> Result<String, Limit> {
    self.copy_counted(Counter::RetainedData, text)
  }

  /// A copy of `text` that the walk holds until it knows whether a report keeps it, such as the detail of a reason
  /// before the stream inventory: charged to the working memory as `try_retain_copy` charges the retained data.
  pub(crate) fn try_hold_copy(&mut self, text: &str) -> Result<String, Limit> {
    self.copy_counted(Counter::WorkingMemory, text)
  }

  /// A copy of `text`, charged to `counter` at its real capacity before it is reserved.
  fn copy_counted(&mut self, counter: Counter, text: &str) -> Result<String, Limit> {
    let mut copy: String = self.reserve_counted(counter, text.len())?;
    copy.push_str(text);
    Ok(copy)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
#[cfg(test)]
mod tests {
  use super::lossy_length;
  use crate::input::Budget;
  use crate::{Limit, Limits};

  #[test]
  fn keeps_text_at_exactly_its_length_as_a_lossy_read_gives_it() {
    for bytes in [&b"Concert"[..], b"caf\xe9", b"\xff\xfe", b"", b"ok\xc3"] {
      let expected = String::from_utf8_lossy(bytes);
      assert_eq!(lossy_length(bytes), expected.len());
      let mut budget = Budget::new(&Limits::new());
      let text = budget.retain_text(bytes, 5).unwrap();
      assert_eq!((text.as_str(), text.capacity()), (expected.as_ref(), expected.len()));
      let charged = u64::try_from(expected.len()).unwrap() + 5;
      assert_eq!(budget.usage().retained_data(), charged);
    }
  }

  #[test]
  fn keeps_text_and_bytes_at_exactly_their_length() {
    let mut budget = Budget::new(&Limits::new());
    let text = budget.reserve_text(7).unwrap();
    assert_eq!((text.len(), text.capacity()), (0, 7));
    let bytes = budget.retain_bytes(b"caf\xe9", 5).unwrap();
    assert_eq!((bytes.as_slice(), bytes.capacity()), (&b"caf\xe9"[..], 4));
    assert_eq!(budget.usage().retained_data(), 7 + 4 + 5);
  }

  #[test]
  fn keeps_nothing_that_the_retained_data_cannot_hold() {
    let mut budget = Budget::new(&Limits::new().with_retained_data(10));
    assert_eq!(budget.retain_bytes(b"seven!!", 3).unwrap(), b"seven!!");
    assert_eq!(budget.retain_bytes(b"", 1), Err(Limit::RetainedData));
    budget.release_retained(10);
    assert_eq!(budget.retain_bytes(b"eleven bytes", 0), Err(Limit::RetainedData));
    assert_eq!(budget.retain_bytes(b"nine byte", 2), Err(Limit::RetainedData));
    assert_eq!(budget.retain_text(b"nine\xffbyte", 0), Err(Limit::RetainedData));
    assert_eq!(budget.reserve_text(11), Err(Limit::RetainedData));
    assert_eq!(budget.usage().retained_data(), 0);
    assert_eq!(budget.exhausted(), [Limit::RetainedData]);
  }
}
