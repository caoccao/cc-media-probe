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

//! `Bytes`, what the sources gave, as far as their entries and the usage beside them tell.
//!
//! A source whose entry does not say how many bytes it gave can have given what the usage counts beyond those that say
//! it, and no more, as the review of plan revision 292 asked, which read a header partly parsed out of a companion
//! beside a usage of which the probed file had given every byte.
//!
//! **An alias is read through the source that it names,** which was open for it. One of an outcome of a newer version
//! can have given a byte of its own instead, since only that version knows. Where it did not, the source that it names
//! gave the byte, so that one had been opened too, and the usage counts it, as the review of plan revision 299 asked,
//! which read such an alias of no byte beside one source opened for the two. So which of them gave it depends on which
//! sources were opened (`Bytes::given`), and what can have been is tried (`super::readings`).

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::source::{SourceEntry, SourceIdentifier};
use crate::utilities::widen;

/// The entries of a source table by the source that each describes, so that no check searches the table again for each
/// alias.
type Entries<'table> = HashMap<SourceIdentifier, &'table SourceEntry>;

/// What the sources gave, whichever of them were opened.
pub(super) struct Bytes<'table> {
  entries: Entries<'table>,
  /// The sources that gave a byte, though their entries do not say how many.
  giving: HashSet<SourceIdentifier>,
  /// How many aliases of an outcome of a newer version gave a byte or were read through their source, by that source,
  /// which can have given it, and which they are.
  either: BTreeMap<SourceIdentifier, usize>,
  aliases: HashSet<SourceIdentifier>,
  /// The bytes that the usage counts beyond those of the entries.
  left: u64,
}

/// What they gave where those sources were opened.
pub(super) struct Given<'bytes> {
  bytes: &'bytes Bytes<'bytes>,
  opened: &'bytes HashSet<SourceIdentifier>,
  /// The bytes that the usage counts beyond those of the entries and one of each source that gave one.
  left: u64,
}

