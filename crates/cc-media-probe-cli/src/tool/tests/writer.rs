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

//! The document that a run writes as it goes against the one that `Document::from_results` holds in memory for
//! the same entries, for no inputs and for mixed ones (plan section 8.9; `docs/design/cli.md` section 10): the
//! same bytes, followed by one line feed.

use std::iter;
use std::path::Path;

use cc_media_probe::document::{Document, DocumentEntry, Generator};
use cc_media_probe::source::PortablePath;

use super::directory::TemporaryDirectory;
use super::harness::{fixture, toy_prober};
use crate::arguments::Settings;
use crate::tool::{Environment, Status, run_inputs};

/// The settings of JSON mode.
const JSON: Settings = Settings {
  json: true,
  detect: false,
  strict: false,
};

/// The bytes of `Document::from_results` for `entries`, pretty, with the line feed after them.
fn in_memory(entries: Vec<DocumentEntry>) -> Vec<u8> {
  let generator = Generator::new("cc-media-probe-cli", env!("CARGO_PKG_VERSION"));
  let mut bytes = serde_json::to_vec_pretty(&Document::from_results(generator, entries)).unwrap();
  bytes.push(b'\n');
  bytes
}

#[test]
fn the_document_of_no_inputs_is_the_one_in_memory() {
  let prober = toy_prober();
  let mut output = Vec::new();
  let mut errors = Vec::new();
  let mut environment = Environment {
    prober: &prober,
    standard_input: &mut &b""[..],
    output: &mut output,
    errors: &mut errors,
  };
  assert_eq!(run_inputs(JSON, iter::empty(), &mut environment), Status::SUCCESS);
  assert_eq!(output, in_memory(Vec::new()));
  assert_eq!(errors, Vec::<u8>::new());
}

#[test]
fn the_document_of_mixed_inputs_is_the_one_in_memory() {
  let prober = toy_prober();
  let bytes = fixture("toy/setup-and-parameters");
  let mut output = Vec::new();
  let mut errors = Vec::new();
  let mut environment = Environment {
    prober: &prober,
    standard_input: &mut &bytes[..],
    output: &mut output,
    errors: &mut errors,
  };
  // A directory of the test's own holds no such file, wherever the tests run from.
  let directory = TemporaryDirectory::new();
  let missing = directory.join("missing.toy");
  let inputs = ["-".as_ref(), missing.as_os_str()];
  assert_eq!(run_inputs(JSON, inputs, &mut environment), Status::FAILURE);
  let report = prober.probe_stream(&bytes[..]).unwrap();
  let error = prober.probe_file(&missing).unwrap_err();
  let entries = vec![
    DocumentEntry::from_report(PortablePath::from_path(Path::new("-")), report).unwrap(),
    DocumentEntry::from_error(PortablePath::from_path(&missing), error.to_record()),
  ];
  assert_eq!(
    String::from_utf8(output).unwrap(),
    String::from_utf8(in_memory(entries)).unwrap()
  );
  assert_eq!(errors, Vec::<u8>::new());
}
