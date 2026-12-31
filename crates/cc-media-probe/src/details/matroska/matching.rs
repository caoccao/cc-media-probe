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

//! Matching warning offsets to distinct elements in the first segment (JSON guide section 8).
//! The EBML header and the bounds for large inventories use the ordered matches below.

use std::collections::{BTreeMap, VecDeque};

use super::entries::Required;
use super::rooms::Room;
use crate::utilities::widen;

/// Gives each of `needs` the smallest of `rooms` that holds it by its `size`, both in their order. Says how many have
/// none, which are as few as any other choice leaves, and which rooms are left, the largest that any other one leaves.
pub(super) fn settle(needs: &[u64], rooms: &[Room], size: impl Fn(&Room) -> u64) -> (u64, Vec<Room>) {
  let mut open = needs.iter().peekable();
  let is_left = |room: &&Room| open.next_if(|bytes| **bytes <= size(room)).is_none();
  let left = rooms.iter().filter(is_left).copied().collect();
  (widen(open.count()), left)
}

/// Match the smallest rooms first. Among flags that fit, prefer the latest track that can
/// precede this offset. Any earlier track it displaces fits wherever that later one did.
/// This also leaves the largest possible rooms for the missing numeric identities.
pub(super) fn placed(needs: &[Required], rooms: &[Room]) -> (u64, Vec<Room>) {
  let mut waiting = BTreeMap::<u64, usize>::new();
  let mut needs_by_size = needs.iter().peekable();
  let mut open = widen(needs.len());
  let mut left = Vec::new();
  for room in rooms {
    while let Some(need) = needs_by_size.next_if(|need| need.bytes <= room.read) {
      let count = waiting.entry(need.before).or_default();
      *count = count.saturating_add(1);
    }
    if let Some((&before, count)) = waiting.range_mut(..=room.before).next_back() {
      *count = count.saturating_sub(1);
      if *count == 0 {
        waiting.remove(&before);
      }
      open = open.saturating_sub(1);
    } else {
      left.push(*room);
    }
  }
  (open, left)
}

/// Both ways to give `needs`, whose elements were read, their rooms as `settle` does. Where the last of the elements was
/// not read to its end, its room can be too short for one that was and still hold a number without a value, so that one is
/// left for such a number in the second way.
pub(super) fn settle_read(needs: &[Required], rooms: &[Room]) -> Vec<(u64, Vec<Room>)> {
  let mut ways = vec![placed(needs, rooms)];
  let (unread, others): (Vec<Room>, Vec<Room>) = rooms.iter().partition(|room| room.read < room.whole);
  if !unread.is_empty() {
    let (open, left) = placed(needs, &others);
    ways.push((open, [left, unread].concat()));
  }
  ways
}

/// Codes at one element. A pair has a single offset and earns two diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Code {
  /// Index in the ordered list of version notes, independent of omissions.
  Noted(usize),
  /// An invalid value too early to belong to a track.
  Early,
  Both,
  Version,
  Value,
  Text,
  Master,
}

impl Code {
  pub(super) fn count(self) -> u64 {
    1_u64.saturating_add(u64::from(self == Self::Both))
  }
}

/// One element and the space it must leave for the rest of the inventory.
#[derive(Clone, Copy, Debug)]
pub(super) struct Demand {
  /// Minimum start of the owning entry, or none for an Info field.
  pub(super) entry: Option<u64>,
  pub(super) code: Code,
  pub(super) retained: bool,
  pub(super) bytes: u64,
  pub(super) read: u64,
  pub(super) before: u64,
  pub(super) after: u64,
  pub(super) following_read: u64,
}

/// A room and how many bytes remain from its start to the end of the input.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
  pub(super) code: Code,
  pub(super) room: Room,
  pub(super) left: u64,
  pub(super) reached: u64,
}

impl Place {
  pub(super) fn fits(self, need: Demand) -> bool {
    let compatible = self.code == need.code
      || (self.code == Code::Early && need.entry.is_none() && need.code == Code::Value)
      || (need.code == Code::Both && matches!(self.code, Code::Value | Code::Version));
    compatible
      && self.room.read >= need.read
      && self.room.whole >= need.bytes
      && self.room.before >= need.before
      && self.left.checked_sub(need.bytes).is_some_and(|left| left >= need.after)
      && (need.after == 0
        || self
          .reached
          .checked_sub(need.bytes)
          .is_some_and(|left| left >= need.following_read))
  }
}

