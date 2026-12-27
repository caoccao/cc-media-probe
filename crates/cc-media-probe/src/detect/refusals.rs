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

//! The reads of detection's latest pass that a limit refused (`docs/design/detection.md` section 5.1), each kept by
//! the offset of the first byte that it lacked, which is where a rule that asked for the range misses it, so that a
//! rule that waits names the limit that refused its own range, as the second review of plan Phase 3, task 18, asked:
//! the first refusal of a whole detection named the working memory for every rule, where a read for a rule that the
//! bytes read then ruled out was refused room, and the rule that still waited lacked its bytes for the read
//! allowance alone. The last pass learned nothing, so it asked for every range that a rule still lacks, and its
//! refusals are the ones that keep the rules waiting. A byte that the allowance refused to one read lacks it for every
//! rule, whatever the working memory refused to a longer read from it: no read gives it before the allowance is
//! raised. The records need no buffer: a pass reads at most `REFUSAL_SLOTS` ranges, each until its first refusal.
//!
//! Where reading stopped for a limit is the least position of a read that it refused in the whole detection, which a
//! probe's error gives (`api.md` section 10.1): a read allowance of 20 bytes stops at 20 whichever ranges the rules
//! asked for after it, as the review of the task's first part asked, and one of 9 bytes stops at 9 where the last
//! pass asked only for the bytes after the least tag that a header cut at its ninth byte allows.

use super::constants::common::{REFUSAL_KINDS, REFUSAL_SLOTS};
use crate::input::{Refusal, Refused};

/// The reads of one pass that a limit refused, each with the offset of the first byte that it lacked, and for each
/// limit the read that it refused least far into the input in the whole detection.
#[derive(Debug)]
pub(crate) struct Refusals {
  kept: [(usize, Refusal); REFUSAL_SLOTS],
  count: usize,
  stops: [Option<Refused>; REFUSAL_KINDS],
}

impl Refusals {
  /// No refusal yet.
  pub(crate) fn new() -> Refusals {
    let (kept, count, stops) = ([(0, Refusal::BytesRead); REFUSAL_SLOTS], 0, [None; REFUSAL_KINDS]);
    Refusals { kept, count, stops }
  }

  /// Forgets the refusals of the last pass, as a new pass begins, but not where reading stopped for each limit.
  pub(crate) fn clear(&mut self) {
    self.count = 0;
  }

  /// The refusals of the latest pass.
  fn kept(&self) -> &[(usize, Refusal)] {
    self.kept.get(..self.count).unwrap_or_default()
  }

  /// Keeps that a limit refused the read of `refused`, which left detection without the byte at `offset` and those
  /// after it.
  pub(crate) fn keep(&mut self, offset: usize, refused: Refused) {
    let limit = |stop: &Option<Refused>| stop.is_none_or(|stop| stop.refusal == refused.refusal);
    if let Some(stop) = self.stops.iter_mut().find(|stop| limit(stop))
      && stop.is_none_or(|stop| refused.position < stop.position)
    {
      *stop = Some(refused);
    }
    if let Some(slot) = self.kept.get_mut(self.count) {
      *slot = (offset, refused.refusal);
      self.count = self.count.saturating_add(1);
    }
  }

  /// The limit that kept the byte at `offset` from detection: of the reads of the latest pass that lacked it first,
  /// or of them all where none did, the working memory where it refused each, and otherwise the read allowance; the
  /// allowance where no limit refused a read.
  pub(crate) fn refusal(&self, offset: usize) -> Refusal {
    let lacked_first = self.kept().iter().any(|(at, _)| *at == offset);
    let mut refusals = self
      .kept()
      .iter()
      .filter(|(at, _)| !lacked_first || *at == offset)
      .map(|(_, refusal)| *refusal)
      .peekable();
    let some = refusals.peek().is_some();
    if some && refusals.all(|refusal| refusal == Refusal::WorkingMemory) {
      Refusal::WorkingMemory
    } else {
      Refusal::BytesRead
    }
  }

  /// Where reading stopped for `refusal`: the least position of a read that it refused in the whole detection, which
  /// the block cache aligns.
  pub(crate) fn stop(&self, refusal: Refusal) -> Option<u64> {
    self
      .stops
      .iter()
      .flatten()
      .find(|stop| stop.refusal == refusal)
      .map(|stop| stop.position)
  }
}
