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

//! Which validation check of section 10 of the proposal each format that the release probes has, which this model
//! runs for every one of them, as the maintainer chose at the sixth review of the proposal, which read an ambiguous
//! detection reach the AVI check that the model took as passing.

use crate::check::avi::avi;
use crate::check::ebml::{matroska, webm};
use crate::check::iso::iso;
use crate::check::state::{Checked, Position};
use crate::constants::checks::ENTRY_CHECKS;
use crate::input::Input;

/// A validation check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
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
  /// The check of the entry named `name`, where the release probes it.
  #[must_use]
  pub fn of(name: &str) -> Option<Self> {
    ENTRY_CHECKS
      .iter()
      .find(|(entry, _)| *entry == name)
      .map(|(_, check)| *check)
  }

  /// The check over `input`, from the structure at `from`: its start where `from` is the default position, or where an
  /// earlier run of the same check stopped.
  #[must_use]
  pub fn run(self, input: &Input, from: Position) -> Checked {
    match self {
      Self::Iso => iso(input, from.at),
      Self::Avi => avi(input, from.at),
      Self::Matroska => matroska(input, from),
      Self::WebM => webm(input, from),
    }
  }
}
