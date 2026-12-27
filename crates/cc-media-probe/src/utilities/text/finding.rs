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
//! `TextFinding`, what a format reports of a text that it guessed or could not decode, with the code and the
//! severity of its diagnostic, which every format shares, as the maintainer chose for plan Phase 3, task 12, on
//! 2026-11-30. Each format writes the message, which names the encoding.

use super::constants::{ENCODING_ASSUMED_CODE, ENCODING_UNSUPPORTED_CODE, NOT_DECODED_CODE};
use crate::diagnostics::Severity;

/// What a format reports of a text that declares no encoding or that it could not decode (G3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextFinding {
  /// The text declares no encoding, and the probe assumed one: UTF-8, or the caller's legacy text encoding.
  EncodingAssumed,
  /// No in-house decoder reads the text's encoding, declared or chosen; the details keep its bytes.
  EncodingUnsupported,
  /// The text's bytes do not decode in its encoding, declared or chosen; the details keep them.
  NotDecoded,
}

impl TextFinding {
  /// The severity and the code of the finding's diagnostic, an open set's stable name (`api.md` section 6.13): an
  /// assumption informs, and a text without a value warns.
  pub(crate) fn description(self) -> (Severity, &'static str) {
    match self {
      TextFinding::EncodingAssumed => (Severity::Information, ENCODING_ASSUMED_CODE),
      TextFinding::EncodingUnsupported => (Severity::Warning, ENCODING_UNSUPPORTED_CODE),
      TextFinding::NotDecoded => (Severity::Warning, NOT_DECODED_CODE),
    }
  }
}
