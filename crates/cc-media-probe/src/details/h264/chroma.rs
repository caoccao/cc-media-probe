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

//! ITU-T H.264, section 7.3.2.2: whether the sequence parameter set of each identifier read last is 4:4:4, which a
//! picture parameter set's scaling lists depend on, as the reader notes it while it reads the sets and as the details
//! find it among the configuration record's sets, in one pass either way (the review of revision 221 of plan Phase 4,
//! task 8).

use super::H264SequenceParameterSetFields;
use super::constants::{FOUR_FOUR_FOUR, SEQUENCE_IDENTIFIERS};

/// Whether the sequence parameter set of each identifier of 0 to 31 read last is 4:4:4, one bit for each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Chroma {
  /// The identifiers of the sets read.
  known: u32,
  /// The identifiers of the sets read that are 4:4:4.
  four_four_four: u32,
}

impl Chroma {
  /// No set read: the chroma format of a record that a sample's walk does not know.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) const fn unknown() -> Self {
    Self {
      known: 0,
      four_four_four: 0,
    }
  }

  /// Whether the set of `identifier` read last is 4:4:4, where one was read.
  pub(crate) fn of(self, identifier: u32) -> Option<bool> {
    let bit = 1_u32.checked_shl(identifier)?;
    (self.known & bit != 0).then_some(self.four_four_four & bit != 0)
  }

  /// Notes the chroma format of `set` by its identifier; one beyond 31 names no set.
  pub(crate) fn note<Origin>(&mut self, set: &H264SequenceParameterSetFields<Origin>) {
    let Some(identifier) = set.sequence_parameter_set_identifier.map(|identifier| identifier.0) else {
      return;
    };
    if identifier >= SEQUENCE_IDENTIFIERS {
      return;
    }
    let bit = 1_u32.wrapping_shl(identifier);
    self.known |= bit;
    if set.chroma_format_indication == Some(FOUR_FOUR_FOUR) {
      self.four_four_four |= bit;
    } else {
      self.four_four_four &= !bit;
    }
  }
}
