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

//! ITU-T H.264, section 7.4.1: the emulation prevention bytes that the rest of an SEI message's payload takes in its
//! NAL unit, which a sample's unit, whose stated length is known, must hold. An `emulation_prevention_three_byte` comes
//! before each byte of 0x00 to 0x03 that follows two zero bytes, so that the bits that the payload's syntax fixes, the
//! leading zero bits of a first field still to read, the bit of 1 after them, the bits of its suffix that the value
//! judged fixes and the alignment bits, may call for such bytes, or leave no room for one, whatever the free bits
//! between them (the reviews of revisions 230 and 233 of plan Phase 4, task 8). Each byte is told apart by the values
//! that it may take, 0, 0x01 to 0x03 or above, and the bytes are followed from the zero bytes just read; a run of free
//! bytes, which may take any value, leaves the fewest unchanged after its first byte and allows one more emulation
//! prevention byte from its third, so that three of them stand for any longer run.

use super::constants::ZERO_RUNS;
use crate::codecs::video::parameter_sets::constants::{ESCAPED_ZERO_BITS, PREFIX_ZEROS};
use crate::details::parameter_sets::constants::BYTE_BITS;

/// The first bits of the suffix of a first field still to read, after the bit of 1 that ends its leading zero bits,
/// that the value judged fixes (section 9.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Pattern {
  /// The bits fixed.
  pub(super) count: u64,
  /// Their value, the first bit the highest.
  pub(super) value: u64,
}

/// The bits of the rest of a message's payload that its syntax fixes, from the next byte that the scan reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Layout {
  /// The bytes of the payload still to read.
  pub(super) bytes: u64,
  /// The zero bits that start them: the six that an emulation prevention byte forces on the next byte and the leading
  /// zero bits of a first field still to read.
  pub(super) zeros: u64,
  /// Whether the bit of 1 that ends a first field's leading zero bits follows them.
  pub(super) one: bool,
  /// The bits of the first field's suffix after them that the value judged fixes.
  pub(super) suffix: Pattern,
  /// The alignment bits that end the payload where its syntax fixes them, a bit of 1 and zero bits after it; none
  /// otherwise.
  pub(super) alignment: u64,
}

/// The values that a byte may take, which decide whether an emulation prevention byte comes before it.
#[derive(Clone, Copy)]
struct Values {
  /// 0x00.
  zero: bool,
  /// 0x01 to 0x03.
  low: bool,
  /// Above 0x03.
  high: bool,
}

/// What a bit of the payload is, as its syntax fixes it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bit {
  /// A bit of 0.
  Zero,
  /// A bit of 1.
  One,
  /// A bit of either value.
  Free,
}

impl Layout {
  /// What the bit at `place` of the rest of the payload is.
  fn bit(self, place: u64) -> Bit {
    let total = self.bytes.saturating_mul(u64::from(BYTE_BITS));
    let alignment = total.checked_sub(self.alignment).filter(|_| self.alignment > 0);
    // The suffix's fixed bits after the leading zero bits and the bit of 1, the first the highest.
    let suffix = place
      .checked_sub(self.zeros.saturating_add(u64::from(self.one)))
      .and_then(|offset| self.suffix.count.checked_sub(offset)?.checked_sub(1))
      .map(|shift| self.suffix.value.wrapping_shr(u32::try_from(shift).unwrap_or(u32::MAX)) & 1 == 1);
    if place < self.zeros || suffix == Some(false) {
      Bit::Zero
    } else if (self.one && place == self.zeros) || alignment == Some(place) || suffix == Some(true) {
      Bit::One
    } else if alignment.is_some_and(|start| place > start) {
      Bit::Zero
    } else {
      Bit::Free
    }
  }

