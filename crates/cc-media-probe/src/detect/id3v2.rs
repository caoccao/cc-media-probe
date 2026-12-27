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

//! A leading ID3v2 tag, where an entry that allows one starts (`docs/design/detection.md` section 5.4): the pattern
//! of section 3.1 of each version of the specification (`id3-v2-4-structure`), and the footer of version 4 alone,
//! which the header's reader of the ID3v2 skip of plan Phase 3, task 15, gives.

use crate::utilities::{ID3V2_HEADER_LENGTH, Id3v2Header, narrow};

/// What the input's first bytes say of a leading ID3v2 tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tag {
  /// No tag: the bytes do not match the pattern.
  Absent,
  /// A tag of this many bytes, header and footer included.
  Present(usize),
  /// The bytes read agree with the pattern and end before the header does: a tag of at least this many bytes, its
  /// size the bytes read followed by zeros, as the toy format reads a cut offset.
  Short(usize),
}

/// The leading tag of `bytes`, the bytes held from the input's start.
pub(crate) fn tag(bytes: &[u8]) -> Tag {
  let header = bytes.get(..ID3V2_HEADER_LENGTH).unwrap_or(bytes);
  match Id3v2Header::least(header) {
    None => Tag::Absent,
    Some(read) if header.len() == ID3V2_HEADER_LENGTH => Tag::Present(narrow(read.tag_length())),
    Some(read) => Tag::Short(narrow(read.tag_length())),
  }
}
