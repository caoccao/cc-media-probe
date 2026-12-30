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
//! first segment, and which of the warnings that are kept can be of it (JSON guide section 8). Each warning stands at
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
use std::collections::HashMap;

use super::constants::{
  BEYOND_A_NUMBER, FOUR_OCTETS, LEAST_ELEMENT, LEAST_UNDECODED_TEXT, MASTERS_BESIDE_ENTRIES, MOST_ENTRIES, NUMBERS,
  ONE_OCTET, THREE_OCTETS, TWO_OCTETS,
};
use super::content::{element, entry, fields, text};
use super::rooms::{Room, Rooms};
use super::{LinkedSegment, MatroskaDetails, MatroskaTrackDetails};
use crate::model::UndecodedText;
use crate::utilities::widen;

/// An entry that lacks identities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Unidentified {
  /// The fewest bytes of the entry.
  bytes: u64,
  /// How many of those that are numbers it lacks, or none where values cannot tell of all.
  numbers: u64,
  /// How many of these are a `TrackUID`.
  unique: u64,
  /// The bytes that the entry has more with them, each stored with a length that no number has.
  growth: u64,
}

/// The entries that the probe read whole and that lack an identity which nothing but damage explains.
#[derive(Clone, Debug, Default)]
pub(super) struct Entries(Vec<Unidentified>);

impl Entries {
  /// Takes an entry without its `CodecID`.
  pub(super) fn lack_a_codec(&mut self, track: &MatroskaTrackDetails) {
    self.0.push(Unidentified {
      bytes: entry(track),
      ..Unidentified::default()
    });
  }

  /// Takes one that lacks another identity.
  pub(super) fn lack_another(&mut self, track: &MatroskaTrackDetails) {
    let unique = u64::from(track.track_unique_identifier.is_none());
    let others = [track.track_number.is_none(), track.track_type.is_none()];
    let others = widen(others.into_iter().filter(|is_missing| *is_missing).count());
    let lost = [(unique, TWO_OCTETS), (others, ONE_OCTET)];
    let lost = sum(lost.map(|(count, octets)| count.saturating_mul(element(octets, BEYOND_A_NUMBER))));
    let bytes = entry(track);
    self.0.push(Unidentified {
      bytes,
      numbers: unique.saturating_add(others),
      unique,
      growth: element(ONE_OCTET, fields(track).saturating_add(lost)).saturating_sub(bytes),
    });
  }
}

