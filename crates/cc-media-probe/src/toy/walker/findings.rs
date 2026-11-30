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

//! What a walk finds besides the file's contents: a diagnostic at an element, and why a part fell short
//! (`docs/design/toy-format.md` section 5).

use crate::Limit;

/// What a diagnostic says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FindingKind {
  /// An element of a code that this version does not know, passed over.
  UnknownElement,
  /// A body that does not have its code's form, or a title reference that names no title read before it.
  BadBody,
  /// An element whose body runs beyond its list or beyond the largest offset, or a list's rest too short for a
  /// header.
  ElementOverrunsParent,
  /// A list beyond the nesting limit, skipped whole.
  NestingTooDeep,
  /// The element, or the list, inside which the input ends.
  TruncatedElement,
  /// A second declaration of a stream number, ignored.
  DuplicateStream,
  /// A packet of a stream that no declaration names.
  UndeclaredStream,
  /// A companion whose identifier fails the rule of section 2.3.
  InvalidIdentifier,
  /// A range that a forward-only input's window no longer holds, such as a title reference's target (D9).
  RangeUnavailable,
  /// An input whose length lies beyond the range that a report's size holds exactly, which the details keep (R24).
  SizeBeyondExactRange,
  /// A title whose bytes are not UTF-8, the encoding of the toy format's titles: the tag has no value, and the
  /// details keep the bytes (G3.4).
  UndecodedTitle,
}

/// A diagnostic at the element that starts at `offset` of the primary input, or of the whole input without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Finding {
  /// The offset of the element, absent for a finding of the whole input.
  pub(crate) offset: Option<u64>,
  /// What was found.
  pub(crate) kind: FindingKind,
  /// The stream that the finding concerns, by its index in the report.
  pub(crate) stream: Option<usize>,
}

/// Why a part that the walk finds fell short.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Shortfall {
  /// The input ended inside an element or a list.
  TruncatedInput,
  /// A limit stopped the walk, or kept something from being read or kept.
  Limit(Limit),
  /// An element overran its list, or a body that a part needs did not have its code's form.
  DamagedStructure,
  /// The file expects a companion, and companion lookup is not enabled: the companions' own shortfall.
  CompanionsNotEnabled,
  /// A range that a part needs has left a forward-only input's window (D9).
  RangeUnavailable,
  /// The input failed with an I/O error, which ends the probe (R19).
  SourceFailed,
}
