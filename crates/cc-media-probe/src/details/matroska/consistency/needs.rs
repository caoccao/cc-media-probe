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

//! What the details of a report that is read, or of an error's observations, hold or lack that a probe warns of in the
//! first segment, and which of the warnings that are kept can be of it (consistency check). Each warning stands at
//! the start of its element, so it has the bytes up to the next one that something is known of, and is of nothing that
//! takes more. What no warning has room for needs one that was omitted.
//!
//! **A warning that nothing in the details has** is of an element that they do not tell of: a value that was not kept, or
//! one of a copy that another replaced. Its bytes are in the segment beside those of the details.
//!
//! **An entry that lacks an identity** has one warning for whatever it lacks. An identity that is stored with a length
//! that no number has is there, so where that warning is missing each one that the details lack has a warning of its own
//! and the bytes of such an element, which its entry and the `Tracks` hold. A `CodecID` can have any length, so one that
//! is missing is never stored.
//!
//! The review of plan revision 319 read a report with a warning of a title three bytes ahead of its end, and one whose
//! segment had no room for the `TrackUID` that a warning told of. That of plan revision 320 read two such identities of
//! which one alone had its room, and one that its entry had no size field for.

use std::cmp::Reverse;

use super::constants::{
  BEYOND_A_NUMBER, ENTRY_ALTERNATIVES, FOUR_OCTETS, LEAST_ELEMENT, LEAST_UNDECODED_TEXT, MASTERS_BESIDE_ENTRIES,
  MOST_ENTRIES, NUMBERS, ONE_OCTET, THREE_OCTETS, TWO_OCTETS,
};
use super::content::{element, text};
use super::entries::{Entries, EntryChoice, Required, TrackWarnings};
use super::matching::{placed, settle, settle_read};
use super::rooms::{Room, Rooms};
use crate::details::{LinkedSegment, MatroskaDetails};
use crate::model::UndecodedText;
use crate::utilities::widen;

/// The growth of the entries with one choice of warnings. A bad numeric identity can be
/// recognized from the header alone. A whole entry must have reached its last flag.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Growth {
  /// One bit per entry choice, set for the individual length warnings.
  pub(super) selected: usize,
  pub(super) reasons: usize,
  pub(super) streams: usize,
  pub(super) whole: u64,
  pub(super) read: u64,
  lengths: u64,
  flags: u64,
  versions: u64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Choice {
  growth: Growth,
  masters: u64,
  omitted: u64,
  wide: u64,
  wide_flags: u64,
}

impl Choice {
  /// One missing-element warning at the entry, or one diagnostic omission.
  fn master(mut self, available: u64) -> Self {
    if self.masters < available {
      self.masters = self.masters.saturating_add(1);
    } else {
      self.omitted = self.omitted.saturating_add(1);
    }
    self
  }

  /// In a whole entry, each missing flag needs its own length warning even when the
  /// master already warns of a missing codec. Numeric identities can share the master.
  fn alternatives(self, entry: &EntryChoice, available: u64) -> [Option<Self>; ENTRY_ALTERNATIVES] {
    let mut lengths = self;
    lengths.growth.selected = lengths.growth.selected.saturating_add(1);
    lengths.growth.whole = lengths.growth.whole.saturating_add(entry.growth);
    lengths.growth.lengths = lengths.growth.lengths.saturating_add(entry.numbers);
    lengths.wide = lengths.wide.saturating_add(entry.wide);
    let Some(cut) = entry.cut else {
      return [Some(self.master(available)), (entry.numbers > 0).then_some(lengths)];
    };
    let mut interrupted = self;
    lengths.growth.reasons = lengths.growth.reasons.saturating_add(cut.reasons);
    let growth = &mut interrupted.growth;
    growth.versions = growth.versions.saturating_add(u64::from(cut.newer));
    growth.streams = growth.streams.saturating_add(usize::from(cut.missing_note));
    growth.read = growth.read.saturating_add(cut.growth);
    growth.whole = growth.whole.saturating_add(cut.growth);
    if entry.bytes > 0 {
      lengths = lengths.master(available);
    }
    lengths.growth.read = lengths.growth.read.saturating_add(entry.growth);
    lengths.growth.flags = lengths.growth.flags.saturating_add(entry.numbers);
    lengths.wide_flags = lengths.wide_flags.saturating_add(entry.wide);
    [Some(interrupted), Some(lengths)]
  }
}

