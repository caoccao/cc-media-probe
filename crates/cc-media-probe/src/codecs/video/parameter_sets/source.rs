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

//! What a stream's header was read from: its configuration record with the record's bytes, the walk of its own data, or
//! both, which the step of `combine` joins (the maintainer's choice at plan Phase 4, task 8; R36); and whether it holds
//! every set that the first picture could activate (`api.md` section 11.5). A sample mapped alone lacks the record that
//! its stream has, so it never holds every candidate; a byte stream has no record.

use crate::Limit;
use crate::codecs::Assembled;
use crate::codecs::reading::{MapHeader, Mapped};
use crate::input::Budget;

/// The representation that a header was read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Representation {
  /// A configuration record of ISO/IEC 14496-15.
  Record,
  /// A sample's length-prefixed NAL units.
  Sample,
  /// A start-code byte stream.
  Stream,
}

/// What a stream's header was read from.
#[derive(Clone, Copy)]
pub(crate) struct Source<'source, Header> {
  /// The configuration record's reader, with the record's bytes, where the stream has one.
  pub(crate) record: Option<(&'source Header, &'source [u8])>,
  /// The walk of the stream's own data, where the container read any.
  pub(crate) walk: Option<&'source Header>,
  /// Whether the stream has a configuration record that the source lacks, as a sample mapped alone does.
  pub(crate) record_missing: bool,
}

/// A codec's header with parameter sets, whose record and first access unit a source joins.
pub(crate) trait FromSets: MapHeader {
  /// What the first picture's activation established among the sets.
  type Resolution;

  /// The representation that the header was read from, once its reader was given one.
  fn representation(&self) -> Option<Representation>;

  /// Whether the header is a record whose stream's samples hold no parameter set, by its binding.
  fn record_only(&self) -> bool;

  /// Whether the header is a record beside a linked parameter-set track that the probe did not read.
  fn linked(&self) -> bool {
    false
  }

  /// Whether the walk read its data from the stream's start and reached its first coded slice.
  fn reached_first_slice(&self) -> bool;

  /// Whether the walk read no parameter set.
  fn read_no_set(&self) -> bool;

  /// The resolution of the first picture's activation among the candidates of `source`, which charges nothing.
  fn resolution(source: &Source<'_, Self>) -> Self::Resolution;

  /// Whether `resolution` shows the stream damaged.
  fn damaged(resolution: &Self::Resolution) -> bool;

  /// The mapping of `source`, whose header ended as `ending` and whose activation resolved as `resolution` says.
  fn source_mapped(
    source: &Source<'_, Self>,
    resolution: &Self::Resolution,
    ending: &Assembled<Self, ()>,
    budget: &mut Budget,
  ) -> Result<Mapped, Limit>;
}

impl<'source, Header: FromSets> Source<'source, Header> {
  /// The source of `header` alone, read from `bytes`.
  pub(crate) fn alone(header: &'source Header, bytes: &'source [u8]) -> Self {
    let representation = header.representation();
    let record = representation == Some(Representation::Record);
    Self {
      record: record.then_some((header, bytes)),
      walk: (!record).then_some(header),
      record_missing: representation == Some(Representation::Sample),
    }
  }

  /// Whether a linked parameter-set track that the probe did not read may hold sets of the stream.
  pub(crate) fn linked(&self) -> bool {
    self.record.is_some_and(|(record, _)| record.linked())
  }

  /// Whether the probe read every set that the first picture could activate: the walk of the stream's own data, from
  /// the stream's start, reached its first slice, beside the record where the stream has one; or the record keeps the
  /// sets out of the samples, as `avc1` and `hvc1` do, and no walk read a set (`api.md` section 11.5). A byte stream
  /// whose walk began within a unit, or passed slices over, may lack sets before it (the reviews of revisions 227 and
  /// 229 of plan Phase 4, task 8), and so may a track beside a linked parameter-set track that the probe did not read
  /// (the review of revision 241).
  pub(crate) fn every_candidate(&self) -> bool {
    if self.record_missing || self.linked() {
      return false;
    }
    let reached = self.walk.is_some_and(Header::reached_first_slice);
    let record_only = self.record.is_some_and(|(record, _)| record.record_only());
    reached || (record_only && self.walk.is_none_or(Header::read_no_set))
  }
}

/// The mapping of `header` alone, read again from `bytes` where it came from a record: its details, its normalized
/// fields and its findings.
pub(crate) fn mapped<Header: FromSets>(
  header: &Header,
  ending: &Assembled<Header, ()>,
  bytes: &[u8],
  budget: &mut Budget,
) -> Result<Mapped, Limit> {
  let source = Source::alone(header, bytes);
  Header::source_mapped(&source, &Header::resolution(&source), ending, budget)
}
