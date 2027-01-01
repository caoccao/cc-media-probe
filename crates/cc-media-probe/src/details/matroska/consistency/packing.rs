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

//! Contiguous fields of one master (RFC 8794 sections 6 and 7.7,
//! RFC 9559 sections 5.1.2 and 5.1.4). Fixed positions divide the
//! payload into gaps. Each other field must occupy one gap in full.

use std::collections::HashSet;
use std::ops::Range;

use super::content::{element, number};
use super::entries::Noted;
use super::note_form::ancestry;
use crate::containers::matroska::schema::{ElementType, find};

#[derive(Clone, Copy, Debug)]
struct Anchor {
  position: u64,
  end: u64,
  note: Option<Noted>,
}

/// A note can belong to a nested field. Only a separate occurrence
/// of its outermost parent can follow a direct track child.
impl Anchor {
  fn parent(self) -> Option<(u32, bool, u64)> {
    let definition = find(self.note?.identifier)?.definition;
    let path = ancestry(definition)?;
    // A read decision on the master itself opens the same run as
    // the first descendant. A direct field closes either kind of run.
    let parent = path.first().copied().or_else(|| {
      (definition.element_type == ElementType::Master && definition.occurrence.most == Some(1)).then_some(definition)
    })?;
    let headers = path.iter().fold(0_u64, |total, row| {
      total.saturating_add(element(number(u64::from(row.identifier)), 0))
    });
    Some((parent.identifier, parent.occurrence.most == Some(1), headers))
  }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Fields {
  sizes: Vec<u64>,
  anchors: Vec<Anchor>,
}

impl Fields {
  pub(super) fn new(sizes: &[u64]) -> Self {
    Self {
      sizes: sizes.to_vec(),
      anchors: Vec::new(),
    }
  }

  /// Inferred elements have no stored field to remove, even if a
  /// retained element happens to have exactly the same length.
  pub(super) fn pin(&mut self, position: u64, bytes: u64, retained: bool, note: Option<&Noted>) -> Option<()> {
    if retained {
      let index = self.sizes.iter().position(|size| *size == bytes)?;
      self.sizes.swap_remove(index);
    }
    self.anchors.push(Anchor {
      position,
      end: position.checked_add(bytes)?,
      note: note.copied(),
    });
    Some(())
  }

  pub(super) fn unlocated(&mut self, bytes: u64) {
    self.sizes.push(bytes);
  }

  pub(super) fn prepare(&mut self) {
    self.anchors.sort_unstable_by_key(|anchor| anchor.position);
    self.sizes.sort_unstable_by(|left, right| right.cmp(left));
  }

  /// Return the space before, between and after the pinned occurrences.
  /// A singleton's payload is unavailable to other direct children.
  fn gaps(&self, mut start: u64, limit: u64) -> Option<Vec<Range<u64>>> {
    let mut gaps = Vec::new();
    let mut closed = HashSet::new();
    let mut previous = None;
    for &anchor in &self.anchors {
      let mut headers = anchor.note.map_or(0, |note| note.parents);
      let mut internal = false;
      let parent = anchor.parent();
      if let Some((identifier, singleton, minimum)) = parent {
        if previous == Some(identifier) {
          // Using any of this gap for a direct field would close
          // the parent. A repeatable parent can reopen only if its
          // headers still fit after that field.
          internal = singleton || anchor.position.saturating_sub(start) < minimum;
          if !internal {
            headers = headers.max(minimum);
          }
        } else {
          if singleton && !closed.insert(identifier) {
            return None;
          }
          headers = headers.max(minimum);
        }
      }
      previous = parent
        .map(|(identifier, _, _)| identifier)
        .or_else(|| anchor.note.map(|note| note.identifier));
      let end = anchor.position.checked_sub(headers)?;
      if end < start {
        return None;
      }
      if !internal {
        gaps.push(start..end);
      }
      start = anchor.end;
    }
    let last = self.anchors.last().and_then(|anchor| anchor.note);
    // An unfinished valid integer occupies the rest of the input.
    // After an impossible length the walk could have continued only
    // if it passed the entire minimum payload.
    let available = limit.checked_sub(start)?;
    let tail = match last {
      Some(note) if note.invalid.is_none() => 0,
      Some(note) => available.saturating_sub(note.unread),
      None => available,
    };
    gaps.push(limit.checked_sub(tail)?..limit);
    Some(gaps)
  }

  /// Each field that cannot fit between the first and last fixed
  /// positions extends the minimum payload on one side or the other.
  pub(super) fn payload(&self, first: u64, end: u64, damage: &[u64], work: &mut usize) -> Option<u64> {
    let total = self.sizes.iter().copied().try_fold(0_u64, u64::checked_add)?;
    if self.anchors.is_empty() {
      return Some(total);
    }
    let inside = spaces(self.gaps(first, end)?, damage);
    let extra = least(&self.sizes, inside, total, work)?;
    end.checked_sub(first)?.checked_add(extra)
  }

  /// Earliest possible end. When the final flag has an impossible
  /// length only its header must have been reached, unless another
  /// field follows it.
  pub(super) fn earliest(&self, start: u64, limit: u64, damage: &[u64], work: &mut usize) -> Option<u64> {
    let mut gaps = self.gaps(start, limit)?;
    let last = gaps.pop()?;
    let tail = self.outside(gaps, last, damage, work)?;
    let Some(anchor) = self.anchors.last() else {
      return start.checked_add(tail);
    };
    let skipped = anchor.note.filter(|_| tail > 0).map_or(0, |note| note.unread);
    anchor.end.checked_add(skipped)?.checked_add(tail)
  }

