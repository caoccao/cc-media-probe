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

//! The block of a detection (`docs/design/cli.md` section 8.5): the input's name, the outcome by its stable name,
//! and the lines of that outcome, each left out where its value is absent.

use cc_media_probe::Detection;
use cc_media_probe::model::{Candidate, DetectionOutcome, Hint};

use super::completeness::reason_text;
use super::lines::labeled;
use crate::constants::layout::{
  BYTES_NEEDED_LABEL, CANDIDATE_LABEL, CONFIDENCE_LABEL, FORMAT_LABEL, HINT_LABEL, LIST_SEPARATOR, NOT_VERIFIED,
  OUTCOME_LABEL, REASON_LABEL, SUPPORT_LABEL,
};

/// The lines of the block of `detection`, the input's `name` first.
pub(super) fn detection_block(name: &str, detection: &Detection) -> Vec<String> {
  let mut lines = vec![name.to_owned(), labeled(OUTCOME_LABEL, detection.outcome().as_str())];
  match detection.outcome() {
    DetectionOutcome::Identified => {
      if let Some(format) = detection.format() {
        lines.push(labeled(FORMAT_LABEL, format.name()));
        lines.extend(format.support().map(|support| labeled(SUPPORT_LABEL, support.as_str())));
      }
      lines.extend(
        detection
          .confidence()
          .map(|confidence| labeled(CONFIDENCE_LABEL, &confidence.value().to_string())),
      );
    }
    DetectionOutcome::FamilyOnly => {
      lines.extend(detection.format().map(|format| labeled(FORMAT_LABEL, format.name())));
    }
    DetectionOutcome::Ambiguous => {
      lines.extend(
        detection
          .candidates()
          .iter()
          .map(|candidate| labeled(CANDIDATE_LABEL, &candidate_text(candidate))),
      );
    }
    DetectionOutcome::HintOnly => {
      lines.extend(detection.hint().map(|hint| labeled(HINT_LABEL, &hint_text(hint))));
    }
    DetectionOutcome::InsufficientData => {
      lines.extend(
        detection
          .bytes_needed()
          .map(|needed| labeled(BYTES_NEEDED_LABEL, &needed.to_string())),
      );
      lines.extend(
        detection
          .insufficient_reason()
          .map(|reason| labeled(REASON_LABEL, &reason_text(reason))),
      );
    }
    _ => {}
  }
  lines
}

/// A candidate's value: the format's name, then `, confidence` and the number of its confidence.
fn candidate_text(candidate: &Candidate) -> String {
  let confidence = candidate.confidence().value();
  format!(
    "{}{LIST_SEPARATOR}{CONFIDENCE_LABEL} {confidence}",
    candidate.format().name()
  )
}

/// A hint's value: the hinted format's name, its origin's stable name in parentheses, and `, not verified`.
fn hint_text(hint: &Hint) -> String {
  let origin = hint.origin().as_str();
  format!("{} ({origin}){LIST_SEPARATOR}{NOT_VERIFIED}", hint.format().name())
}
