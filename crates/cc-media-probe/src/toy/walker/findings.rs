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

//! What a walk finds besides the file's contents: the kinds of its diagnostics (`docs/design/toy-format.md`
//! section 5), which the diagnostics that every format's walk shares keep (`diagnostics::Findings`). A part that
//! falls short records a reason of the library's own (`completeness::Shortfalls`), as the maintainer chose at plan
//! Phase 3, task 13.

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
  /// A packet of a stream that no declaration ahead of it names.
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
  /// A stream's codec header that its bytes contradict, at the packet whose bytes decided it, with the stream (plan
  /// Phase 3, task 16).
  MalformedHeader,
}
