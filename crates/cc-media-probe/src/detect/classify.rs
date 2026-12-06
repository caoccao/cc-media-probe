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

//! The outcome of detection from every rule's judgment (plan section 8.6; `api.md` sections 5.1 and 8;
//! `docs/design/detection.md` sections 5.5, 8 and 9): the entries that matched, in their rank; a family where none
//! did; insufficient data where a rule waits, with the least length that decides and why, a limit before the input's
//! end, neither where only the pinned prefix of a forward-only source kept the rules; and the hints otherwise.

use std::cmp::Reverse;
use std::ffi::OsStr;

use super::constants::common::{EXTENSION_SEPARATOR, INVENTORY_LENGTH};
use super::entry::Family;
use super::evaluation::Evaluation;
use super::held::{Cut, Held};
use super::inventory::{FAMILIES, INVENTORY};
use super::judgment::{judge_entry, judge_family};
use super::level::Level;
use crate::Format;

/// The hints of a detection: the format option, which names any format, a family included, and the file name, either
/// absent (`api.md` section 4.3).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hints<'hint> {
  format: Option<&'hint Format>,
  file_name: Option<&'hint OsStr>,
}

impl<'hint> Hints<'hint> {
  /// Hints with the format option naming `format`, and the file name `file_name`.
  pub(crate) fn new(format: Option<&'hint Format>, file_name: Option<&'hint OsStr>) -> Self {
    Self { format, file_name }
  }

  /// The format that the format option names.
  pub(crate) fn format(&self) -> Option<&'hint Format> {
    self.format
  }

  /// The entry that the file name names, where it names one.
  pub(crate) fn file_entry(&self) -> Option<usize> {
    self.file_name.and_then(entry_of_file_name)
  }
}

/// A format that a candidate names: an entry of the inventory, or a family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Named {
  /// The entry at this index of the inventory.
  Entry(usize),
  /// A family.
  Family(Family),
}

impl Named {
  /// The public format that it names.
  pub(crate) fn format(self) -> Format {
    match self {
      Named::Entry(index) => INVENTORY
        .get(index)
        .map_or(Format::IsoBaseMedia, |entry| entry.format.clone()),
      Named::Family(family) => family.format(),
    }
  }

  /// Its position in the inventory's order, at which alone the families come after every entry, the ISO family before
  /// the RIFF family (section 9).
  fn position(self) -> usize {
    match self {
      Named::Entry(index) => index,
      Named::Family(family) => FAMILIES
        .iter()
        .position(|known| known.family == family)
        .map_or(usize::MAX, |index| INVENTORY_LENGTH.saturating_add(index)),
    }
  }

  /// Whether it is the format that `format` names.
  fn is(self, format: &Format) -> bool {
    match self {
      Named::Entry(index) => INVENTORY.get(index).is_some_and(|entry| entry.format == *format),
      Named::Family(family) => family.format() == *format,
    }
  }
}

/// A candidate of an ambiguous detection: the entry at an index of the inventory, at the level at which its rule
/// matched.
pub(crate) type Candidate = (usize, Level);

/// The entries that matched, each at its level, held without a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Matched {
  levels: [Option<Level>; INVENTORY_LENGTH],
}

impl Matched {
  /// No entry.
  fn new() -> Self {
    Self {
      levels: [None; INVENTORY_LENGTH],
    }
  }

  /// Adds the entry at `entry`, matched at `level`.
  fn add(&mut self, entry: usize, level: Level) {
    if let Some(slot) = self.levels.get_mut(entry) {
      *slot = Some(level);
    }
  }

  /// The entries, in their rank with `hints`.
  pub(crate) fn ranked(&self, hints: &Hints) -> Candidates {
    let mut candidates = Candidates::new();
    for (entry, level) in self.levels.iter().enumerate() {
      if let Some(level) = level {
        candidates.push(entry, *level);
      }
    }
    let count = candidates.count;
    if let Some(list) = candidates.list.get_mut(..count) {
      list.sort_by_key(|(entry, level)| rank_key(Named::Entry(*entry), *level, hints));
    }
    candidates
  }
}

