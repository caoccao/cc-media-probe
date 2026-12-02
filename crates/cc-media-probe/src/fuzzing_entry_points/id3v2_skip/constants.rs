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

//! The outcomes of the ID3v2 skip's target and the table of its model (`docs/design/test-kit.md` section 6.3), from
//! the tag header of each version of the specification (`id3-v2-2`, `id3-v2-3` and `id3-v2-4-structure` section 3.1).

use super::model::Rule;

/// The outcome of an input whose bytes begin with no ID3v2 header.
pub(super) const NO_TAG: &str = "no_tag";
/// The outcome of an input that ends before a header's 10 bytes while its bytes can still begin one.
pub(super) const SHORT: &str = "short";
/// The outcome of an input that begins with a whole ID3v2 tag, followed by more bytes or by none.
pub(super) const TAG: &str = "tag";
/// The outcome of an input that begins with an ID3v2 tag that its end cuts short.
pub(super) const CUT_SHORT: &str = "cut_short";
/// The outcome of an input on which the skip and its model disagree, which the fuzz target reports as a failure.
pub(super) const MISMATCH: &str = "mismatch";

/// The rule of each byte of a header, in order: "ID3", two bytes of the version below `$FF`, the flags, and four
/// bytes of the size below `$80` ("$49 44 33 yy yy xx zz zz zz zz", section 3.1 of each version).
pub(super) const RULES: [Rule; 10] = [
  Rule::Is(0x49),
  Rule::Is(0x44),
  Rule::Is(0x33),
  Rule::Below(0xFF),
  Rule::Below(0xFF),
  Rule::Any,
  Rule::Below(0x80),
  Rule::Below(0x80),
  Rule::Below(0x80),
  Rule::Below(0x80),
];

/// The place of the major version among a header's bytes.
pub(super) const MAJOR_VERSION_PLACE: usize = 3;
/// The place of the revision number among a header's bytes.
pub(super) const REVISION_PLACE: usize = 4;
/// The place of the flags among a header's bytes.
pub(super) const FLAGS_PLACE: usize = 5;
/// The place of the size's first byte among a header's bytes.
pub(super) const SIZE_PLACE: usize = 6;
/// The weight of each byte of the size, 2^21, 2^14, 2^7 and 1: a synchsafe integer keeps 7 bits of each byte
/// (`id3-v2-4-structure` section 6.2).
pub(super) const SIZE_WEIGHTS: [u64; 4] = [2_097_152, 16_384, 128, 1];
/// The version whose flags can add a footer (`id3-v2-4-structure` section 3.4).
pub(super) const FOOTER_VERSION: u8 = 4;
/// The flag "d - Footer present", bit 4 (`id3-v2-4-structure` section 3.1).
pub(super) const FOOTER_FLAG: u8 = 0b0001_0000;
/// The bytes of a header, and those of a footer (`id3-v2-4-structure` sections 3.1 and 3.4).
pub(super) const HEADER_OR_FOOTER: u64 = 10;
