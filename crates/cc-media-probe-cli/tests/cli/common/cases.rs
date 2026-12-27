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

//! Every case of the binary's tests, one folder of `tests/snapshots/binary/` each.

/// The cases, by the folder of each.
pub(crate) const CASES: &[&str] = &[
  "abbreviated-option",
  "control-characters-in-name",
  "detection-missing-input",
  "detection-missing-input-json",
  "detection-outcomes",
  "detection-outcomes-json",
  "detection-outcomes-strict",
  "detection-partial",
  "detection-partial-strict",
  "empty-argument",
  "help",
  "help-beside-standard-input-twice",
  "help-beside-unknown-option",
  "help-json",
  "help-with-value",
  "help-with-value-json",
  "json-after-separator",
  "json-entry-before-next-input",
  "json-output-closed-before-input",
  "json-with-value",
  "lossy-path",
  "lossy-path-json",
  "misspelled-json",
  "mixed-inputs",
  "mixed-inputs-json",
  "no-input",
  "no-input-json",
  "option-after-input",
  "output-closed-detection",
  "output-closed-help-json",
  "output-closed-usage-error-json",
  "output-closed-version",
  "errors-closed-detection",
  "errors-closed-usage-error",
  "errors-closed-usage-error-json",
  "outputs-on-one-pipe",
  "repeated-option",
  "replacement-character-path",
  "replacement-character-path-json",
  "separator-with-value",
  "separator-with-value-json",
  "short-group",
  "standard-input-after-separator",
  "standard-input-probe",
  "standard-input-twice",
  "standard-input-twice-json",
  "unknown-option-json",
  "unknown-option-with-controls",
  "unknown-option-with-controls-json",
  "unknown-option-with-empty-value",
  "unknown-option-with-empty-value-json",
  "unknown-option-with-value",
  "unknown-option-with-value-json",
  "version",
  "version-beside-standard-input-twice",
  "version-json",
  "version-with-input",
];