/// The candidates of an ambiguous detection, in their rank, held without a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Candidates {
  list: [Candidate; INVENTORY_LENGTH],
  count: usize,
}

impl Candidates {
  /// No candidate.
  fn new() -> Self {
    Self {
      list: [(0, Level::Low); INVENTORY_LENGTH],
      count: 0,
    }
  }

  /// Adds the entry at `entry`, matched at `level`.
  fn push(&mut self, entry: usize, level: Level) {
    if let Some(slot) = self.list.get_mut(self.count) {
      *slot = (entry, level);
      self.count = self.count.saturating_add(1);
    }
  }

  /// The candidates, in their rank.
  pub(crate) fn as_slice(&self) -> &[Candidate] {
    self.list.get(..self.count).unwrap_or_default()
  }
}

/// The outcome of detection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Classified {
  /// One entry matched, at a level.
  Identified(Candidate),
  /// Several entries matched, which `Matched::ranked` ranks.
  Ambiguous(Matched),
  /// No entry matched, and a family's rule did.
  FamilyOnly(Family),
  /// Nothing matched, and a rule waits for more bytes: the least length of the input that decides, where a longer
  /// input or a larger limit can give it, and why the bytes were too few, a limit before the input's end, none where
  /// only the pinned prefix kept the rules.
  Insufficient {
    /// The least length that decides.
    needed: Option<u64>,
    /// Why the bytes were too few.
    reason: Option<Cut>,
    /// Where reading stopped, where detection knows it: the input's end, the read that a limit refused first, or the
    /// end of the pinned prefix, which a probe's error gives (`api.md` section 10.1).
    stop: Option<u64>,
    /// The entries and families whose rule waits at the pinned prefix, a probe's candidates where only the prefix
    /// kept the rules (section 5.6).
    pinned: Pinned,
  },
  /// Nothing matched or waits, and a hint names a format: the format option's, or else the entry that the file name
  /// names.
  HintOnly(Hinted),
  /// Nothing matched or waits, and there is no hint.
  Unknown,
}

/// Where the hint of a hint-only outcome came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hinted {
  /// The format option, which may name a family or a format of a newer version.
  FormatOption,
  /// The file name, which names the entry at this index.
  FileName(usize),
}

/// The entries and families whose rule waits at a forward-only source's pinned prefix, a bit each, held without a
/// buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pinned {
  entries: u64,
  families: u64,
}

impl Pinned {
  /// Adds `named`.
  fn add(&mut self, named: Named) {
    let (bits, index) = match named {
      Named::Entry(index) => (&mut self.entries, index),
      Named::Family(family) => (
        &mut self.families,
        FAMILIES
          .iter()
          .position(|known| known.family == family)
          .unwrap_or(usize::MAX),
      ),
    };
    let bit = u32::try_from(index).ok().and_then(|index| 1_u64.checked_shl(index));
    *bits |= bit.unwrap_or_default();
  }

  /// The entries and families, in the inventory's order, the families after every entry.
  pub(crate) fn iter(self) -> impl Iterator<Item = Named> {
    let has = |bits: u64, index: usize| {
      let bit = u32::try_from(index).ok().and_then(|index| 1_u64.checked_shl(index));
      bit.is_some_and(|bit| bits & bit != 0)
    };
    let entries = (0..INVENTORY_LENGTH)
      .filter(move |index| has(self.entries, *index))
      .map(Named::Entry);
    let families = FAMILIES
      .iter()
      .enumerate()
      .filter(move |(index, _)| has(self.families, *index))
      .map(|(_, known)| Named::Family(known.family));
    entries.chain(families)
  }
}

/// The rules that wait: the least length that decides among those that a limit or the input's end kept, and the
/// strongest reason.
#[derive(Default)]
struct Waiting {
  needed: Option<u64>,
  reason: Option<Cut>,
  pinned: Pinned,
}

