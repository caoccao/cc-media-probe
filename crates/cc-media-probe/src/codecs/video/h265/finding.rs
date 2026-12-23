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

//! `H265Finding`, what the agreement of an H.265 stream's candidates reports, with the severity, the code and the
//! message of its diagnostic, as H.264's does (`api.md` section 11.5).

use std::borrow::Cow;

use super::constants::{
  CANDIDATES_DISAGREE_CODE, CANDIDATES_DISAGREE_MESSAGE, CANDIDATES_MISSING_CODE, CANDIDATES_MISSING_MESSAGE,
};
use crate::codecs::video::parameter_sets::agreement::disagreeing_fields;
use crate::diagnostics::Severity;

/// What the agreement of the candidates reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum H265Finding {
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
      H265Finding::Disagreement(fields) => {
        let message = format!("{CANDIDATES_DISAGREE_MESSAGE}: {}", disagreeing_fields(fields));
        (CANDIDATES_DISAGREE_CODE, Cow::Owned(message))
      }
      H265Finding::CandidatesMissing => (CANDIDATES_MISSING_CODE, Cow::Borrowed(CANDIDATES_MISSING_MESSAGE)),
    };
    (Severity::Information, code, message)
  }
}
