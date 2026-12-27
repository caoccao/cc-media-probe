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

//! The four named levels of confidence that the maintainer chose before the G3.5 proposal, on 2026-12-02
//! (`docs/design/detection.md` section 4).

use super::constants::common::LEVELS;
use crate::model::Confidence;

/// How sure detection is of a format, in rising order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Level {
  /// One unit of a weak signature, after which the input ended.
  Low,
  /// A run of a weak signature that the input's end cut short, or a magic without its type field.
  Medium,
  /// A weak signature confirmed by its full run of consecutive units.
  High,
  /// A signature that only this format writes, read whole.
  Certain,
}

impl Level {
  /// The confidence of the level, the one that `LEVELS` pairs with it.
  pub(crate) fn confidence(self) -> Confidence {
    let paired = LEVELS.iter().find(|(level, _)| *level == self);
    paired.map_or(Confidence::CERTAIN, |(_, confidence)| *confidence)
  }
}