impl Waiting {
  /// Adds the rule of `named`, which waits for `length` bytes, for `reason`.
  fn add(&mut self, named: Named, length: u64, reason: Cut) {
    if reason == Cut::PinnedPrefix {
      self.pinned.add(named);
    } else {
      self.needed = Some(self.needed.map_or(length, |least| least.min(length)));
    }
    self.reason = Some(Cut::join(self.reason, reason));
  }

  /// The outcome of insufficient data over `held`: the length where a larger limit or a longer input decides, and the
  /// reason, a limit before the input's end; neither where only the pinned prefix kept the rules from deciding; and
  /// where reading stopped for the strongest reason, the pinned prefix's included.
  fn outcome(&self, held: &Held) -> Classified {
    Classified::Insufficient {
      needed: self.needed,
      reason: self.reason.filter(|reason| *reason != Cut::PinnedPrefix),
      stop: self.reason.and_then(|reason| held.stop(reason)),
      pinned: self.pinned,
    }
  }
}

/// The outcome of detection over `held` with `hints`.
pub(crate) fn classify(held: &Held, hints: &Hints) -> Classified {
  let mut matched = Matched::new();
  let mut waiting = Waiting::default();
  for index in 0..INVENTORY.len() {
    let Some(judgment) = judge_entry(index, held) else {
      continue;
    };
    match judgment.evaluation {
      Evaluation::Match(level) => matched.add(index, level),
      Evaluation::Pending(length) => waiting.add(Named::Entry(index), length, judgment.reason),
      Evaluation::Family(_) | Evaluation::NoMatch => {}
    }
  }
  let mut family = None;
  for index in 0..FAMILIES.len() {
    let Some(judgment) = judge_family(index, held) else {
      continue;
    };
    match judgment.evaluation {
      Evaluation::Family(found) => family = family.or(Some(found)),
      Evaluation::Pending(length) => {
        let named = FAMILIES
          .get(index)
          .map_or(Named::Entry(index), |known| Named::Family(known.family));
        waiting.add(named, length, judgment.reason);
      }
      Evaluation::Match(_) | Evaluation::NoMatch => {}
    }
  }
  match (matched.ranked(hints).as_slice(), family) {
    ([only], _) => Classified::Identified(*only),
    ([_, _, ..], _) => Classified::Ambiguous(matched),
    ([], Some(found)) => Classified::FamilyOnly(found),
    ([], None) if waiting.reason.is_some() => waiting.outcome(held),
    ([], None) => hinted(hints),
  }
}

/// The hint-only outcome of `hints`, the format option's hint first, which may name a family or a format of a newer
/// version; unknown without one.
fn hinted(hints: &Hints) -> Classified {
  if hints.format().is_some() {
    return Classified::HintOnly(Hinted::FormatOption);
  }
  hints.file_entry().map_or(Classified::Unknown, |entry| {
    Classified::HintOnly(Hinted::FileName(entry))
  })
}

/// The key that ranks a candidate of `named` at `level`: a higher level first, then the format that the format option
/// names, a family as an entry, then the one that the file name names, then the inventory's order, at which alone the
/// families come after every entry, as the fifth review of the proposal asked (`api.md` section 5.1), so that no two
/// candidates tie.
pub(crate) fn rank_key(named: Named, level: Level, hints: &Hints) -> (Reverse<Level>, bool, bool, usize) {
  (
    Reverse(level),
    !hints.format().is_some_and(|format| named.is(format)),
    hints.file_entry().map(Named::Entry) != Some(named),
    named.position(),
  )
}

/// The entry that a file name's last extension names, compared without regard to ASCII case: the first in the
/// inventory's order that lists it.
pub(crate) fn entry_of_file_name(file_name: &OsStr) -> Option<usize> {
  let bytes = file_name.as_encoded_bytes();
  let separator = u8::try_from(EXTENSION_SEPARATOR).ok()?;
  let at = bytes.iter().rposition(|byte| *byte == separator)?;
  let extension = bytes.get(at.checked_add(1)?..)?;
  INVENTORY.iter().position(|entry| {
    entry
      .extensions
      .iter()
      .any(|known| known.as_bytes().eq_ignore_ascii_case(extension))
  })
}
