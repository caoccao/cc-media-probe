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

//! Help and the version through the binary (`docs/design/cli.md` section 5), with and without `--json`; and the
//! usage-error document read back as a `Document` (section 10).

use cc_media_probe::document::{Document, UsageError};

use crate::common::{Folder, check, run};

#[test]
fn help_in_both_modes() {
  let folder = Folder::new("help");
  check("help", &run(&folder, &["--help"]), Vec::new());
  check("help-json", &run(&folder, &["--json", "--help"]), Vec::new());
}

#[test]
fn the_version_in_both_modes() {
  let folder = Folder::new("version");
  check("version", &run(&folder, &["--version"]), Vec::new());
  check("version-json", &run(&folder, &["--json", "--version"]), Vec::new());
}

#[test]
fn the_usage_error_document_reads_back() {
  let folder = Folder::new("usage-error-document");
  let outputs = run(&folder, &["--json", "-", "-"]);
  let document: Document = serde_json::from_slice(&outputs.output).unwrap();
  assert_eq!(
    document.usage_error().map(UsageError::message),
    Some("standard input (-) was named twice")
  );
  assert_eq!(document.results().len(), 0);
  assert_eq!(document.generator().name(), "cc-media-probe-cli");
  assert_eq!(document.generator().version(), env!("CARGO_PKG_VERSION"));
}
