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

//! The fields a codec header can give together, including a prefix left by a cut and the common
//! version rule for a newer writer (JSON guide section 8).

use crate::completeness::{HeaderState, HeaderStatus, Identification};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
  Invalid,
  Empty,
  Prefix,
  /// A valid prefix whose last field already proves malformed syntax.
  Malformed,
  Complete,
  /// A later version. Only a parser that stopped at its version may report `unsupported_version`.
  Future {
    stopped: bool,
  },
}

impl Shape {
  pub(crate) fn fits(self, status: &HeaderStatus) -> bool {
    if self == Self::Invalid {
      return false;
    }
    match (status.state(), status.identification()) {
      (HeaderState::Identified, Some(Identification::UnsupportedVersion)) => self == Self::Future { stopped: true },
      (HeaderState::Identified, Some(Identification::Unrecognized(_)))
      | (HeaderState::Unrecognized(_) | HeaderState::Malformed, _) => true,
      (HeaderState::Parsed | HeaderState::PartiallyParsedByDesign, _) if matches!(self, Self::Future { .. }) => true,
      (HeaderState::Parsed, _) => self == Self::Complete,
      (HeaderState::PartiallyParsedForLackOfBytes, _) => !matches!(self, Self::Empty | Self::Malformed),
      _ => self == Self::Empty,
    }
  }

  /// An impossible declared size must be the last field of an otherwise valid prefix.
  pub(crate) fn at_bad_size(self, following_field: bool) -> Self {
    if self == Self::Prefix && !following_field {
      Self::Malformed
    } else {
      Self::Invalid
    }
  }

  /// A complete sequence, a leading prefix, or no fields. An isolated later field is never a prefix.
  pub(crate) fn sequence(read: &[bool]) -> Self {
    if read.iter().skip_while(|&&field| field).any(|&field| field) {
      Self::Invalid
    } else if read.first() != Some(&true) {
      Self::Empty
    } else if read.last() == Some(&true) {
      Self::Complete
    } else {
      Self::Prefix
    }
  }
}