/// What needs a warning in the first segment, each by the fewest bytes of its element, the shortest first, and what the
/// details take there.
#[derive(Debug, Default)]
pub(super) struct Needs {
  pub(super) texts: Vec<u64>,
  pub(super) values: Vec<u64>,
  pub(super) warnings: TrackWarnings,
  pub(super) payloads: Vec<u64>,
  pub(super) entry_reasons: usize,
  pub(super) shared: usize,
  /// The longest first.
  pub(super) entries: Vec<EntryChoice>,
  /// How many elements can lack one of theirs and have their bytes in the details.
  pub(super) masters: u64,
  /// The bytes of the `Info`.
  pub(super) information: u64,
  pub(super) information_fields: Vec<u64>,
  /// Those of the entries, where the `Tracks` was met.
  pub(super) tracks: Option<u64>,
}

/// What the segment holds by the details and the warnings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Held {
  /// The fewest bytes of its data.
  pub(super) whole: u64,
  /// Those of them that were read.
  pub(super) read: u64,
}

fn sum(bytes: impl IntoIterator<Item = u64>) -> u64 {
  bytes.into_iter().fold(0, u64::saturating_add)
}

/// How many of `rooms` have so many bytes, by their `size`.
fn holding(rooms: &[Room], bytes: u64, size: impl Fn(&Room) -> u64) -> u64 {
  widen(rooms.iter().filter(|room| size(room) >= bytes).count())
}

/// Give the largest room to the largest element it can hold, leaving the shortest possible list
/// of the smallest possible elements to explain by another kind of warning or an omission.
fn unmatched(needs: &[u64], rooms: &[Room]) -> Vec<u64> {
  let mut available = rooms.iter().rev().peekable();
  let mut left = Vec::new();
  for bytes in needs.iter().rev() {
    if available.next_if(|room| room.read >= *bytes).is_none() {
      left.push(*bytes);
    }
  }
  left.reverse();
  left
}

impl Needs {
  /// Each entry has at most two explanations. Try the larger masters first, since every room
  /// that holds one also holds a shorter entry. Keep both byte counts for the same explanation.
  pub(super) fn growths(&self, masters: &[Room], spare: u64, values: &[Room], versions: u64) -> Vec<Growth> {
    let sizes = [ONE_OCTET, TWO_OCTETS].map(|octets| element(octets, BEYOND_A_NUMBER));
    let [numbers, wide] = sizes.map(|size| holding(values, size, |room| room.whole));
    if self.entries.len() > MOST_ENTRIES {
      if !self.can_explain(masters, spare, versions, numbers) {
        return Vec::new();
      }
      return self
        .least_growth(masters, spare, numbers, wide, versions)
        .map(|(whole, lengths)| Growth {
          whole,
          lengths,
          versions: versions.min(widen(self.possible_versions())),
          ..Growth::default()
        })
        .into_iter()
        .collect();
    }
    let [read, read_wide] = sizes.map(|size| holding(values, size, |room| room.read));
    let mut states = vec![Choice::default()];
    for entry in &self.entries {
      let available = holding(masters, entry.bytes, |room| room.read);
      let mut next = Vec::new();
      for mut choice in states {
        choice.growth.selected = choice.growth.selected.saturating_mul(ENTRY_ALTERNATIVES);
        for chosen in choice.alternatives(entry, available).into_iter().flatten() {
          let growth = chosen.growth;
          let omitted = chosen.omitted.saturating_add(growth.versions.saturating_sub(versions));
          // These are overlapping lower bounds on the same missing length
          // warnings. The assignment search charges each omission exactly once.
          let missing = growth
            .lengths
            .saturating_sub(numbers)
            .max(chosen.wide.saturating_sub(wide))
            .max(growth.flags.saturating_sub(read))
            .max(chosen.wide_flags.saturating_sub(read_wide));
          if self.affords(growth, 0) && omitted.saturating_add(missing) <= spare {
            next.push(chosen);
          }
        }
      }
      states = next;
    }
    states.into_iter().map(|state| state.growth).collect()
  }

