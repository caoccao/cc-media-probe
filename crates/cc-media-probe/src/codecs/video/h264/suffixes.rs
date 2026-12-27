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

//! ITU-T H.264, section 9.1: the values that a buffering-period message's `seq_parameter_set_id` may still take while
//! the walk reads its Exp-Golomb code, told apart by the bits of its suffix still to read (the review of revision 233
//! of plan Phase 4, task 8). At one length of the code, the identifier is the lowest of the length's range and the
//! value of those bits, so that each identifier that a set of the walk names fixes them, and the identifiers that no
//! set names are the values of the subtrees of the suffix that hold no named one: the whole range where no set is
//! named, and otherwise each subtree whose prefix differs from a named value's in its last bit alone and starts no
//! named value, whose free bits may then take any value.

use super::escaping::Pattern;
use crate::details::h264::constants::MOST_KEPT_SETS;

/// The suffix values of the identifiers that the walk's sets name within one length's range of the code, at most one
/// for each set kept.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Named {
  /// The values, of which the first `count` are named.
  values: [u64; MOST_KEPT_SETS],
  /// The values named.
  count: usize,
}

impl Named {
  /// The same values and `value`, the suffix value of another identifier named.
  pub(super) fn with(mut self, value: u64) -> Self {
    if let Some(slot) = self.values.get_mut(self.count) {
      (*slot, self.count) = (value, self.count.saturating_add(1));
    }
    self
  }

  /// The values named.
  fn values(&self) -> &[u64] {
    self.values.get(..self.count).unwrap_or_default()
  }

  /// The patterns of a suffix of `width` bits whose values no set names, each subtree once: the whole suffix free
  /// where no set is named, and otherwise each prefix that differs from a named value's in its last bit alone and
  /// that no named value starts with.
  pub(super) fn unnamed(&self, width: u64) -> impl Iterator<Item = Pattern> + '_ {
    let values = self.values();
    let whole = values.is_empty().then_some(Pattern::default());
    let subtrees = (0..values.len()).flat_map(move |index| {
      (1..=width).filter_map(move |count| {
        // The first `count` bits of a value's suffix.
        let prefix = |value: u64| value.checked_shr(u32::try_from(width.saturating_sub(count)).ok()?);
        let own = prefix(*values.get(index)?)?;
        let sibling = own ^ 1;
        let named = values.iter().any(|&other| prefix(other) == Some(sibling));
        // A value before this one whose prefix is the same gave the subtree already.
        let given = values.get(..index)?.iter().any(|&other| prefix(other) == Some(own));
        (!named && !given).then_some(Pattern { count, value: sibling })
      })
    });
    whole.into_iter().chain(subtrees)
  }
}
