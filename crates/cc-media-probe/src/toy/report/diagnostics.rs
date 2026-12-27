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

//! The diagnostics of a toy report, each at its element's offset in the primary input (`docs/design/toy-format.md`
//! section 5): the severity, the code and the message of each kind of finding, which the diagnostics that every
//! format's walk shares keep and list (`diagnostics::Findings`).

use super::constants::{
  BAD_BODY_CODE, BAD_BODY_MESSAGE, DUPLICATE_STREAM_CODE, DUPLICATE_STREAM_MESSAGE, ELEMENT_OVERRUNS_PARENT_CODE,
  ELEMENT_OVERRUNS_PARENT_MESSAGE, INVALID_IDENTIFIER_CODE, INVALID_IDENTIFIER_MESSAGE, MALFORMED_HEADER_CODE,
  MALFORMED_HEADER_MESSAGE, NESTING_TOO_DEEP_CODE, NESTING_TOO_DEEP_MESSAGE, RANGE_UNAVAILABLE_CODE,
  RANGE_UNAVAILABLE_MESSAGE, SIZE_BEYOND_EXACT_RANGE_CODE, SIZE_BEYOND_EXACT_RANGE_MESSAGE, TRUNCATED_ELEMENT_CODE,
  TRUNCATED_ELEMENT_MESSAGE, UNDECLARED_STREAM_CODE, UNDECLARED_STREAM_MESSAGE, UNDECODED_TITLE_MESSAGE,
  UNKNOWN_ELEMENT_CODE, UNKNOWN_ELEMENT_MESSAGE,
};
use crate::diagnostics::{Described, Severity};
use crate::toy::walker::FindingKind;
use crate::utilities::TextFinding;

impl Described for FindingKind {
  /// The severity, the code and the message of a diagnostic of this kind.
  fn description(self) -> (Severity, &'static str, &'static str) {
    match self {
      FindingKind::UnknownElement => (Severity::Information, UNKNOWN_ELEMENT_CODE, UNKNOWN_ELEMENT_MESSAGE),
      FindingKind::BadBody => (Severity::Warning, BAD_BODY_CODE, BAD_BODY_MESSAGE),
      FindingKind::ElementOverrunsParent => (
        Severity::Warning,
        ELEMENT_OVERRUNS_PARENT_CODE,
        ELEMENT_OVERRUNS_PARENT_MESSAGE,
      ),
      FindingKind::NestingTooDeep => (Severity::Warning, NESTING_TOO_DEEP_CODE, NESTING_TOO_DEEP_MESSAGE),
      FindingKind::TruncatedElement => (Severity::Warning, TRUNCATED_ELEMENT_CODE, TRUNCATED_ELEMENT_MESSAGE),
      FindingKind::DuplicateStream => (Severity::Warning, DUPLICATE_STREAM_CODE, DUPLICATE_STREAM_MESSAGE),
      FindingKind::UndeclaredStream => (Severity::Warning, UNDECLARED_STREAM_CODE, UNDECLARED_STREAM_MESSAGE),
      FindingKind::InvalidIdentifier => (Severity::Warning, INVALID_IDENTIFIER_CODE, INVALID_IDENTIFIER_MESSAGE),
      FindingKind::RangeUnavailable => (Severity::Warning, RANGE_UNAVAILABLE_CODE, RANGE_UNAVAILABLE_MESSAGE),
      FindingKind::SizeBeyondExactRange => (
        Severity::Warning,
        SIZE_BEYOND_EXACT_RANGE_CODE,
        SIZE_BEYOND_EXACT_RANGE_MESSAGE,
      ),
      FindingKind::MalformedHeader => (Severity::Warning, MALFORMED_HEADER_CODE, MALFORMED_HEADER_MESSAGE),
      FindingKind::UndecodedTitle => {
        let (severity, code) = TextFinding::NotDecoded.description();
        (severity, code, UNDECODED_TITLE_MESSAGE)
      }
    }
  }
}
