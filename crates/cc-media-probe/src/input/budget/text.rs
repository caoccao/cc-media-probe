/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! Text that the report keeps, read from the input: charged to the retained data before it is reserved and held at
//! exactly its length, so that its charge is its length (plan section 7.5, "Charge before reserving"), and moved
//! into the report later rather than copied ("Changing owner").

use super::Budget;
use super::growth::Counter;
use crate::Limit;
use crate::utilities::widen;

/// The length of `bytes` read as text with U+FFFD for each sequence that is not UTF-8, as
/// `String::from_utf8_lossy` reads them.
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
  /// An empty text with room for exactly `length` bytes, charged to the retained data at its real capacity before it
  /// is reserved. Where the charge does not fit, the limit is named and marked; an allocator that refuses the
  /// reservation names the working memory, and the charge is returned either way.
  pub(crate) fn reserve_text(&mut self, length: usize) -> Result<String, Limit> {
    let mut text = String::new();
    self
      .try_charge_capacity(Counter::RetainedData, widen(length), || {
        text.try_reserve_exact(length).ok()?;
        Some(widen(text.capacity()))
      })
      .inspect_err(|limit| self.exhaust(limit))?;
    Ok(text)
  }

  /// The text of `bytes`, with U+FFFD for each sequence that is not UTF-8, held at exactly its length and charged to
  /// the retained data before it is reserved, beside `entry` bytes for what keeps it. Where the charge does not fit,
  /// the text is not kept and the limit is named and marked; an allocator that refuses the reservation names the
  /// working memory, and the charge is returned either way.
  pub(crate) fn retain_text(&mut self, bytes: &[u8], entry: u64) -> Result<String, Limit> {
    self.charge_retained(entry)?;
    let mut text = self
      .reserve_text(lossy_length(bytes))
      .inspect_err(|_| self.release_retained(entry))?;
    for chunk in bytes.utf8_chunks() {
      text.push_str(chunk.valid());
      if !chunk.invalid().is_empty() {
        text.push(char::REPLACEMENT_CHARACTER);
      }
    }
    Ok(text)
  }
}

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
  fn keeps_no_text_that_the_retained_data_cannot_hold() {
    let mut budget = Budget::new(&Limits::new().with_retained_data(10));
    assert_eq!(budget.retain_text(b"seven!!", 3).unwrap(), "seven!!");
    assert_eq!(budget.retain_text(b"", 1), Err(Limit::RetainedData));
    budget.release_retained(10);
    assert_eq!(budget.retain_text(b"eleven bytes", 0), Err(Limit::RetainedData));
    assert_eq!(budget.usage().retained_data(), 0);
    assert_eq!(budget.exhausted(), [Limit::RetainedData]);
  }
}