/// What needs a warning in the first segment, each by the fewest bytes of its element, the shortest first, and what the
/// details take there.
#[derive(Debug, Default)]
pub(super) struct Needs {
  texts: Vec<u64>,
  values: Vec<u64>,
  /// The longest first.
  entries: Vec<Unidentified>,
  /// How many elements can lack one of theirs and have their bytes in the details.
  masters: u64,
  /// The bytes of the `Info`.
  information: u64,
  /// Those of the entries, where the `Tracks` was met.
  tracks: Option<u64>,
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

/// Gives each of `needs` the smallest of `rooms` that holds it by its `size`, both in their order. Says how many have
/// none, which are as few as any other choice leaves, and which rooms are left, the largest that any other one leaves.
pub(super) fn settle(needs: &[u64], rooms: &[Room], size: impl Fn(&Room) -> u64) -> (u64, Vec<Room>) {
  let mut open = needs.iter().peekable();
  let is_left = |room: &&Room| open.next_if(|bytes| **bytes <= size(room)).is_none();
  let left = rooms.iter().filter(is_left).copied().collect();
  (widen(open.count()), left)
}

/// Both ways to give `needs`, whose elements were read, their rooms as `settle` does. Where the last of the elements was
/// not read to its end, its room can be too short for one that was and still hold a number without a value, so that one is
/// left for such a number in the second way.
pub(super) fn settle_read(needs: &[u64], rooms: &[Room]) -> Vec<(u64, Vec<Room>)> {
  let read = |room: &Room| room.read;
  let mut ways = vec![settle(needs, rooms, read)];
  let (unread, others): (Vec<Room>, Vec<Room>) = rooms.iter().partition(|room| room.read < room.whole);
  if !unread.is_empty() {
    let (open, left) = settle(needs, &others, read);
    ways.push((open, [left, unread].concat()));
  }
  ways
}

/// How many of `rooms` have so many bytes, by their `size`.
fn holding(rooms: &[Room], bytes: u64, size: impl Fn(&Room) -> u64) -> u64 {
  widen(rooms.iter().filter(|room| size(room) >= bytes).count())
}

impl Needs {
  /// The bytes that the entries have more by the values that tell of what they lack, and how many values those are: the
  /// fewest bytes with each number of them, where the warnings of `masters` and `spare` omitted ones tell of the other
  /// entries, and nothing where that never suffices. Each entry has one of these for all that it lacks, or one of
  /// `values` for each.
  ///
  /// So many of the longest entries can have a warning of `masters` or an omitted one as there are of these with that
  /// room, whichever entries they are. Hence the entries are taken in their order, with how many have one of these and how
  /// many values, and values of a `TrackUID`, tell of the others.
  fn growths(&self, masters: &[Room], spare: u64, values: &[Room]) -> Vec<(u64, u64)> {
    let [numbers, unique] =
      [ONE_OCTET, TWO_OCTETS].map(|octets| holding(values, element(octets, BEYOND_A_NUMBER), |room| room.whole));
    if self.entries.len() > MOST_ENTRIES {
      return self.least_growth(masters, spare, numbers, unique).into_iter().collect();
    }
    let mut states = HashMap::from([((0_u64, 0_u64, 0_u64), 0_u64)]);
    for entry in &self.entries {
      let most = holding(masters, entry.bytes, |room| room.read).saturating_add(spare);
      let mut next = HashMap::new();
      for ((warned, told, of_them), growth) in states {
        let by_one = ((warned.saturating_add(1), told, of_them), growth);
        let (told, of_them) = (told.saturating_add(entry.numbers), of_them.saturating_add(entry.unique));
        let by_values = ((warned, told, of_them), growth.saturating_add(entry.growth));
        let can_be = [warned < most, entry.numbers > 0 && told <= numbers && of_them <= unique];
        for ((state, growth), _) in [by_one, by_values]
          .into_iter()
          .zip(can_be)
          .filter(|(_, can_be)| *can_be)
        {
          let least = next.entry(state).or_insert(growth);
          *least = growth.min(*least);
        }
      }
      states = next;
    }
    let growths = states.into_iter().map(|((_, told, _), growth)| (growth, told));
    growths.collect()
  }

  /// The least of these where the entries are too many to look at each choice, beside so many values with room for a number
  /// and for a `TrackUID`, or nothing where they do not suffice. It holds whatever the choice is: no value tells of a
  /// missing `CodecID`, and as few numbers have a value of their own as any choice leaves, those of a `TrackUID` too.
  /// What it leaves open is whether one choice gives both (the review of plan revision 323, which read an `invalid_value`
  /// for each of 11 missing `CodecID`s).
  ///
  /// A warning of an entry is the better used the more numbers the entry lacks. So the numbers without one are counted by
  /// the entries that lack so many or more of them and have none.
  fn least_growth(&self, masters: &[Room], spare: u64, numbers: u64, unique: u64) -> Option<(u64, u64)> {
    let open = |lacks: &dyn Fn(&Unidentified) -> bool| {
      let own = self.entries.iter().rev();
      let lacking = own.filter(|entry| entry.numbers == 0 || lacks(entry));
      let sizes: Vec<u64> = lacking.map(|entry| entry.bytes).collect();
      settle(&sizes, masters, |room| room.read).0.saturating_sub(spare)
    };
    let told = sum((1..=widen(NUMBERS)).map(|least| open(&|entry| entry.numbers >= least)));
    let suffice = open(&|_| false) == 0 && open(&|entry| entry.unique > 0) <= unique && told <= numbers;
    suffice.then(|| (told.saturating_mul(element(ONE_OCTET, BEYOND_A_NUMBER)), told))
  }

  /// Every number of bytes that an element with a warning can need, each once.
  pub(super) fn sizes(&self) -> Vec<u64> {
    let entries = self.entries.iter().map(|entry| entry.bytes);
    let own = [&self.texts[..], &self.values].concat();
    let numbers = [ONE_OCTET, TWO_OCTETS].map(|octets| element(octets, BEYOND_A_NUMBER));
    let least = [LEAST_ELEMENT, LEAST_UNDECODED_TEXT];
    let mut sizes: Vec<u64> = own.into_iter().chain(entries).chain(numbers).chain(least).collect();
    sizes.sort_unstable();
    sizes.dedup();
    sizes
  }

