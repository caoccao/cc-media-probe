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

//! What the toy walker's tests share: the reasons of a cut and of a damaged structure, the walks of a file, and what
//! a walk kept.

use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile};

use super::super::constants::WALKED_PARTS;
use super::super::{DeclaredStream, FindingKind, Walk, walk_file};
use crate::completeness::{Part, Reason, ReasonKind};
use crate::diagnostics::Finding;
use crate::input::{Memory, poll_once};
use crate::toy::detection::detect;
use crate::{Limits, Prober};

/// The first reason of a part that the input's end cut short.
pub(in crate::toy::walker) fn truncated() -> Reason {
  Reason::of_kind(ReasonKind::TruncatedInput)
}

/// The first reason of a part that a damaged structure cut short.
pub(in crate::toy::walker) fn damaged() -> Reason {
  Reason::of_kind(ReasonKind::DamagedStructure)
}

/// The walk of `bytes`, a toy file, under `limits`.
pub(in crate::toy::walker) fn walked_under(bytes: &[u8], limits: &Limits) -> Walk {
  let mut source = Memory::new(bytes);
  let mut walk = Walk::new(&Prober::new().with_limits(limits.clone()));
  let first_element = poll_once(detect(&mut source, &mut walk.budget))
    .unwrap()
    .unwrap()
    .unwrap();
  poll_once(walk_file(&mut source, &mut walk, first_element))
    .unwrap()
    .unwrap();
  walk
}

/// The walk of the file of `elements` under the default limits.
pub(in crate::toy::walker) fn walked(elements: Vec<ToyElement>) -> Walk {
  walked_under(&file(elements), &Limits::new())
}

/// The bytes of the file of `elements`.
pub(in crate::toy::walker) fn file(elements: Vec<ToyElement>) -> Vec<u8> {
  elements
    .into_iter()
    .fold(ToyFile::new(), ToyFile::element)
    .build()
    .unwrap()
}

/// The streams kept.
pub(in crate::toy::walker) fn streams(walk: &Walk) -> Vec<DeclaredStream> {
  walk.streams.iter().map(|kept| kept.declared).collect()
}

/// The companions listed, each with its identifier where it has one.
pub(in crate::toy::walker) fn expected(walk: &Walk) -> Vec<Option<&str>> {
  walk.catalog.expected().map(Option::as_deref).collect()
}

/// The diagnostics kept.
pub(in crate::toy::walker) fn diagnostics(walk: &Walk) -> Vec<Finding<FindingKind>> {
  walk.findings.iter().copied().collect()
}

/// Each part's reasons in the order recorded, kept by the report's list or not.
pub(in crate::toy::walker) fn reasons(walk: &Walk) -> Vec<(Part, Reason)> {
  let reasons = walk.shortfalls.reasons().iter();
  reasons
    .map(|recorded| (recorded.reason.part().clone(), recorded.reason.reason().clone()))
    .collect()
}

/// The diagnostics' kinds and offsets.
pub(in crate::toy::walker) fn findings(walk: &Walk) -> Vec<(FindingKind, u64)> {
  walk
    .findings
    .iter()
    .map(|finding| (finding.kind, finding.offset.unwrap()))
    .collect()
}

/// The first reason of each part that the walk finds.
pub(in crate::toy::walker) fn firsts(walk: &Walk) -> [Option<Reason>; 3] {
  let first = |part: &Part| walk.shortfalls.first_reason(part).map(|first| first.reason().clone());
  WALKED_PARTS.each_ref().map(first)
}

/// The text of each title, none for a title whose text the walk could not read.
pub(in crate::toy::walker) fn titles(walk: &Walk) -> Vec<Option<&str>> {
  walk.titles.iter().map(Option::as_deref).collect()
}

/// A title element of `text`, which the first stream's list holds.
pub(in crate::toy::walker) fn first_title() -> ToyElement {
  ToyElement::title("Main").labeled("main")
}
