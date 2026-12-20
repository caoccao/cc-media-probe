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

//! `H264Finding`, what the activation of an H.264 stream's first picture and the agreement of its candidates report
//! (`api.md` section 11.5), with the severity, the code and the message of its diagnostic: a damaged stream names the
//! identifier of the link that breaks the rules of activation and the identifiers of the sets read, candidates that
//! disagree name the fields that the sets give none of, and missing candidates say that the sets give no field.

use std::borrow::Cow;
use std::fmt::Write;

use super::constants::{
  ACTIVATION_CHANGED, ACTIVATION_DAMAGED_CODE, ACTIVATION_DELAYS, ACTIVATION_DISAGREEING, ACTIVATION_MESSAGE,
  ACTIVATION_PICTURE, ACTIVATION_SLICE, ACTIVATION_UNANSWERED, CANDIDATES_DISAGREE_CODE, CANDIDATES_DISAGREE_MESSAGE,
  CANDIDATES_MISSING_CODE, CANDIDATES_MISSING_MESSAGE, DISAGREEING_FIELDS, IDENTIFIERS_BEYOND, IDENTIFIERS_NONE,
  LIST_SEPARATOR, PICTURE_SETS_READ, SEQUENCE_SETS_READ,
};
use super::identifiers::Identifiers;
use super::resolution::Damage;
use crate::diagnostics::Severity;

/// What the activation of the first picture and the agreement of the candidates report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum H264Finding {
  /// The first picture's activation breaks its rules, so that the stream is damaged.
  Damaged {
    /// What breaks the rules.
    damage: Damage,
    /// The identifiers of the sequence parameter sets read, kept or not.
    sequences: Identifiers,
    /// The identifiers of the picture parameter sets read, kept or not.
    pictures: Identifiers,
  },
  /// The candidates disagree on the fields of this set, one bit for each of `DISAGREEING_FIELDS`, which the sets give
  /// none of.
  Disagreement(u16),
  /// Not every set that the first picture could activate was read and kept, and no observed activation names one, so
  /// that the sets give no field.
  CandidatesMissing,
}

impl H264Finding {
  /// The severity, the code and the message of the finding's diagnostic: a damaged stream is an error, and the other
  /// findings inform.
  pub(crate) fn description(self) -> (Severity, &'static str, Cow<'static, str>) {
    match self {
      H264Finding::Damaged {
        damage,
        sequences,
        pictures,
      } => {
        let mut message = String::new();
        let _ = match damage {
          Damage::Slice(identifier) => write!(message, "{ACTIVATION_SLICE} {identifier}, {ACTIVATION_UNANSWERED}"),
          Damage::Picture(identifier) => write!(message, "{ACTIVATION_PICTURE} {identifier}, {ACTIVATION_UNANSWERED}"),
          Damage::Message(identifier) => write!(message, "{ACTIVATION_MESSAGE} {identifier}, {ACTIVATION_UNANSWERED}"),
          Damage::Disagreement {
            message: named,
            picture,
          } => {
            write!(
              message,
              "{ACTIVATION_MESSAGE} {named} {ACTIVATION_DISAGREEING} {picture}"
            )
          }
          Damage::Changed(identifier) => write!(message, "{ACTIVATION_CHANGED} {identifier}"),
          Damage::Delays(identifier) => write!(message, "{ACTIVATION_DELAYS} {identifier}"),
        };
        let _ = write!(
          message,
          "; {SEQUENCE_SETS_READ}: {}; {PICTURE_SETS_READ}: {}",
          listed(&sequences),
          listed(&pictures)
        );
        (Severity::Error, ACTIVATION_DAMAGED_CODE, Cow::Owned(message))
      }
      H264Finding::Disagreement(fields) => {
        let names: Vec<&str> = DISAGREEING_FIELDS
          .iter()
          .enumerate()
          .filter(|&(index, _)| u32::try_from(index).is_ok_and(|bit| fields & 1_u16.wrapping_shl(bit) != 0))
          .map(|(_, name)| *name)
          .collect();
        let message = format!("{CANDIDATES_DISAGREE_MESSAGE}: {}", names.join(LIST_SEPARATOR));
        (Severity::Information, CANDIDATES_DISAGREE_CODE, Cow::Owned(message))
      }
      H264Finding::CandidatesMissing => (
        Severity::Information,
        CANDIDATES_MISSING_CODE,
        Cow::Borrowed(CANDIDATES_MISSING_MESSAGE),
      ),
    }
  }
}

/// The identifiers of `identifiers`, in ascending order and separated by commas, with any beyond 255 named together.
fn listed(identifiers: &Identifiers) -> String {
  let mut names: Vec<String> = identifiers.iter().map(|identifier| identifier.to_string()).collect();
  if identifiers.has_beyond() {
    names.push(IDENTIFIERS_BEYOND.to_owned());
  }
  if names.is_empty() {
    IDENTIFIERS_NONE.to_owned()
  } else {
    names.join(LIST_SEPARATOR)
  }
}
