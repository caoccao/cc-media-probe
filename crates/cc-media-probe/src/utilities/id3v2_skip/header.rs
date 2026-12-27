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

//! `Id3v2Header`, what an ID3v2 tag's header says of the tag: its version, its flags and its size, from which its
//! length follows without a read of the tag's body (`id3-v2-2`, `id3-v2-3` and `id3-v2-4-structure` section 3.1).

use super::constants::{
  FOOTER_LENGTH, FOOTER_MAJOR_VERSION, FOOTER_PRESENT, HEADER_LENGTH, IDENTIFIER, LEAST_HEADER, NEVER_A_VERSION,
  SIZE_LENGTH, SYNCHSAFE_BITS_PER_BYTE, SYNCHSAFE_CLEARED_BIT,
};
use crate::utilities::widen;

/// The header of an ID3v2 tag of any version, as the pattern of section 3.1 of each version recognizes it:
/// `$49 44 33 yy yy xx zz zz zz zz`, "where yy is less than $FF, xx is the 'flags' byte and zz is less than $80". A
/// major version that the three versions do not describe is a tag too, which "software with ID3v2.4.0 and below
/// support should ... simply ignore" whole (`id3-v2-4-structure` section 3.1), as the maintainer chose at plan Phase
/// 3, task 15: its size bounds it as the size of every version does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Id3v2Header {
  /// The major version, the first byte of `ID3v2 version`.
  major_version: u8,
  /// The revision number, the second byte of `ID3v2 version`.
  revision: u8,
  /// `ID3v2 flags`.
  flags: u8,
  /// `ID3v2 size`, a synchsafe integer: the bytes of the tag after its header, and before its footer where an
  /// ID3v2.4 tag has one.
  size: u32,
}

impl Id3v2Header {
  /// The header that `bytes` hold, where they match the pattern.
  pub(crate) fn read(bytes: &[u8; HEADER_LENGTH]) -> Option<Id3v2Header> {
    // ID3v2/file identifier, ID3v2 version, ID3v2 flags, ID3v2 size (section 3.1 of each version)
    let [first, second, third, major_version, revision, flags, size @ ..] = *bytes;
    let matches = [first, second, third] == IDENTIFIER
      && major_version != NEVER_A_VERSION
      && revision != NEVER_A_VERSION
      && size.iter().all(|byte| byte & SYNCHSAFE_CLEARED_BIT == 0);
    matches.then(|| Id3v2Header {
      major_version,
      revision,
      flags,
      size: synchsafe(size),
    })
  }

  /// Whether `bytes`, those that a short read gave, can begin a header: each matches the pattern where it stands.
  #[cfg(any(fuzzing, cc_media_probe_repository))]
  pub(crate) fn can_begin(bytes: &[u8]) -> bool {
    Id3v2Header::least(bytes).is_some()
  }

  /// The header whose first bytes are `bytes`, at most a header's length, with each byte that they lack at its least,
  /// where they match the pattern: a tag at least that long, as detection reads a header that its bytes end inside
  /// (`docs/design/detection.md` section 5.4).
  pub(crate) fn least(bytes: &[u8]) -> Option<Id3v2Header> {
    let mut header = LEAST_HEADER;
    let start = header.get_mut(..bytes.len())?;
    start.copy_from_slice(bytes);
    Id3v2Header::read(&header)
  }

  /// The major version.
  #[cfg(any(test, fuzzing, cc_media_probe_repository))]
  pub(crate) fn major_version(self) -> u8 {
    self.major_version
  }

  /// The revision number.
  #[cfg(any(test, fuzzing, cc_media_probe_repository))]
  pub(crate) fn revision(self) -> u8 {
    self.revision
  }

  /// The tag's length, in bytes: its header, the bytes that its size counts, and its footer where one ends an ID3v2.4
  /// tag ("If a footer is present this equals to ('total size' - 20) bytes, otherwise ('total size' - 10) bytes",
  /// `id3-v2-4-structure` section 3.1). The size of versions 2 and 3 excludes the header alone ("total tag size -
  /// 10", `id3-v2-3` section 3.1; `id3-v2-2` section 3.1), and theirs and every other version's flags name no footer.
  pub(crate) fn tag_length(self) -> u64 {
    let footer = self.major_version == FOOTER_MAJOR_VERSION && self.flags & FOOTER_PRESENT != 0;
    let footer_length = if footer { FOOTER_LENGTH } else { 0 };
    widen(HEADER_LENGTH)
      .saturating_add(u64::from(self.size))
      .saturating_add(footer_length)
  }
}

/// The value of the synchsafe integer `bytes`, most significant byte first, each of whose bytes carries 7 bits
/// (`id3-v2-4-structure` section 6.2): "a 257 bytes long tag is represented as $00 00 02 01" (`id3-v2-3` section
/// 3.1).
fn synchsafe(bytes: [u8; SIZE_LENGTH]) -> u32 {
  // Four bytes of 7 bits fill 28 bits, so no shift loses a bit.
  bytes.iter().fold(0_u32, |value, byte| {
    value.wrapping_shl(SYNCHSAFE_BITS_PER_BYTE) | u32::from(*byte)
  })
}
