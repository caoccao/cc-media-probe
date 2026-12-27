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

//! How characters fit a template, which the subtitle lines' templates and the XML prolog's productions give
//! (`docs/design/detection.md` section 5.3): whole, cut short with the least characters that complete it, or ruled out.

/// How characters fit a template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
  /// The template matched up to this position.
  Whole(usize),
  /// The characters end inside it, and at least this many more complete it.
  Short(usize),
  /// A character rules it out.
  Mismatch,
}

impl Fit {
  /// The best of several fits of the same characters: a whole one, or the least short one.
  pub(crate) fn best(fits: impl IntoIterator<Item = Fit>) -> Fit {
    let mut best = Fit::Mismatch;
    for fit in fits {
      best = match (best, fit) {
        (Fit::Whole(_), _) | (Fit::Short(_), Fit::Mismatch) => best,
        (_, Fit::Whole(_)) | (Fit::Mismatch, _) => fit,
        (Fit::Short(first), Fit::Short(second)) => Fit::Short(first.min(second)),
      };
    }
    best
  }

  /// The same fit with `more` characters needed after it, where it is short.
  #[must_use]
  pub(crate) fn then(self, more: usize) -> Fit {
    match self {
      Fit::Short(needed) => Fit::Short(needed.saturating_add(more)),
      other => other,
    }
  }

  /// The characters that complete it, where it is short.
  pub(crate) fn needed(self) -> Option<usize> {
    match self {
      Fit::Short(needed) => Some(needed),
      Fit::Whole(_) | Fit::Mismatch => None,
    }
  }
}