impl<'table> Bytes<'table> {
  /// Those of `sources` beside a usage of `total` bytes, where each source of `read` gave a byte, and none where one
  /// of them cannot have.
  pub(super) fn of(
    sources: &'table [SourceEntry],
    total: u64,
    read: &HashSet<SourceIdentifier>,
  ) -> Option<Bytes<'table>> {
    let told: u64 = sources
      .iter()
      .filter_map(SourceEntry::bytes_read)
      .fold(0, u64::saturating_add);
    let mut bytes = Bytes {
      entries: sources.iter().map(|entry| (entry.identifier(), entry)).collect(),
      giving: HashSet::new(),
      either: BTreeMap::new(),
      aliases: HashSet::new(),
      left: total.saturating_sub(told),
    };
    let mut read = sources.iter().filter(|entry| read.contains(&entry.identifier()));
    let is_possible = read.all(|entry| bytes.take_one(entry));
    bytes.either.retain(|first, _| !bytes.giving.contains(first));
    is_possible.then_some(bytes)
  }

  /// Takes that the source of `entry` gave a byte, where it can have.
  fn take_one(&mut self, entry: &'table SourceEntry) -> bool {
    let first = entry.alias_of().and_then(|first| self.entries.get(&first).copied());
    let own = Some(entry).filter(|entry| first.is_none() || entry.read_through().is_none());
    let mut givers = first.into_iter().chain(own);
    if givers.any(|giver| giver.bytes_given() > Some(0)) {
      return true;
    }
    let untold = |giver: &&SourceEntry| giver.bytes_given().is_none();
    match (first.filter(untold), own.filter(untold)) {
      (Some(first), Some(own)) => {
        let count = self.either.entry(first.identifier()).or_default();
        *count = count.saturating_add(1);
        self.aliases.insert(own.identifier());
        true
      }
      (Some(giver), None) | (None, Some(giver)) => {
        self.giving.insert(giver.identifier());
        true
      }
      (None, None) => false,
    }
  }

  /// The companions that gave a byte for certain, so that they were opened, though their entries do not say it.
  pub(super) fn giving(&self) -> impl Iterator<Item = SourceIdentifier> {
    let giving = self.giving.iter().copied();
    giving.filter(|source| self.entries.get(source).is_some_and(|entry| entry.was_requested()))
  }

  /// The companions that can have given a byte for the aliases of a newer outcome that name them, where they were
  /// opened: for two at the least, which one byte serves then, or, where `serves_a_header`, for any that a header can
  /// have been read in. Those that serve the most come first.
  pub(super) fn that_can_serve(&self, serves_a_header: bool) -> Vec<SourceIdentifier> {
    let mut served = self.either.clone();
    if serves_a_header {
      let aliases = self.entries.values().filter(|entry| entry.read_through().is_none());
      for first in aliases.filter_map(|entry| entry.alias_of()) {
        served.entry(first).or_default();
      }
    }
    let can_have = |source: &SourceIdentifier| {
      self
        .entries
        .get(source)
        .is_some_and(|entry| entry.was_requested() && entry.bytes_given().is_none())
    };
    let mut found: Vec<(usize, SourceIdentifier)> = served
      .into_iter()
      .filter(|(first, count)| (serves_a_header || *count > 1) && can_have(first))
      .map(|(first, count)| (count, first))
      .collect();
    found.sort_by_key(|(count, first)| (std::cmp::Reverse(*count), *first));
    found.into_iter().map(|(_, first)| first).collect()
  }

  /// Whether something can have been read of the companion of `entry`, of its own or through the one that it names,
  /// whichever of all were opened.
  pub(super) fn can_have_been_read(&self, entry: &SourceEntry) -> bool {
    let can_give = |entry: &SourceEntry| entry.bytes_given().map_or(self.left > 0, |bytes| bytes > 0);
    let first = entry.alias_of().and_then(|first| self.entries.get(&first));
    let of_its_own = entry.read_through().is_none() && can_give(entry);
    of_its_own || first.is_some_and(|first| can_give(first))
  }

  /// What the sources gave where those companions were `opened`, or nothing where the usage does not count a byte for
  /// each that gave one.
  pub(super) fn given<'bytes>(&'bytes self, opened: &'bytes HashSet<SourceIdentifier>) -> Option<Given<'bytes>> {
    let mut given = Given {
      bytes: self,
      opened,
      left: self.left,
    };
    // One byte of a source that was open serves every alias of it.
    let of_the_aliases = self
      .either
      .iter()
      .map(|(first, count)| if given.was_open(*first) { 1 } else { *count });
    let count = of_the_aliases.fold(self.giving.len(), usize::saturating_add);
    given.left = self.left.checked_sub(widen(count))?;
    Some(given)
  }
}

impl Given<'_> {
  /// Whether that source was open: the probed file, or a companion that was opened.
  fn was_open(&self, source: SourceIdentifier) -> bool {
    self.opened.contains(&source) || source == SourceIdentifier::primary()
  }

  /// Whether the source gave a byte of its own for certain.
  fn gave(&self, source: SourceIdentifier) -> bool {
    let is_told = |entry: &&SourceEntry| entry.bytes_given() > Some(0);
    self.bytes.giving.contains(&source)
      || self.bytes.entries.get(&source).is_some_and(is_told)
      || (self.bytes.either.contains_key(&source) && self.was_open(source))
  }

  /// Whether the source gave a byte for certain or can have given one beside all that did.
  fn can_have_given_its_own(&self, source: SourceIdentifier) -> bool {
    let is_untold = |entry: &&SourceEntry| entry.bytes_given().is_none();
    self.gave(source) || (self.left > 0 && self.bytes.entries.get(&source).is_some_and(is_untold))
  }

  /// Whether something can have been read of the source of `entry`, of its own or through the one that it names.
  pub(super) fn can_have_given(&self, entry: &SourceEntry) -> bool {
    let own = entry.identifier();
    let through = entry.alias_of().filter(|first| self.was_open(*first));
    // One that gave a byte for want of the source that it names is among those that did.
    let gave_its_own = || {
      let is_open = |first: SourceIdentifier| self.bytes.either.contains_key(&first) && !self.was_open(first);
      entry.alias_of().is_some_and(is_open) && self.bytes.aliases.contains(&own)
    };
    through.is_some_and(|first| self.can_have_given_its_own(first))
      || (entry.read_through().is_none() && (self.can_have_given_its_own(own) || gave_its_own()))
  }
}
