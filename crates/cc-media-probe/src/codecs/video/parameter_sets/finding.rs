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

//! `SetsFinding`, what the activation of an H.265 or H.266 stream's first picture and the agreement of its candidates
//! report, with the severity, the code and the message of its diagnostic, as H.264's does (`api.md` sections 11.5 to
//! 11.7; R36).

use std::borrow::Cow;

use super::agreement::disagreeing_fields;
use super::constants::{ACTIVATION_PICTURE, CANDIDATES_DISAGREE_MESSAGE, CANDIDATES_MISSING_MESSAGE};
use super::identifiers::{Identifiers, unanswered};
use super::search::Damage;
use crate::diagnostics::Severity;

/// What the activation of the first picture and the agreement of the candidates report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SetsFinding {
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

/// The codes of a codec's diagnostics, and the words of their messages in which the codecs differ.
pub(crate) struct FindingCodes {
  /// What names the first picture's picture parameter set, at the start of the message where no set answers it: the
  /// first slice's header, or, in H.266, the picture's.
  pub(crate) header: &'static str,
  /// A first picture's activation that breaks its rules, so that the stream is damaged.
  pub(crate) damaged: &'static str,
  /// Candidates that disagree on a field.
  pub(crate) disagree: &'static str,
  /// A header whose sets give no field, since not every candidate, a sequence parameter set, was read and kept.
  pub(crate) missing: &'static str,
}

impl SetsFinding {
  /// The severity, the code of `codes` and the message of the finding's diagnostic.
  pub(crate) fn description(self, codes: &FindingCodes) -> (Severity, &'static str, Cow<'static, str>) {
    let (code, message) = match self {
      SetsFinding::Damaged {
        damage,
        sequences,
        pictures,
      } => {
        let (link, identifier) = match damage {
          Damage::Slice(identifier) => (codes.header, identifier),
          Damage::Picture(identifier) => (ACTIVATION_PICTURE, identifier),
        };
        let message = unanswered(link, identifier, (&sequences, &pictures));
        return (Severity::Error, codes.damaged, Cow::Owned(message));
      }
      SetsFinding::Disagreement(fields) => {
        let message = format!("{CANDIDATES_DISAGREE_MESSAGE}: {}", disagreeing_fields(fields));
        (codes.disagree, Cow::Owned(message))
      }
      SetsFinding::CandidatesMissing => (codes.missing, Cow::Borrowed(CANDIDATES_MISSING_MESSAGE)),
    };
    (Severity::Information, code, message)
  }
}
