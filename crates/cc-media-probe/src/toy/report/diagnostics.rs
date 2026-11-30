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

//! The diagnostics of a toy report, each at its element's offset in the primary input (`docs/design/toy-format.md`
//! section 5).

use super::constants::{
  BAD_BODY_CODE, BAD_BODY_MESSAGE, DUPLICATE_STREAM_CODE, DUPLICATE_STREAM_MESSAGE, ELEMENT_OVERRUNS_PARENT_CODE,
  ELEMENT_OVERRUNS_PARENT_MESSAGE, INVALID_IDENTIFIER_CODE, INVALID_IDENTIFIER_MESSAGE, NESTING_TOO_DEEP_CODE,
  NESTING_TOO_DEEP_MESSAGE, RANGE_UNAVAILABLE_CODE, RANGE_UNAVAILABLE_MESSAGE, SIZE_BEYOND_EXACT_RANGE_CODE,
  SIZE_BEYOND_EXACT_RANGE_MESSAGE, TRUNCATED_ELEMENT_CODE, TRUNCATED_ELEMENT_MESSAGE, UNDECLARED_STREAM_CODE,
  UNDECLARED_STREAM_MESSAGE, UNDECODED_TITLE_MESSAGE, UNKNOWN_ELEMENT_CODE, UNKNOWN_ELEMENT_MESSAGE,
};
use crate::diagnostics::{Diagnostic, DiagnosticCode, Severity};
use crate::toy::walker::{Finding, FindingKind};
use crate::utilities::TextFinding;

/// The diagnostic of `finding` in an outcome that holds the first `streams` of the walk's streams. Every stream
/// index names a stream of its report (`json-output.md` section 10), so a finding whose stream the outcome does not
/// hold keeps its source and its offset without it: a report whose list of streams the allocator refused, as the
/// review of G3.3 found, and observations, which hold none.
pub(crate) fn diagnostic(finding: &Finding, streams: usize) -> Diagnostic {
  let (severity, code, message) = description(finding.kind);
  Diagnostic::of_primary(
    severity,
    DiagnosticCode::new(code),
    message,
    finding.offset,
    finding.stream.filter(|index| *index < streams),
  )
}

/// The severity, the code and the message of a diagnostic of `kind`.
pub(crate) fn description(kind: FindingKind) -> (Severity, &'static str, &'static str) {
  match kind {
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
    FindingKind::UndecodedTitle => {
      let (severity, code) = TextFinding::NotDecoded.description();
      (severity, code, UNDECODED_TITLE_MESSAGE)
    }
  }
}