  /// The values that the byte at `index` of the rest of the payload may take: 0 where it holds no bit of 1, 0x01 to
  /// 0x03 where its six first bits may be zeros and a last one may be 1, and above where a first one may be 1.
  fn values(self, index: u64) -> Values {
    let start = index.saturating_mul(u64::from(BYTE_BITS));
    let bits = (0..u64::from(BYTE_BITS)).map(|offset| self.bit(start.saturating_add(offset)));
    let first = u64::from(ESCAPED_ZERO_BITS);
    let (mut high, mut fixed_high, mut low, mut one) = (false, false, false, false);
    for (offset, bit) in (0..).zip(bits) {
      let settable = bit != Bit::Zero;
      one |= bit == Bit::One;
      if offset < first {
        high |= settable;
        fixed_high |= bit == Bit::One;
      } else {
        low |= settable;
      }
    }
    Values {
      zero: !one,
      low: !fixed_high && low,
      high,
    }
  }

  /// The indices of the bytes that the rest of the payload's emulation prevention bytes depend on: those of the fixed
  /// bits at its start, three of the free bytes after them at most, and the last byte where its alignment bits are
  /// fixed.
  fn indices(self) -> impl Iterator<Item = u64> {
    let fixed = self
      .zeros
      .saturating_add(u64::from(self.one))
      .saturating_add(self.suffix.count);
    let front = fixed.div_ceil(u64::from(BYTE_BITS)).min(self.bytes);
    let back = if self.alignment > 0 {
      self.bytes.saturating_sub(1).max(front)
    } else {
      self.bytes
    };
    // Two zero bytes and the byte after them.
    let free = back
      .saturating_sub(front)
      .min(u64::from(PREFIX_ZEROS).saturating_add(1));
    (0..front)
      .chain(front..front.saturating_add(free))
      .chain(back..self.bytes)
  }
}

/// The emulation prevention bytes that the rest of a payload of `layout` may take after `run` zero bytes, or right
/// after such a byte where `escaped` says so, whose next byte is 0x00 to 0x03: the fewest, and whether one more can
/// come.
pub(super) fn escaping(layout: Layout, run: u8, escaped: bool) -> (u64, bool) {
  // The fewest and the most emulation prevention bytes so far, for each run of zero bytes that ends them.
  let mut states: [Option<(u64, u64)>; ZERO_RUNS] = [None; ZERO_RUNS];
  let start = if escaped { 0 } else { run.min(PREFIX_ZEROS) };
  if let Some(state) = states.get_mut(usize::from(start)) {
    *state = Some((0, 0));
  }
  for (place, index) in (0_u64..).zip(layout.indices()) {
    let mut values = layout.values(index);
    // An emulation_prevention_three_byte comes before 0x00 to 0x03 alone.
    values.high &= !(escaped && place == 0);
    let mut next: [Option<(u64, u64)>; ZERO_RUNS] = [None; ZERO_RUNS];
    for (zeros, state) in (0_u8..).zip(states) {
      let Some((fewest, most)) = state else {
        continue;
      };
      // After two zero bytes, an emulation prevention byte comes before 0x00 to 0x03, and a zero byte after it starts
      // another run.
      let escape = u64::from(zeros >= PREFIX_ZEROS);
      let zero = if escape > 0 { 1 } else { zeros.saturating_add(1) };
      let steps = [
        (values.zero, zero, escape),
        (values.low, 0, escape),
        (values.high, 0, 0),
      ];
      for (possible, after, added) in steps {
        let target = next.get_mut(usize::from(after)).filter(|_| possible);
        if let Some(target) = target {
          let (fewer, more) = (fewest.saturating_add(added), most.saturating_add(added));
          *target = Some(target.map_or((fewer, more), |(low, high)| (low.min(fewer), high.max(more))));
        }
      }
    }
    states = next;
  }
  let ends = states.into_iter().flatten();
  let fewest = ends.clone().map(|(fewest, _)| fewest).min().unwrap_or(u64::MAX);
  let most = ends.map(|(_, most)| most).max().unwrap_or_default();
  (fewest, most > fewest)
}
