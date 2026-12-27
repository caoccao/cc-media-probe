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

//! Which validation check of `docs/design/detection.md` section 10 each format that `0.1.0` probes has (plan section
//! 8.3: "Each probed candidate has a validation check"), and the highest level of its entry's rule. A detect-only
//! format has none; each later release adds the check of each format that it begins to probe, in that phase.

use super::avi::avi;
use super::ebml::ebml;
use super::iso::iso;
use super::state::{Checked, Position};
use crate::Format;
use crate::detect::constants::checks::FORMAT_CHECKS;
use crate::detect::constants::containers::{MATROSKA_DOCUMENT_TYPE, WEBM_DOCUMENT_TYPE};
use crate::detect::held::Held;
use crate::detect::level::Level;

/// A validation check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Check {
  /// The ISO base media family's, of MP4, 3GPP, 3GPP2, F4V and QuickTime.
  Iso,
  /// AVI's.
  Avi,
  /// Matroska's.
  Matroska,
  /// WebM's.
  WebM,
}

impl Check {
  /// The check of `format` and the highest level that its entry's rule reaches, where this release probes it.
  pub(crate) fn of(format: &Format) -> Option<(Check, Level)> {
    FORMAT_CHECKS
      .iter()
      .find(|(known, ..)| known == format)
      .map(|(_, check, highest)| (*check, *highest))
  }

  /// The check over `held`, from the structure at `from`: its start where `from` is the default position, or where an
  /// earlier run of the same check stopped.
  pub(crate) fn run(self, held: &Held, from: Position) -> Checked {
    match self {
      Self::Iso => iso(held, from.at),
      Self::Avi => avi(held, from.at),
      Self::Matroska => ebml(held, from, MATROSKA_DOCUMENT_TYPE),
      Self::WebM => ebml(held, from, WEBM_DOCUMENT_TYPE),
    }
  }
}