  /// Damage may also divide the outside gap. Find the nearest piece
  /// through which all the fields fit, then minimize its occupied part.
  /// A damage warning alone says nothing about which master contains it.
  fn outside(&self, gaps: Vec<Range<u64>>, edge: Range<u64>, damage: &[u64], work: &mut usize) -> Option<u64> {
    if self.sizes.is_empty() {
      return Some(0);
    }
    let inside = spaces(gaps, damage);
    if damage.is_empty() {
      return least(&self.sizes, inside, edge.end.checked_sub(edge.start)?, work);
    }
    let mut pieces = spaces([edge], damage);
    if pieces.len() == 1 {
      return least(&self.sizes, inside, pieces.pop()?, work);
    }
    let mut low = 0;
    let mut high = pieces.len();
    let mut best = None;
    while low < high {
      let middle = low.midpoint(high);
      let mut earlier = inside.clone();
      let prefix = pieces.get(..middle)?;
      earlier.extend_from_slice(prefix);
      if let Some(used) = least(&self.sizes, earlier, *pieces.get(middle)?, work) {
        let start = prefix
          .iter()
          .try_fold(0_u64, |total, size| total.checked_add(*size)?.checked_add(1))?;
        best = Some(start.checked_add(used)?);
        high = middle;
      } else {
        low = middle.checked_add(1)?;
      }
    }
    best
  }
}

/// Exclude damaged bytes and the minimum extents of other warnings.
/// Repeated diagnostics at a master still give just one boundary.
fn spaces(gaps: impl IntoIterator<Item = Range<u64>>, damage: &[u64]) -> Vec<u64> {
  let mut sizes = Vec::new();
  for gap in gaps {
    let first = damage.partition_point(|place| *place < gap.start);
    let mut start = gap.start;
    for &place in damage
      .get(first..)
      .unwrap_or_default()
      .iter()
      .take_while(|place| **place < gap.end)
    {
      if place >= start {
        sizes.push(place.saturating_sub(start));
        start = place.saturating_add(1);
      }
    }
    sizes.push(gap.end.saturating_sub(start));
  }
  sizes
}

/// Try the largest fields first. Minimize the bytes left in the
/// outside gap, stopping as soon as the aggregate lower bound is met.
/// The explicit stack shares the warning assignment's work allowance.
/// If it runs out, only the independent lower bound is established.
fn least(sizes: &[u64], mut gaps: Vec<u64>, outside: u64, work: &mut usize) -> Option<u64> {
  let total = sizes.iter().copied().try_fold(0_u64, u64::checked_add)?;
  let inside = gaps.iter().copied().fold(0_u64, u64::saturating_add);
  let lower = total.saturating_sub(inside);
  let largest = gaps.iter().copied().max().unwrap_or_default();
  if lower > outside || sizes.first().is_some_and(|size| *size > outside.max(largest)) {
    return None;
  }
  if largest >= total || gaps.is_empty() || total == 0 {
    return Some(lower);
  }
  gaps.retain(|gap| *gap > 0);
  gaps.push(outside);
  let mut best = None;
  let mut chosen = Vec::new();
  let mut next = 0_usize;
  loop {
    let Some(left) = work.checked_sub(1) else {
      return Some(lower);
    };
    *work = left;
    let used = outside.checked_sub(*gaps.last()?)?;
    if best.is_none_or(|bound| used < bound) {
      if let Some(&size) = sizes.get(chosen.len()) {
        if let Some(room) = gaps.get_mut(next) {
          let index = next;
          next = next.checked_add(1)?;
          if let Some(left) = room.checked_sub(size) {
            *room = left;
            chosen.push(index);
            next = 0;
          }
          continue;
        }
      } else {
        if used == lower {
          return Some(used);
        }
        best = Some(used);
      }
    }
    let Some(index) = chosen.pop() else {
      return best;
    };
    let room = gaps.get_mut(index)?;
    *room = room.checked_add(*sizes.get(chosen.len())?)?;
    next = index.checked_add(1)?;
  }
}

#[cfg(test)]
mod tests {
  use super::{Fields, least};

  #[test]
  fn damage_divides_the_outside_gap_without_pinning_the_master() {
    let fields = Fields::new(&[5, 3]);
    // The two six-byte gaps each hold one field. The smaller field
    // needs three bytes in the further gap.
    for damage in [&[6][..], &[6, 6]] {
      assert_eq!(fields.earliest(0, 13, damage, &mut 100), Some(10));
    }
    assert_eq!(fields.earliest(0, 13, &[4, 8], &mut 100), None);
  }

  #[test]
  fn compare_every_three_field_assignment_to_the_two_gaps_and_the_tail() {
    for sizes in [[8, 4, 3], [4, 4, 4], [12, 11, 3], [3, 2, 2]] {
      for left in [0, 3, 7, 9, 13, 16] {
        for right in [0, 4, 7, 9, 12] {
          for tail in [0, 2, 5, 8, 11, 14, 30] {
            let expected = (0..27)
              .filter_map(|mut selection| {
                let mut filled = [0; 3];
                for bytes in sizes {
                  filled[selection % 3] += bytes;
                  selection /= 3;
                }
                (filled[0] <= left && filled[1] <= right && filled[2] <= tail).then_some(filled[2])
              })
              .min();
            let found = least(&sizes, vec![left, right], tail, &mut 300);
            assert_eq!(found, expected, "{sizes:?} {left} {right} {tail}");
            if let Some(required) = expected {
              assert!(least(&sizes, vec![left, right], tail, &mut 1).is_some_and(|minimum| minimum <= required));
            }
          }
        }
      }
    }
  }
}
