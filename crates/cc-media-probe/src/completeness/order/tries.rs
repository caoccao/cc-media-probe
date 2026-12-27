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

//! `Tries`, how much of what a result leaves open reading tries (`json-output.md` section 7.2).

use crate::completeness::constants::{FEWEST_TRIES, MOST_EVENTS_TRIED};

/// How many of the ways to explain a result reading tries, by the events that each puts in order.
pub(crate) struct Tries {
  /// The events of one try.
  size: usize,
  /// Those that can be tried still.
  left: usize,
}

impl Tries {
  /// As many as a result of `size` events allows, a few at least, since one way takes a try of its own and one for each
  /// order.
  pub(crate) fn of(size: usize) -> Tries {
    let size = size.max(1);
    Tries {
      size,
      left: MOST_EVENTS_TRIED.max(size.saturating_mul(FEWEST_TRIES)),
    }
  }

  /// How many more there are.
  pub(super) fn count(&self) -> usize {
    self.left.checked_div(self.size).unwrap_or_default()
  }

  /// Takes one more, where there is one.
  pub(crate) fn take(&mut self) -> bool {
    let left = self.left.checked_sub(self.size);
    self.left = left.unwrap_or(self.left);
    left.is_some()
  }
}