  /// The least of these where the entries are too many to look at each choice, beside so many values with room for a number
  /// and for a `TrackUID`, or nothing where they do not suffice. It holds whatever the choice is: no value tells of a
  /// missing `CodecID`, and as few numbers have a value of their own as any choice leaves, those of a `TrackUID` too.
  /// What it leaves open is whether one choice gives both (the review of plan revision 323, which read an `invalid_value`
  /// for each of 11 missing `CodecID`s).
  ///
  /// A warning of an entry is the better used the more numbers the entry lacks. So the numbers without one are counted by
  /// the entries that lack so many or more of them and have none.
  fn least_growth(&self, masters: &[Room], spare: u64, numbers: u64, wide: u64, versions: u64) -> Option<(u64, u64)> {
    let open = |lacks: &dyn Fn(&EntryChoice) -> bool| {
      // A damaged entry missing CodecID can take a version instead of a master only
      // when the cut explains it. Each such substitution consumes one version warning.
      let mut forced = Vec::new();
      let mut all = Vec::new();
      let mut flags = 0_u64;
      for entry in self.entries.iter().rev() {
        match entry.cut {
          Some(cut) if !cut.newer => {}
          Some(_) if lacks(entry) => flags = flags.saturating_add(1),
          Some(_) if entry.bytes > 0 => all.push(entry.bytes),
          None if entry.numbers == 0 || lacks(entry) => {
            all.push(entry.bytes);
            forced.push(entry.bytes);
          }
          _ => {}
        }
      }
      // Versions can cover only the flexible entries. Check the fixed ones separately.
      let missing = |sizes: &[u64]| settle(sizes, masters, |room| room.read).0;
      missing(&all)
        .saturating_add(flags)
        .saturating_sub(versions)
        .max(missing(&forced))
        .saturating_sub(spare)
    };
    let told = sum((1..=widen(NUMBERS)).map(|least| open(&|entry| entry.numbers >= least)));
    let suffice = open(&|_| false) == 0 && open(&|entry| entry.wide > 0) <= wide && told <= numbers;
    // Changing a cut to a whole entry also removes its empty elements from the minimum.
    let empty = sum(self.entries.iter().filter_map(|entry| Some(entry.cut?.empty)));
    suffice.then(|| {
      (
        told
          .saturating_mul(element(ONE_OCTET, BEYOND_A_NUMBER))
          .saturating_sub(empty),
        told,
      )
    })
  }

  /// Every number of bytes that an element with a warning can need, each once.
  pub(super) fn sizes(&self) -> Vec<u64> {
    let entries = self.entries.iter().map(|entry| entry.bytes);
    let own = self
      .texts
      .iter()
      .chain(&self.values)
      .copied()
      .chain(self.warnings.all().map(|warning| warning.bytes));
    let numbers = [ONE_OCTET, TWO_OCTETS].map(|octets| element(octets, BEYOND_A_NUMBER));
    let least = [LEAST_ELEMENT, LEAST_UNDECODED_TEXT];
    let declared = self
      .warnings
      .noted
      .iter()
      .filter(|note| note.unread > 0)
      .map(|note| note.required.bytes.saturating_add(note.unread));
    let mut sizes: Vec<u64> = own.chain(entries).chain(numbers).chain(least).chain(declared).collect();
    sizes.sort_unstable();
    sizes.dedup();
    sizes
  }

