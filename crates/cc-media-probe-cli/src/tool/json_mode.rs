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

//! A run in JSON mode (`docs/design/cli.md` section 7): one document on standard output, written as it goes by
//! `Document::serialize_results`, each input probed only once the entry before it was written and released before
//! the next is taken, so that memory use is bounded by one probe. Before it takes each input the run flushes
//! standard output, so that the document's opening and each finished entry reach the reader before the tool waits
//! on that input, and the first output failure leaves that input unopened (plan section 8.9). Standard error carries
//! only an output failure.

use std::ffi::OsStr;
use std::iter;

use cc_media_probe::document::Document;
use serde_json::Serializer;

use super::document::{generator, write_document};
use super::environment::Environment;
use super::inputs::entry;
use super::shared_output::SharedOutput;
use super::status::Status;
use super::terminal::{after_output, report_refusal};
use crate::arguments::Settings;

/// Writes the document of `inputs` and gives the run's status: the highest that its results require, or 1 after an
/// output failure.
pub(super) fn run<'input>(
  settings: Settings,
  inputs: impl IntoIterator<Item = &'input OsStr>,
  environment: &mut Environment<'_>,
) -> Status {
  let Environment {
    prober,
    standard_input,
    output,
    errors,
  } = environment;
  let mut status = Status::SUCCESS;
  let mut refusal = None;
  let output = SharedOutput::new(&mut **output);
  let mut inputs = inputs.into_iter();
  let entries = iter::from_fn(|| {
    // What the document holds so far reaches the reader before the next input is taken. An interrupted flush is
    // tried again, so an error here is the output's failure, which the output keeps and which then fails the
    // document's closing.
    output.flush().ok()?;
    let input = inputs.next()?;
    match entry(input, settings, prober, &mut **standard_input) {
      Ok(entry) => {
        status = status.max(Status::of(&entry, settings.strict));
        Some(entry)
      }
      Err(refused) => {
        refusal = Some(refused);
        None
      }
    }
  });
  let written = write_document(&mut &output, |output| {
    Document::serialize_results(&generator(), entries, &mut Serializer::pretty(output))
  });
  let status = after_output(output.into_failure().map_or(written, Err), status, &mut **errors);
  match refusal {
    Some(refused) => {
      report_refusal(&mut **errors, &refused);
      Status::FAILURE
    }
    None => status,
  }
}
