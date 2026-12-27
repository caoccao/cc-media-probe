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

//! `CodecFinding`, what a codec header's mapping reports, with the severity, the code and the message of its
//! diagnostic (`api.md` section 6.13), which a container's walk records with the stream that it concerns.

use std::borrow::Cow;

use super::constants::{CONFIGURATION_VERSION_UNSUPPORTED_CODE, CONFIGURATION_VERSION_UNSUPPORTED_MESSAGE};
use crate::codecs::audio::flac::FlacFinding;
use crate::codecs::video::h264::H264Finding;
use crate::codecs::video::parameter_sets::finding::SetsFinding;
use crate::codecs::video::{h265, h266};
use crate::diagnostics::Severity;

/// What a codec header's mapping reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CodecFinding {
  /// The configuration has a version that this version does not read; the details keep it (plan section 7.4, the
  /// maintainer's choice at plan Phase 4, task 1).
  ConfigurationVersionUnsupported,
  /// A finding of the FLAC codec header.
  Flac(FlacFinding),
  /// A finding of the H.264 activation and of the candidates' agreement, whose message names identifiers and fields
  /// (`api.md` section 11.5).
  H264(H264Finding),
  /// A finding of an H.265 stream's activation or of the agreement of its candidates (`api.md` section 11.6).
  H265(SetsFinding),
  /// One of an H.266 stream's (`api.md` section 11.7).
  H266(SetsFinding),
  /// A forbidden value in a syntactically readable header (plan section 7.4).
  Warning(&'static str, &'static str),
  /// What makes a stream malformed whose units each follow their syntax, as a slice without its picture header does.
  Error(&'static str, &'static str),
}

impl CodecFinding {
  /// The severity, the code and the message of the finding's diagnostic.
  pub(crate) fn description(self) -> (Severity, &'static str, Cow<'static, str>) {
    match self {
      CodecFinding::ConfigurationVersionUnsupported => (
        Severity::Warning,
        CONFIGURATION_VERSION_UNSUPPORTED_CODE,
        Cow::Borrowed(CONFIGURATION_VERSION_UNSUPPORTED_MESSAGE),
      ),
      CodecFinding::Warning(code, message) => (Severity::Warning, code, Cow::Borrowed(message)),
      CodecFinding::Error(code, message) => (Severity::Error, code, Cow::Borrowed(message)),
      CodecFinding::Flac(finding) => {
        let (severity, code, message) = finding.description();
        (severity, code, Cow::Borrowed(message))
      }
      CodecFinding::H264(finding) => finding.description(),
      CodecFinding::H265(finding) => finding.description(&h265::FINDING_CODES),
      CodecFinding::H266(finding) => finding.description(&h266::FINDING_CODES),
    }
  }
}
