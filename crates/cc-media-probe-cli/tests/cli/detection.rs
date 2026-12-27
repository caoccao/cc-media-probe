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

//! Detection through the binary (`docs/design/cli.md` sections 6.3 and 8.5): each outcome, in both modes, among
//! them an ambiguous one whose last two candidates have equal confidence, and insufficient data with the bytes
//! needed as a total; `--strict` over a partial result and over a mixed batch; and an input that cannot be opened,
//! whose entry holds its error alone.

use cc_media_probe_testkit::fixture::Fixture;

use crate::common::{Folder, Placeholder, check, run};

/// The bytes of a Matroska file's EBML header, which detection identifies.
pub(crate) fn matroska() -> Vec<u8> {
  Fixture::load("matroska/signature").unwrap().body.bytes
}

/// A folder with an input of each detection outcome, in the order of `cli.md` section 8.5, and the inputs.
fn every_outcome(name: &str) -> (Folder, [&'static str; 6]) {
  let folder = Folder::new(name)
    .with("movie.mkv", &matroska())
    // A RIFF form of a type that no format of the inventory names.
    .with("riff.bin", b"RIFF\x04\x00\x00\x00ABCD")
    // A RIFF form whose size spells a movie box: AVI, then MP4 and QuickTime at the same confidence.
    .with("tied.bin", &Fixture::load("avi/tied-with-iso").unwrap().body.bytes)
    // Bytes that match nothing, under the extension of Matroska.
    .with("notes.mkv", b"hello there, plain text")
    // Three bytes of the EBML header's eight.
    .with("cut.mkv", b"\x1a\x45\xdf")
    .with("notes.txt", b"not a media file");
  let inputs = ["movie.mkv", "riff.bin", "tied.bin", "notes.mkv", "cut.mkv", "notes.txt"];
  (folder, inputs)
}

#[test]
fn each_outcome_in_both_modes() {
  let (folder, inputs) = every_outcome("detection-outcomes");
  let arguments = [&["--detect"][..], &inputs].concat();
  check("detection-outcomes", &run(&folder, &arguments), Vec::new());
  let arguments = [&["--detect", "--json"][..], &inputs].concat();
  check("detection-outcomes-json", &run(&folder, &arguments), Vec::new());
  let arguments = [&["--detect", "--strict"][..], &inputs].concat();
  check("detection-outcomes-strict", &run(&folder, &arguments), Vec::new());
}

#[test]
fn strict_fails_a_partial_result() {
  let (folder, _) = every_outcome("detection-partial");
  check(
    "detection-partial",
    &run(&folder, &["--detect", "movie.mkv", "notes.mkv"]),
    Vec::new(),
  );
  let arguments = ["--detect", "--strict", "movie.mkv", "notes.mkv"];
  check("detection-partial-strict", &run(&folder, &arguments), Vec::new());
}

#[test]
fn an_input_that_cannot_be_opened_has_its_error_alone() {
  let folder = Folder::new("detection-missing-input");
  let missing = || Placeholder::not_found(&folder.missing("missing.mkv"));
  check(
    "detection-missing-input",
    &run(&folder, &["--detect", "missing.mkv"]),
    missing(),
  );
  let arguments = ["--detect", "--json", "missing.mkv"];
  check("detection-missing-input-json", &run(&folder, &arguments), missing());
}
