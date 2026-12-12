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

//! `CodecFinding`, what a codec header's mapping reports, with the severity, the code and the message of its
//! diagnostic (`api.md` section 6.13), which a container's walk records with the stream that it concerns.

use super::constants::{CONFIGURATION_VERSION_UNSUPPORTED_CODE, CONFIGURATION_VERSION_UNSUPPORTED_MESSAGE};
use crate::codecs::audio::flac::FlacFinding;
use crate::diagnostics::Severity;

/// What a codec header's mapping reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CodecFinding {
  /// The configuration has a version that this version does not read; the details keep it (plan section 7.4, the
  /// maintainer's choice at plan Phase 4, task 1).
  ConfigurationVersionUnsupported,
  /// A finding of the FLAC codec header.
  Flac(FlacFinding),
  /// A forbidden value in a syntactically readable header (plan section 7.4).
  Warning(&'static str, &'static str),
}

impl CodecFinding {
  /// The severity, the code and the message of the finding's diagnostic.
  pub(crate) fn description(self) -> (Severity, &'static str, &'static str) {
    match self {
      CodecFinding::ConfigurationVersionUnsupported => (
        Severity::Warning,
        CONFIGURATION_VERSION_UNSUPPORTED_CODE,
        CONFIGURATION_VERSION_UNSUPPORTED_MESSAGE,
      ),
      CodecFinding::Warning(code, message) => (Severity::Warning, code, message),
      CodecFinding::Flac(finding) => finding.description(),
    }
  }
}