  /// What it takes to look at each choice for the entries.
  pub(super) fn work(&self) -> usize {
    let entries = u32::try_from(self.entries.len().min(MOST_ENTRIES)).unwrap_or_default();
    1_usize.checked_shl(entries).unwrap_or(usize::MAX)
  }

  /// What the segment holds beside these warnings, or nothing where they do not suffice with so many `omitted` ones.
  pub(super) fn met_by(&self, rooms: &Rooms, omitted: u64) -> Option<Held> {
    let ways = settle_read(&self.values, &rooms.values).into_iter();
    let held = ways.filter_map(|(open, values)| self.beside(rooms, omitted.checked_sub(open)?, &values));
    held.min_by_key(|held| held.whole)
  }

  /// That beside the `values` of nothing that the details have.
  fn beside(&self, rooms: &Rooms, omitted: u64, values: &[Room]) -> Option<Held> {
    let (undecoded, texts) = settle(&self.texts, &rooms.texts, |room| room.read);
    let spare = omitted.checked_sub(undecoded)?;
    let growths = self.growths(&rooms.entries, spare, values);
    let masters = widen(rooms.entries.len()).saturating_sub(self.masters);
    let texts = widen(texts.len()).saturating_mul(LEAST_UNDECODED_TEXT);
    let held = |growth: u64, told: u64| {
      let others = masters.saturating_add(widen(values.len()).saturating_sub(told));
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
    let whole = growths.into_iter().map(|(growth, told)| held(growth, told)).min()?;
    Some(Held {
      whole: if rooms.is_exact { whole } else { held(0, 0) },
      read: held(0, 0),
    })
  }
}

impl MatroskaDetails {
  /// The bytes of each text that the details keep undecoded.
  fn undecoded_texts(&self) -> impl Iterator<Item = u64> {
    let of = |octets: u64, own: Option<&UndecodedText>| own.map(|own| text(octets, None, Some(own)));
    let links = [self.previous_segment(), self.next_segment()].into_iter().flatten();
    let of_the_segment = [
      of(TWO_OCTETS, self.undecoded_title()),
      of(TWO_OCTETS, self.undecoded_muxing_application()),
      of(TWO_OCTETS, self.undecoded_writing_application()),
    ];
    let of_the_links = links.map(LinkedSegment::undecoded_filename);
    let of_the_tracks = self.tracks().iter().map(MatroskaTrackDetails::undecoded_codec_name);
    let of_three_octets = of_the_links.chain(of_the_tracks).map(move |own| of(THREE_OCTETS, own));
    of_the_segment.into_iter().chain(of_three_octets).flatten()
  }

