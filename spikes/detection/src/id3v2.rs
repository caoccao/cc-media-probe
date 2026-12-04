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

//! A leading ID3v2 tag, as the library's skip of plan Phase 3, task 15, finds it: the pattern of the ID3v2.4
//! structure, section 3.1, `49 44 33 yy yy xx zz zz zz zz` with `yy` below 0xFF and `zz` below 0x80, and the footer of
//! version 4 alone (section 3.4). The spike models where an entry that allows a tag starts.

use crate::constants::common::{
  ID3V2_FLAGS_AT, ID3V2_FOOTER_FLAG, ID3V2_FOOTER_LENGTH, ID3V2_FOOTER_VERSION, ID3V2_HEADER_LENGTH, ID3V2_MAGIC,
  ID3V2_SIZE_AT, ID3V2_SIZE_BITS, ID3V2_SYNCHSAFE_LIMIT, ID3V2_VERSION_LIMIT,
};

/// What the input's first bytes say of a leading ID3v2 tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
  /// No tag: the bytes do not match the pattern.
  Absent,
  /// A tag of this many bytes, header and footer included.
  Present(usize),
  /// The bytes read agree with the pattern and end before the header does: a tag of at least this many bytes, its
  /// size the bytes read followed by zeros, as the toy format reads a cut offset.
  Short(usize),
}

/// The leading tag of `bytes`.
pub fn tag(bytes: &[u8]) -> Tag {
  let compared = bytes.len().min(ID3V2_HEADER_LENGTH);
  let header = bytes.get(..compared).unwrap_or_default();
  let pattern = header.iter().enumerate().all(|(at, byte)| match at {
    _ if at < ID3V2_MAGIC.len() => ID3V2_MAGIC.get(at) == Some(byte),
    _ if at < ID3V2_FLAGS_AT => *byte < ID3V2_VERSION_LIMIT,
    _ if at < ID3V2_SIZE_AT => true,
    _ => *byte < ID3V2_SYNCHSAFE_LIMIT,
  });
  if !pattern {
    return Tag::Absent;
  }
  let size = (ID3V2_SIZE_AT..ID3V2_HEADER_LENGTH).fold(0_usize, |size, at| {
    size.checked_shl(ID3V2_SIZE_BITS).unwrap_or_default() | usize::from(header.get(at).copied().unwrap_or_default())
  });
  let version = header.get(ID3V2_MAGIC.len()).copied();
  let flags = header.get(ID3V2_FLAGS_AT).copied().unwrap_or_default();
  let footer = if version == Some(ID3V2_FOOTER_VERSION) && flags & ID3V2_FOOTER_FLAG != 0 {
    ID3V2_FOOTER_LENGTH
  } else {
    0
  };
  let length = ID3V2_HEADER_LENGTH.saturating_add(size).saturating_add(footer);
  if compared < ID3V2_HEADER_LENGTH {
    Tag::Short(length)
  } else {
    Tag::Present(length)
  }
}
