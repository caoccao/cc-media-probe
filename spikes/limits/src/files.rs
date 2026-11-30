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

//! The toy files that the measurements probe, built with the test kit's builder (`docs/design/toy-format.md`).

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming};

use crate::constants::{
  BUILD_FAILED, COMPANION_PREFIX, CROWD, DEEP_TITLE, ELEMENTS, FIRST_LABEL, FIRST_TITLE, HALVES, LAST_LABEL, NESTING,
  SECOND_TITLE, SHORT_TITLE, SPREAD, STREAMS, TITLE_PREFIX, UNKNOWN_CODE,
};

/// The bytes of `file`, or the end of the spike with the builder's error, so that no measurement stands for an
/// empty input, as the review of plan Phase 3, task 7, found.
fn built(file: &ToyFile) -> Vec<u8> {
  file.build().unwrap_or_else(|error| {
    eprintln!("{BUILD_FAILED}: {error}");
    std::process::exit(1)
  })
}

/// A file of one stream and its packets, `ELEMENTS` elements in all, each a work unit.
pub fn packets() -> Vec<u8> {
  let first = ToyFile::new().element(ToyElement::toy_stream(1, ToyFraming::Packet));
  let file = (1..ELEMENTS).fold(first, |file, _| file.element(ToyElement::packet(1, &[])));
  built(&file)
}

/// A file of a stream and `ELEMENTS` − 1 elements of an unknown code, each a diagnostic until the diagnostics limit,
/// and counted after. Detection needs a known first element, so the stream comes first.
pub fn unknown() -> Vec<u8> {
  let first = ToyFile::new().element(ToyElement::toy_stream(1, ToyFraming::Packet));
  let file = (1..ELEMENTS).fold(first, |file, _| file.element(ToyElement::new(UNKNOWN_CODE, &[])));
  built(&file)
}

/// A file of `ELEMENTS` titles of one letter, each kept until the retained data runs out.
pub fn titles() -> Vec<u8> {
  let file = (0..ELEMENTS).fold(ToyFile::new(), |file, _| file.element(ToyElement::title(SHORT_TITLE)));
  built(&file)
}

/// A file of `ELEMENTS` / 2 titles of one letter and as many references to the last of them, each of which the walk
/// looks up among every title element before it, so that a work unit's cost shows whether the lookup stays
/// logarithmic, as the review of plan Phase 3, task 7, asked.
pub fn references() -> Vec<u8> {
  let half = ELEMENTS / HALVES;
  let titles = (1..half).fold(ToyFile::new(), |file, _| file.element(ToyElement::title(SHORT_TITLE)));
  let last = titles.element(ToyElement::title(SHORT_TITLE).labeled(LAST_LABEL));
  built(&(0..half).fold(last, |file, _| file.element(ToyElement::title_reference(LAST_LABEL))))
}

/// A file with many of each structure that the report keeps: the streams that the stream numbers allow, `CROWD`
/// titles, companions and unknown elements, and a title at the default nesting limit.
pub fn crowded() -> Vec<u8> {
  let streams = (0..=STREAMS).fold(ToyFile::new(), |file, number| {
    file.element(ToyElement::toy_stream(number, ToyFraming::Packet))
  });
  let crowd = (0..CROWD).fold(streams, |file, index| {
    file
      .element(ToyElement::title(&format!("{TITLE_PREFIX}{index}")))
      .element(ToyElement::companion(&format!("{COMPANION_PREFIX}{index}")))
      .element(ToyElement::new(UNKNOWN_CODE, &[]))
  });
  built(&crowd.element(ToyElement::nested_lists(NESTING, ToyElement::title(DEEP_TITLE))))
}

/// A file whose packet of `SPREAD` bytes spreads it over many cache blocks, with a title on each side and a reference
/// from the second to the first.
pub fn spread() -> Vec<u8> {
  let file = ToyFile::new()
    .element(ToyElement::title(FIRST_TITLE).labeled(FIRST_LABEL))
    .element(ToyElement::packet(1, &vec![0; SPREAD]))
    .element(ToyElement::title(SECOND_TITLE))
    .element(ToyElement::title_reference(FIRST_LABEL));
  built(&file)
}