  /// What the details of an error need a warning for, or those of a report with these `entries` of its tracks.
  pub(super) fn needs(&self, entries: Option<Entries>) -> Needs {
    let (mut texts, mut values): (Vec<u64>, Vec<u64>) =
      (self.undecoded_texts().collect(), self.forbidden_values().collect());
    texts.sort_unstable();
    values.sort_unstable();
    let tracks = entries.as_ref().map(|_| sum(self.tracks().iter().map(entry)));
    let Entries(mut entries) = entries.unwrap_or_default();
    entries.sort_unstable_by_key(|own| Reverse(own.bytes));
    Needs {
      texts,
      values,
      entries,
      masters: widen(self.tracks().len()).saturating_add(MASTERS_BESIDE_ENTRIES),
      information: self.information(),
      tracks,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::cmp::Reverse;

  use super::{Needs, Room, Unidentified, settle};

  fn rooms(all: &[u64]) -> Vec<Room> {
    let mut all: Vec<u64> = all.to_vec();
    all.sort_unstable();
    all
      .into_iter()
      .map(|bytes| Room {
        read: bytes,
        whole: bytes,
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
  fn searched(entries: &[Unidentified], masters: &[Room], spare: u64, values: &[Room]) -> Vec<(u64, u64)> {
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
        (0..own.numbers).map(move |index| if index < own.unique { 12 } else { 11 })
      });
      if fewest(&sizes, masters) as u64 <= spare && fewest(&numbers.collect::<Vec<_>>(), values) == 0 {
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
    let kinds = kinds.map(|(bytes, numbers, unique, growth)| Unidentified {
      bytes,
      numbers,
      unique,
      growth,
    });
    let mut found = [0, 0];
    for chosen in 0..6_usize.pow(3) {
      let mut entries: Vec<Unidentified> = [chosen % 6, chosen / 6 % 6, chosen / 36].map(|own| kinds[own]).to_vec();
      entries.sort_unstable_by_key(|own| Reverse(own.bytes));
      let needs = Needs {
        entries: entries.clone(),
        ..Needs::default()
      };
      for masters in [&[][..], &[9], &[14, 25], &[9, 14, 30]] {
        for values in [&[][..], &[11], &[12, 12], &[10, 11, 12], &[11, 11, 12, 40]] {
          let (masters, values) = (rooms(masters), rooms(values));
          for spare in 0..2 {
            let own = least(needs.growths(&masters, spare, &values));
            let expected = searched(&entries, &masters, spare, &values);
            assert_eq!(own, expected, "{entries:?} {masters:?} {spare} {values:?}");
            // What is asked of too many entries is what every choice has.
            let [numbers, unique] = [11, 12].map(|bytes| super::holding(&values, bytes, |room| room.whole));
            let bound = needs.least_growth(&masters, spare, numbers, unique);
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
    let entry = Unidentified {
      bytes: 9,
      numbers: 1,
      unique: 1,
      growth: 12,
    };
    let needs = Needs {
      entries: vec![entry; super::MOST_ENTRIES + 1],
      ..Needs::default()
    };
    let all = widened(needs.entries.len());
    assert_eq!(needs.growths(&[], all, &[]), [(0, 0)]);
    assert_eq!(needs.growths(&[], all - 1, &rooms(&[12])), [(11, 1)]);
    assert_eq!(needs.growths(&[], all - 1, &[]), []);
    assert_eq!(needs.growths(&rooms(&[8]), all - 1, &[]), []);
    assert_eq!(needs.growths(&rooms(&[9]), all - 1, &[]), [(0, 0)]);
  }

  /// Many entries have a warning for each number that they lack too, and no value tells of a missing `CodecID`.
  #[test]
  fn many_entries_need_a_warning_of_each_kind() {
    let own = |bytes, numbers, unique| Unidentified {
      bytes,
      numbers,
      unique,
      growth: 11 * numbers + unique,
    };
    let of = |own: &[Unidentified]| {
      let mut entries = own.repeat(6);
      entries.sort_unstable_by_key(|own| Reverse(own.bytes));
      Needs {
        entries,
        ..Needs::default()
      }
    };
    let many = |bytes: u64, count: usize| rooms(&vec![bytes; count]);
    let codecs = of(&[own(9, 0, 0); 2]);
    assert_eq!(codecs.growths(&[], 0, &many(40, 40)), []);
    assert_eq!(codecs.growths(&many(9, 11), 0, &many(40, 40)), []);
    assert_eq!(codecs.growths(&many(9, 11), 1, &[]), [(0, 0)]);
    let numbers = of(&[own(12, 2, 0), own(9, 1, 1)]);
    assert_eq!(numbers.growths(&[], 0, &many(12, 17)), []);
    assert_eq!(numbers.growths(&[], 0, &many(12, 18)), [(198, 18)]);
    // A `TrackUID` takes a byte more than the others.
    assert_eq!(numbers.growths(&[], 0, &many(11, 18)), []);
    // A warning of an entry tells of both of its numbers, where the entry fits.
    assert_eq!(numbers.growths(&many(12, 6), 0, &many(12, 6)), [(66, 6)]);
    assert_eq!(numbers.growths(&many(9, 6), 0, &many(12, 11)), []);
    assert_eq!(numbers.growths(&many(9, 6), 0, &many(12, 12)), [(132, 12)]);
    // One of them has no `CodecID`, which takes the warning.
    let both = of(&[own(9, 0, 0), own(9, 3, 1)]);
    assert_eq!(both.growths(&many(9, 6), 0, &many(12, 17)), []);
    assert_eq!(both.growths(&many(9, 6), 0, &many(12, 18)), [(198, 18)]);
    assert_eq!(both.growths(&many(9, 5), 0, &many(12, 40)), []);
  }

  fn widened(count: usize) -> u64 {
    u64::try_from(count).unwrap()
  }
}