  /// What it takes to look at each choice for the entries.
  pub(super) fn work(&self) -> usize {
    let entries = u32::try_from(self.entries.len().min(MOST_ENTRIES)).unwrap_or_default();
    ENTRY_ALTERNATIVES
      .saturating_pow(entries)
      .saturating_add(self.payloads.len())
      .saturating_add(self.information_fields.len())
  }

  fn possible_versions(&self) -> usize {
    self
      .entries
      .iter()
      .filter(|entry| entry.cut.is_some_and(|cut| cut.newer))
      .count()
  }

  /// A surviving half of a pair still belongs to the same track. Count the omissions
  /// required by each code even when too few paired offsets remain to name every flag.
  fn missing_by_position(&self, rooms: &Rooms) -> u64 {
    let missing = |single: &[Required], places: &[Room]| {
      let mut required = [single, &self.warnings.paired].concat();
      let mut available = [places, &rooms.paired].concat();
      required.sort_unstable();
      available.sort_unstable();
      placed(&required, &available).0
    };
    missing(&self.warnings.versions, &rooms.versions).saturating_add(missing(&self.warnings.values, &rooms.values))
  }

  /// What the segment holds beside these warnings, or nothing where they do not suffice with so many `omitted` ones.
  pub(super) fn met_by(&self, rooms: &Rooms, omitted: u64, work: &mut usize) -> Option<Held> {
    if self.entries.len() <= MOST_ENTRIES
      && rooms.is_exact
      && let Ok(result) = self.assigned(rooms, omitted, work)
    {
      return result;
    }
    // Outside either search bound, retain independent lower bounds on the placements
    // and counts. No single assignment is required to meet all of them together.
    // Both warnings of an invalid newer flag identify one element. Where there is no such pair,
    // at least one warning was omitted. The other can be a single version or value warning.
    if !self.warnings.paired.is_empty() && self.missing_by_position(rooms) > omitted {
      return None;
    }
    let paired: Vec<_> = self.warnings.paired.iter().map(|need| need.bytes).collect();
    let remaining = unmatched(&paired, &rooms.paired);
    let extra = rooms
      .paired
      .len()
      .saturating_sub(paired.len().saturating_sub(remaining.len()));
    let (open, versions) = placed(&self.warnings.versions, &rooms.versions);
    let omitted = omitted
      .checked_sub(open)?
      .checked_sub(placed(&self.warnings.paired, &rooms.paired).0)?;
    // Reserve room for empty FlagEnabled elements when a cut is possible. If a surviving
    // half-pair competes for the same room, try both uses of that version warning.
    let bounded = self.entries.len() > MOST_ENTRIES;
    let reserve = if bounded {
      0
    } else {
      versions.len().min(self.possible_versions())
    };
    let first = if remaining.is_empty() { reserve } else { 0 };
    // Only Info can supply a value before the first possible TrackEntry child.
    let early = rooms
      .early
      .and_then(|room| self.values.partition_point(|bytes| *bytes <= room.read).checked_sub(1));
    let others = widen(extra)
      .saturating_add(widen(rooms.earlier))
      .saturating_add(u64::from(rooms.early.is_some() && early.is_none()));
    let information = self
      .values
      .iter()
      .enumerate()
      .filter_map(|(index, bytes)| (Some(index) != early).then_some(*bytes));
    let ways = (first..=reserve).filter_map(|reserved| {
      let single = unmatched(&remaining, versions.get(reserved..)?);
      let used = remaining.len().saturating_sub(single.len());
      let left = widen(versions.len().saturating_sub(used));
      let shared = if bounded { widen(used) } else { 0 };
      let mut values = self.warnings.values.clone();
      let other = information.clone().chain(single);
      values.extend(other.map(|bytes| Required {
        bytes,
        before: 0,
        retained: true,
      }));
      values.sort_unstable();
      settle_read(&values, &rooms.values)
        .into_iter()
        .filter_map(|(open, values)| self.beside(rooms, omitted.checked_sub(open)?, &values, (left, shared), others))
        .min_by_key(|held| held.whole)
    });
    ways.min_by_key(|held| held.whole)
  }

