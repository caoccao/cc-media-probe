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

//! The findings that the walk of a stream's own data keeps of what it read and did not keep, one bit for each of a
//! codec's list in storage of a fixed size, each given once (the reviews of revisions 215 and 224 of plan Phase 4, task
//! 8; R36).

use crate::codecs::CodecFinding;

/// The findings given, one bit for each of a codec's list, which every method takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FindingSet(u64);

/// The bit of the finding at `index` of its list.
fn bit(index: usize) -> u64 {
  u32::try_from(index)
    .ok()
    .and_then(|place| 1_u64.checked_shl(place))
    .unwrap_or_default()
}

impl FindingSet {
  /// Adds `finding`, one of `list`.
  pub(crate) fn add(&mut self, list: &[CodecFinding], finding: CodecFinding) {
    if let Some(index) = list.iter().position(|known| *known == finding) {
      self.0 |= bit(index);
    }
  }

  /// Adds the findings of `other`, of the same list.
  pub(crate) fn join(&mut self, other: Self) {
    self.0 |= other.0;
  }

  /// The findings given, in the order of `list`.
  pub(crate) fn findings(self, list: &'static [CodecFinding]) -> impl Iterator<Item = CodecFinding> {
    let given = move |index: usize| self.0 & bit(index) != 0;
    list
      .iter()
      .enumerate()
      .filter(move |&(index, _)| given(index))
      .map(|(_, finding)| *finding)
  }
}
