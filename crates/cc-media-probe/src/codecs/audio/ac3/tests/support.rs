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

//! The helpers that the tests of the AC-3 and E-AC-3 reader share.

use super::super::super::record::Mapped;
use super::super::super::tests::fixture;
use crate::model::Speaker;

pub(super) fn speakers(mapped: &Mapped) -> Vec<Speaker> {
  let layout = mapped.audio.channel_layout.as_ref().unwrap();
  layout
    .channels()
    .iter()
    .map(|channel| channel.speaker().unwrap().clone())
    .collect()
}

pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

/// The syncframe of `fixture` with its bytes replaced at `changes`.
pub(super) fn changed(name: &str, changes: &[(usize, u8)]) -> Vec<u8> {
  let mut bytes = fixture(name);
  for &(at, value) in changes {
    bytes[at] = value;
  }
  bytes
}