  /// Count each surplus warning once. The bytes of a version used for an empty flag
  /// are already included in the entry on the cut side of the choice.
  fn beside(
    &self,
    rooms: &Rooms,
    omitted: u64,
    values: &[Room],
    (versions, shared): (u64, u64),
    extra: u64,
  ) -> Option<Held> {
    let mut required = self.warnings.texts.clone();
    for text in &mut required {
      text.before = text.before.saturating_add(LEAST_ELEMENT);
    }
    required.extend(self.texts.iter().map(|&bytes| Required {
      bytes,
      before: 0,
      retained: true,
    }));
    required.sort_unstable();
    let (undecoded, texts) = placed(&required, &rooms.texts);
    let spare = omitted.checked_sub(undecoded)?;
    // Beyond the choice bound, a surviving value can free a version for a cut. Only
    // as many versions as there are spare value warnings can change hands.
    let possible = versions.saturating_add(shared.min(widen(values.len())));
    let growths = self.growths(&rooms.entries, spare, values, possible);
    let masters = widen(rooms.entries.len())
      .saturating_sub(self.masters)
      .saturating_add(extra);
    let texts = widen(texts.len()).saturating_mul(LEAST_UNDECODED_TEXT);
    let held = |growth: u64, told: u64, used: u64| {
      let exchanged = used.saturating_sub(versions).min(shared);
      let others = masters
        .saturating_add(widen(values.len()).saturating_sub(told).saturating_sub(exchanged))
        .saturating_add(versions.saturating_sub(used));
      let others = others.saturating_mul(LEAST_ELEMENT).saturating_add(texts);
      let entries = self.tracks.map(|entries| entries.saturating_add(growth));
      let tracks = entries.map_or(0, |entries| element(FOUR_OCTETS, entries));
      let of_the_details = self.information.saturating_add(tracks);
      // A later start can have fewer of the others.
      if rooms.is_exact {
        of_the_details.saturating_add(others)
      } else {
        of_the_details
      }
    };
    growths
      .into_iter()
      .map(|growth| {
        if !rooms.is_exact {
          let minimum = held(0, 0, 0);
          return Held {
            whole: minimum,
            read: minimum,
          };
        }
        Held {
          whole: held(growth.whole, growth.lengths, growth.versions),
          read: held(growth.read, growth.flags, growth.versions),
        }
      })
      .filter(|held| held.read <= rooms.read)
      .min_by_key(|held| held.whole)
  }
}

impl MatroskaDetails {
  /// Undecoded Info texts. Each `CodecName` stays with its own entry.
  fn undecoded_texts(&self) -> impl Iterator<Item = u64> {
    let of = |octets: u64, own: Option<&UndecodedText>| own.map(|own| text(octets, None, Some(own)));
    let links = [self.previous_segment(), self.next_segment()].into_iter().flatten();
    let of_the_segment = [
      of(TWO_OCTETS, self.undecoded_title()),
      of(TWO_OCTETS, self.undecoded_muxing_application()),
      of(TWO_OCTETS, self.undecoded_writing_application()),
    ];
    let of_the_links = links.map(LinkedSegment::undecoded_filename);
    let of_three_octets = of_the_links.map(move |own| of(THREE_OCTETS, own));
    of_the_segment.into_iter().chain(of_three_octets).flatten()
  }