/// Each element holds at most one place. Try the paired places first, then versions, then
/// values. Each accepted place can move to another element but stays in use. An augmenting
/// path therefore maximizes the number of paired places, then the total number of places,
/// and gives the fewest surplus versions among equal matches.
#[derive(Debug)]
pub(super) struct Matching<'needs> {
  needs: &'needs [Demand],
  assigned: Vec<Option<Place>>,
}

impl<'needs> Matching<'needs> {
  pub(super) fn new(needs: &'needs [Demand]) -> Self {
    Self {
      needs,
      assigned: vec![None; needs.len()],
    }
  }

  /// Try to place this warning, reassigning earlier ones as needed. Search iteratively,
  /// charging the search budget for each pass over the elements, including initialization.
  pub(super) fn insert(&mut self, place: Place, work: &mut usize) -> Result<bool, ()> {
    let count = self.needs.len();
    if count == 0 {
      return Ok(false);
    }
    *work = work.checked_sub(count).ok_or(())?;
    let mut previous = vec![None; count];
    let mut queue = VecDeque::from([(None, place)]);
    while let Some((from, next)) = queue.pop_front() {
      *work = work.checked_sub(count).ok_or(())?;
      for (index, need) in self.needs.iter().enumerate() {
        let step = previous.get_mut(index).ok_or(())?;
        if step.is_some() || !next.fits(*need) {
          continue;
        }
        *step = Some((from, next));
        if let Some(other) = self.assigned.get(index).copied().flatten() {
          queue.push_back((Some(index), other));
          continue;
        }
        let mut current = Some(index);
        while let Some(index) = current {
          let (parent, room) = previous.get_mut(index).and_then(Option::take).ok_or(())?;
          *self.assigned.get_mut(index).ok_or(())? = Some(room);
          current = parent;
        }
        return Ok(true);
      }
    }
    Ok(false)
  }
}

#[cfg(test)]
mod tests {
  use super::{Code, Demand, Matching, Place, Room};

  /// Compare the iterative assignment with every permutation of three places,
  /// including both possible single warnings of a pair.
  #[test]
  fn competing_offsets_give_the_most_diagnostics() {
    fn codes(case: usize) -> [Code; 3] {
      [case % 3, case / 3 % 3, case / 9].map(|index| [Code::Both, Code::Version, Code::Value][index])
    }
    for elements in 0..27 {
      let [first, second, third] = codes(elements);
      let need = |code, bytes, before, after| Demand {
        entry: None,
        retained: true,
        code,
        bytes,
        read: bytes,
        before,
        after,
        following_read: after,
      };
      let demands = [need(first, 4, 0, 0), need(second, 5, 0, 8), need(third, 4, 5, 0)];
      for warnings in 0..27 {
        let [first, second, third] = codes(warnings);
        let place = |code, before, read| Place {
          code,
          room: Room {
            before,
            read,
            whole: read,
          },
          left: 16 - before,
          reached: 16 - before,
        };
        let mut places = [place(first, 0, 5), place(second, 5, 7), place(third, 12, 4)];
        places.sort_by_key(|place| (place.code != Code::Both, place.code != Code::Version));
        let mut matching = Matching::new(&demands);
        let mut work = 512;
        let mut score = 0;
        for place in places {
          if matching.insert(place, &mut work).unwrap() {
            score += place.code.count();
          }
        }
        let best = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]]
          .into_iter()
          .map(|order| {
            places
              .iter()
              .zip(order)
              .filter(|(place, index)| place.fits(demands[*index]))
              .map(|(place, _)| place.code.count())
              .sum::<u64>()
          })
          .max()
          .unwrap();
        assert_eq!(score, best, "{demands:?} {places:?}");
        assert_eq!(matching.insert(places[0], &mut 0), Err(()));
      }
    }
  }
}
