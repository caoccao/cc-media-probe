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

//! Which normalized video fields a codec header gives as a configuration declares them for the stream, rather than as
//! its bitstream states them: an H.264 configuration record's profile and level, and its High-profile extension's bit
//! depth and chroma format, which stand only where the parameter sets establish none (`api.md` section 11.5; the
//! maintainer's choice at plan Phase 4, task 8, part 8b). The container gives them the provenance `Declared`.

/// A normalized video field that a configuration can declare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeclaredField {
  /// The profile.
  Profile,
  /// The level.
  Level,
  /// The common bit depth.
  BitDepth,
  /// The chroma format.
  ChromaFormat,
  /// The tier.
  Tier,
}

impl DeclaredField {
  /// The bit of the field in a set of them.
  fn bit(self) -> u8 {
    1_u8.wrapping_shl(self as u32)
  }
}

/// The fields of a header that a configuration declared, one bit for each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Declared(u8);

impl Declared {
  /// Marks `field` as declared.
  pub(crate) fn insert(&mut self, field: DeclaredField) {
    self.0 |= field.bit();
  }

  /// Whether `field` is declared.
  pub(crate) fn contains(self, field: DeclaredField) -> bool {
    self.0 & field.bit() != 0
  }
}