  /// What the details of an error need a warning for, or those of a report with these `entries` of its tracks.
  pub(super) fn needs(&self, entries: Option<Entries>) -> Needs {
    let (mut texts, mut values): (Vec<u64>, Vec<u64>) =
      (self.undecoded_texts().collect(), self.forbidden_values().collect());
    let tracks = entries.as_ref().map(|own| own.track_bytes);
    let Entries {
      choices: mut entries,
      mut warnings,
      payloads,
      ..
    } = entries.unwrap_or_default();
    warnings.versions.sort_unstable();
    warnings.paired.sort_unstable();
    texts.sort_unstable();
    values.sort_unstable();
    entries.sort_unstable_by_key(|own| Reverse(own.bytes));
    Needs {
      payloads,
      entry_reasons: 0,
      shared: 0,
      texts,
      values,
      warnings,
      entries,
      masters: widen(self.tracks().len()).saturating_add(MASTERS_BESIDE_ENTRIES),
      information: self.information(),
      information_fields: self.elements_of_the_information().filter(|bytes| *bytes > 0).collect(),
      tracks,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::cmp::Reverse;

  use super::super::entries::Cut;
  use super::{EntryChoice, Needs, Room, settle};

  #[test]
  fn a_layout_pays_for_all_entries_even_without_ambiguous_endings() {
    let needs = Needs {
      payloads: vec![18; 501],
      ..Needs::default()
    };
    assert!(needs.work() >= needs.payloads.len());
    assert!(2_400 * needs.work() > super::super::constants::MOST_WORK);
  }

  fn growths(needs: &Needs, masters: &[Room], spare: u64, values: &[Room], versions: u64) -> Vec<(u64, u64)> {
    needs
      .growths(masters, spare, values, versions)
      .into_iter()
      .map(|growth| (growth.whole, growth.lengths))
      .collect()
  }

  fn rooms(all: &[u64]) -> Vec<Room> {
    let mut all: Vec<u64> = all.to_vec();
    all.sort_unstable();
    all
      .into_iter()
      .map(|bytes| Room {
        read: bytes,
        whole: bytes,
        before: 0,
      })
      .collect()
  }

  /// What a search over every choice finds.
  fn fewest(needs: &[u64], rooms: &[Room]) -> usize {
    let Some((own, others)) = needs.split_first() else {
      return 0;
    };
    let without = fewest(others, rooms).saturating_add(1);
    let with = (0..rooms.len())
      .filter(|place| rooms[*place].read >= *own)
      .map(|place| {
        let mut left = rooms.to_vec();
        left.remove(place);
        fewest(others, &left)
      });
    with.min().unwrap_or(without).min(without)
  }

  #[test]
  fn as_few_as_can_be_have_no_room() {
    let lists = |count: usize| {
      let all = (0..4_usize.pow(3)).map(|bits| [bits % 4, bits / 4 % 4, bits / 16].map(|own| own as u64 * 2 + 1));
      let sorted = all.map(move |mut own| {
        own.sort_unstable();
        own[..count].to_vec()
      });
      sorted.collect::<Vec<_>>()
    };
    for needs in (0..4).flat_map(lists) {
      for own in (0..4).flat_map(lists) {
        let own = rooms(&own);
        let (open, left) = settle(&needs, &own, |room| room.read);
        assert_eq!(open, fewest(&needs, &own) as u64, "{needs:?} {own:?}");
        assert_eq!(left.len() + needs.len(), own.len() + usize::try_from(open).unwrap());
      }
    }
  }

  /// The least growth over every choice of who has a warning of an entry, an omitted one, or values.
  fn searched(entries: &[EntryChoice], masters: &[Room], spare: u64, values: &[Room]) -> Vec<(u64, u64)> {
    let mut least = std::collections::BTreeMap::new();
    for bits in 0..1_usize << entries.len() {
      let has_values = |place: &usize| bits & (1 << place) != 0;
      let (told, warned): (Vec<usize>, Vec<usize>) = (0..entries.len()).partition(has_values);
      if told.iter().any(|place| entries[*place].numbers == 0) {
        continue;
      }
      let sizes: Vec<u64> = warned.iter().map(|place| entries[*place].bytes).collect();
      let numbers = told.iter().flat_map(|place| {
        let own = entries[*place];
        (0..own.numbers).map(move |index| if index < own.wide { 12 } else { 11 })
      });
      let missing = fewest(&sizes, masters).saturating_add(fewest(&numbers.collect::<Vec<_>>(), values));
      if missing as u64 <= spare {
        let growth = told.iter().map(|place| entries[*place].growth).sum::<u64>();
        let count = told.iter().map(|place| entries[*place].numbers).sum::<u64>();
        let own = least.entry(count).or_insert(growth);
        *own = growth.min(*own);
      }
    }
    least.into_iter().map(|(count, growth)| (growth, count)).collect()
  }

  /// The least growth with each number of values.
  fn least(growths: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    let mut least = std::collections::BTreeMap::new();
    for (growth, count) in growths {
      let own = least.entry(count).or_insert(growth);
      *own = growth.min(*own);
    }
    least.into_iter().map(|(count, growth)| (growth, count)).collect()
  }

  #[test]
  fn the_entries_grow_as_little_as_can_be() {
    let kinds = [
      (9, 0, 0, 0),
      (9, 1, 1, 12),
      (14, 1, 0, 11),
      (14, 2, 1, 24),
      (20, 1, 1, 13),
      (30, 2, 0, 22),
    ];
    let kinds = kinds.map(|(bytes, numbers, wide, growth)| EntryChoice {
      before: 0,
      bytes,
      numbers,
      wide,
      growth,
      cut: None,
    });
    let mut found = [0, 0];
    for chosen in 0..6_usize.pow(3) {
      let mut entries: Vec<EntryChoice> = [chosen % 6, chosen / 6 % 6, chosen / 36].map(|own| kinds[own]).to_vec();
      entries.sort_unstable_by_key(|own| Reverse(own.bytes));
      let needs = Needs {
        entries: entries.clone(),
        ..Needs::default()
      };
      for masters in [&[][..], &[9], &[14, 25], &[9, 14, 30]] {
        for values in [&[][..], &[11], &[12, 12], &[10, 11, 12], &[11, 11, 12, 40]] {
          let (masters, values) = (rooms(masters), rooms(values));
          for spare in 0..2 {
            let own = least(growths(&needs, &masters, spare, &values, 0));
            let expected = searched(&entries, &masters, spare, &values);
            assert_eq!(own, expected, "{entries:?} {masters:?} {spare} {values:?}");
            // What is asked of too many entries is what every choice has.
            let [numbers, wide] = [11, 12].map(|bytes| super::holding(&values, bytes, |room| room.whole));
            let bound = needs.least_growth(&masters, spare, numbers, wide, 0);
            for (growth, count) in &expected {
              assert!(
                bound.is_some_and(|own| own.0 <= *growth && own.1 <= *count),
                "{entries:?} {masters:?} {spare} {values:?}"
              );
            }
            found[usize::from(own.is_empty())] += 1;
          }
        }
      }
    }
    assert!(found.iter().all(|count| *count > 500), "{found:?}");
  }

  /// Many entries are held to less than each choice asks for.
  #[test]
  fn many_entries_are_never_held_to_more() {
    let entry = EntryChoice {
      before: 0,
      bytes: 9,
      numbers: 1,
      wide: 1,
      growth: 12,
      cut: None,
    };
    let needs = Needs {
      entries: vec![entry; super::MOST_ENTRIES + 1],
      ..Needs::default()
    };
    let all = widened(needs.entries.len());
    assert_eq!(growths(&needs, &[], all, &[], 0), [(0, 0)]);
    assert_eq!(growths(&needs, &[], all - 1, &rooms(&[12]), 0), [(11, 1)]);
    assert_eq!(growths(&needs, &[], all - 1, &[], 0), []);
    assert_eq!(growths(&needs, &rooms(&[8]), all - 1, &[], 0), []);
    assert_eq!(growths(&needs, &rooms(&[9]), all - 1, &[], 0), [(0, 0)]);
  }

  /// Many entries have a warning for each number that they lack too, and no value tells of a missing `CodecID`.
  #[test]
  fn many_entries_need_a_warning_of_each_kind() {
    let own = |bytes, numbers, wide| EntryChoice {
      before: 0,
      bytes,
      numbers,
      wide,
      growth: 11 * numbers + wide,
      cut: None,
    };
    let of = |own: &[EntryChoice]| {
      let mut entries = own.repeat(6);
      entries.sort_unstable_by_key(|own| Reverse(own.bytes));
      Needs {
        entries,
        ..Needs::default()
      }
    };
    let many = |bytes: u64, count: usize| rooms(&vec![bytes; count]);
    let codecs = of(&[own(9, 0, 0); 2]);
    assert_eq!(growths(&codecs, &[], 0, &many(40, 40), 0), []);
    assert_eq!(growths(&codecs, &many(9, 11), 0, &many(40, 40), 0), []);
    assert_eq!(growths(&codecs, &many(9, 11), 1, &[], 0), [(0, 0)]);
    let numbers = of(&[own(12, 2, 0), own(9, 1, 1)]);
    assert_eq!(growths(&numbers, &[], 0, &many(12, 17), 0), []);
    assert_eq!(growths(&numbers, &[], 0, &many(12, 18), 0), [(198, 18)]);
    // A `TrackUID` takes a byte more than the others.
    assert_eq!(growths(&numbers, &[], 0, &many(11, 18), 0), []);
    // A warning of an entry tells of both of its numbers, where the entry fits.
    assert_eq!(growths(&numbers, &many(12, 6), 0, &many(12, 6), 0), [(66, 6)]);
    assert_eq!(growths(&numbers, &many(9, 6), 0, &many(12, 11), 0), []);
    assert_eq!(growths(&numbers, &many(9, 6), 0, &many(12, 12), 0), [(132, 12)]);
    // One of them has no `CodecID`, which takes the warning.
    let both = of(&[own(9, 0, 0), own(9, 3, 1)]);
    assert_eq!(growths(&both, &many(9, 6), 0, &many(12, 17), 0), []);
    assert_eq!(growths(&both, &many(9, 6), 0, &many(12, 18), 0), [(198, 18)]);
    assert_eq!(growths(&both, &many(9, 5), 0, &many(12, 40), 0), []);
  }

  #[test]
  fn an_uncertain_entry_uses_one_version_or_all_its_length_warnings() {
    let choice = EntryChoice {
      before: 0,
      bytes: 0,
      cut: Some(Cut {
        reasons: 0,
        newer: true,
        missing_note: false,
        empty: 4,
        growth: 0,
      }),
      numbers: 2,
      wide: 1,
      growth: 19,
    };
    for count in [1, super::MOST_ENTRIES, super::MOST_ENTRIES + 1] {
      let mut needs = Needs {
        entries: vec![choice; count],
        ..Needs::default()
      };
      let open = widened(count - 1);
      for (versions, omitted) in [(open, 0), (0, open)] {
        let accepts = |values: &[u64]| !growths(&needs, &[], omitted, &rooms(values), versions).is_empty();
        assert!(accepts(&[11, 12]));
        assert!(!accepts(&[12]));
        assert!(!accepts(&[11, 11]));
        assert_eq!(growths(&needs, &rooms(&[40]), omitted, &[], versions), []);
      }
      // An omitted warning spent on a cut cannot also explain the missing CodecID of another entry.
      needs.entries.insert(
        0,
        EntryChoice {
          bytes: 9,
          ..EntryChoice::default()
        },
      );
      assert_eq!(growths(&needs, &[], 1, &[], open), []);
      assert_eq!(growths(&needs, &rooms(&[9]), 1, &[], open), [(0, 0)]);
      assert_ne!(growths(&needs, &[], 1, &rooms(&[11, 12]), open), []);
    }
  }

  fn widened(count: usize) -> u64 {
    u64::try_from(count).unwrap()
  }
}
