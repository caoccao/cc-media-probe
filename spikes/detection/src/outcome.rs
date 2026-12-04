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

//! The six outcomes of detection (plan section 8.6; `api.md` section 8), as the spike gives them.

use crate::input::Counter;
use crate::level::Level;

/// A family that detection is certain of when no entry lists the specific type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
  /// The ISO base media family.
  IsoBaseMedia,
  /// The RIFF family.
  Riff,
}

/// A format that a hint names: an entry of the inventory, or a family, which the public `Format` names as well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
  /// The entry at this index of the inventory.
  Entry(usize),
  /// A family.
  Family(Family),
}

/// A candidate of an ambiguous detection: the entry at an index of the inventory, at a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
  /// The index of the entry in the inventory.
  pub entry: usize,
  /// The level at which its rule matched.
  pub level: Level,
}

/// Why detection had too few bytes, where it knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
  /// The input ended.
  TruncatedInput,
  /// The limit of a counter refused the next read.
  LimitExhausted(Counter),
}

/// Where a hint came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintOrigin {
  /// The file name's extension.
  FileName,
  /// The format option.
  FormatOption,
}

/// A hint that detection could not confirm: the format that it names, and where it came from (`api.md` section 8,
/// `Hint`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hint {
  /// The format that the hint names.
  pub format: Format,
  /// Where the hint came from.
  pub origin: HintOrigin,
}

/// The outcome of detection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
  /// One entry matched.
  Identified {
    /// The index of the entry.
    entry: usize,
    /// Its level.
    level: Level,
  },
  /// No entry matched, and a family's rule did.
  FamilyOnly(Family),
  /// Several entries matched, in their rank.
  Ambiguous(Vec<Candidate>),
  /// Nothing matched, and a hint names a format.
  HintOnly {
    /// The format that the hint names: an entry, or a family, which the format option can name.
    format: Format,
    /// Where the hint came from.
    origin: HintOrigin,
  },
  /// Nothing matched, and a rule waits for more bytes.
  InsufficientData {
    /// The least length of the input that decides, where a longer input can give it.
    needed: Option<u64>,
    /// Why the bytes were too few, where detection knows.
    reason: Option<Reason>,
  },
  /// Nothing matched, and there is no hint.
  Unknown,
}
