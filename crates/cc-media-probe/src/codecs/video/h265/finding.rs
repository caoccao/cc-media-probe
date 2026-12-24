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

//! `H265Finding`, what the activation of an H.265 stream's first picture and the agreement of its candidates report,
//! with the severity, the code and the message of its diagnostic, as H.264's does (`api.md` sections 11.5 and 11.6).

use std::borrow::Cow;

use super::activation::Damage;
use super::constants::{
  ACTIVATION_DAMAGED_CODE, CANDIDATES_DISAGREE_CODE, CANDIDATES_DISAGREE_MESSAGE, CANDIDATES_MISSING_CODE,
  CANDIDATES_MISSING_MESSAGE,
};
use crate::codecs::video::parameter_sets::agreement::disagreeing_fields;
use crate::codecs::video::parameter_sets::constants::{ACTIVATION_PICTURE, ACTIVATION_SLICE};
use crate::codecs::video::parameter_sets::identifiers::{Identifiers, unanswered};
use crate::diagnostics::Severity;

/// What the activation of the first picture and the agreement of the candidates report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum H265Finding {
  /// The first picture's activation breaks its rules, so that the stream is damaged.
  Damaged {
    /// What breaks the rules.
    damage: Damage,
    /// The identifiers of the sequence parameter sets read, kept or not.
    sequences: Identifiers,
    /// The identifiers of the picture parameter sets read, kept or not.
    pictures: Identifiers,
  },
  /// The candidates disagree on the fields of this set, one bit for each, which the sets give none of.
  Disagreement(u16),
  /// Not every sequence parameter set that the first picture could activate was read and kept, so that the sets give no
  /// field. A video or picture parameter set gives none, so that one omitted does not matter here (the maintainer's
  /// choice at the review of revision 250 of plan Phase 4, task 9).
  CandidatesMissing,
}

impl H265Finding {
  /// The severity, the code and the message of the finding's diagnostic.
  pub(crate) fn description(self) -> (Severity, &'static str, Cow<'static, str>) {
    let (code, message) = match self {
      H265Finding::Damaged {
        damage,
        sequences,
        pictures,
      } => {
        let (link, identifier) = match damage {
          Damage::Slice(identifier) => (ACTIVATION_SLICE, identifier),
          Damage::Picture(identifier) => (ACTIVATION_PICTURE, identifier),
        };
        let message = unanswered(link, identifier, (&sequences, &pictures));
        return (Severity::Error, ACTIVATION_DAMAGED_CODE, Cow::Owned(message));
      }
      H265Finding::Disagreement(fields) => {
        let message = format!("{CANDIDATES_DISAGREE_MESSAGE}: {}", disagreeing_fields(fields));
        (CANDIDATES_DISAGREE_CODE, Cow::Owned(message))
      }
      H265Finding::CandidatesMissing => (CANDIDATES_MISSING_CODE, Cow::Borrowed(CANDIDATES_MISSING_MESSAGE)),
    };
    (Severity::Information, code, message)
  }
}
