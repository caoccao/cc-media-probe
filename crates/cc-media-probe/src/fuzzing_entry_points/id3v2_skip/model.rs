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

//! The model of the ID3v2 skip, written apart from it: a rule for each byte of a header's pattern, and a size that
//! weighs each of its bytes by its place (`id3-v2-2`, `id3-v2-3` and `id3-v2-4-structure` section 3.1), with the
//! bytes that the check of a header reads, those up to the first that breaks a rule, as the maintainer chose at the
//! review of plan revision 115.

use super::constants::{
  CUT_SHORT, FLAGS_PLACE, FOOTER_FLAG, FOOTER_VERSION, HEADER_OR_FOOTER, MAJOR_VERSION_PLACE, NO_TAG, REVISION_PLACE,
  RULES, SHORT, SIZE_PLACE, SIZE_WEIGHTS, TAG,
};
use crate::utilities::widen;

/// What one byte of a header's pattern allows.
#[derive(Clone, Copy, Debug)]
pub(super) enum Rule {
  /// This byte and no other.
  Is(u8),
  /// A byte below this one.
  Below(u8),
  /// Any byte.
  Any,
}

impl Rule {
  /// Whether the rule allows `byte`.
  fn allows(self, byte: u8) -> bool {
    match self {
      Rule::Is(expected) => byte == expected,
      Rule::Below(bound) => byte < bound,
      Rule::Any => true,
    }
  }
}

/// What the skip saw at an input's start, or what the model says that it should see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Seen {
  /// No header begins the bytes.
  NoTag,
  /// The bytes end before a header's 10 while they can still begin one.
  Short,
  /// A tag.
  Tag {
    /// The position just past the tag.
    end: u64,
    /// The major version and the revision number.
    version: (u8, u8),
    /// Whether the input ends inside the tag.
    cut_short: bool,
  },
}

impl Seen {
  /// The outcome, by name.
  pub(super) fn outcome(self) -> &'static str {
    match self {
      Seen::NoTag => NO_TAG,
      Seen::Short => SHORT,
      Seen::Tag { cut_short: false, .. } => TAG,
      Seen::Tag { cut_short: true, .. } => CUT_SHORT,
    }
  }
}

/// What the skip should see at the start of `bytes`, with the bytes that the check of the header should read: no tag
/// where a byte breaks its rule, read up to that byte, a short input where the bytes end first, all of them read, and
/// otherwise a tag that ends after its header, the bytes that its size counts and, for version 4 with the flag of a
/// footer, its footer, with the header read.
pub(super) fn modeled(bytes: &[u8]) -> (Seen, u64) {
  let broken = RULES.iter().zip(bytes).position(|(rule, byte)| !rule.allows(*byte));
  if let Some(place) = broken {
    return (Seen::NoTag, widen(place).saturating_add(1));
  }
  if bytes.len() < RULES.len() {
    return (Seen::Short, widen(bytes.len()));
  }
  let byte = |place: usize| bytes.get(place).copied().unwrap_or_default();
  let size = SIZE_WEIGHTS
    .iter()
    .zip(SIZE_PLACE..)
    .map(|(weight, place)| weight.saturating_mul(u64::from(byte(place))))
    .sum::<u64>();
  let major_version = byte(MAJOR_VERSION_PLACE);
  let footer = major_version == FOOTER_VERSION && byte(FLAGS_PLACE) & FOOTER_FLAG == FOOTER_FLAG;
  let end = HEADER_OR_FOOTER
    .saturating_add(size)
    .saturating_add(if footer { HEADER_OR_FOOTER } else { 0 });
  let tag = Seen::Tag {
    end,
    version: (major_version, byte(REVISION_PLACE)),
    cut_short: end > widen(bytes.len()),
  };
  (tag, widen(RULES.len()))
}
