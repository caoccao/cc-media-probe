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

//! The variants of a fixture's bytes at the places that the harness sweeps.

use std::fmt;
use std::iter;
use std::mem;
use std::ops::Deref;

use super::constants::{AT, BITS_PER_BYTE, BYTE_VALUES, CUT_AT, FLIP_OF_BIT, VALUE};

/// One variant of a fixture's bytes: cut short, or with one byte mutated.
///
/// ```
/// use cc_media_probe_testkit::sweep::Variant;
///
/// let mut bytes = [0x10, 0x20, 0x30];
/// assert_eq!(*Variant::Cut { at: 1 }.apply(&mut bytes), [0x10]);
/// assert_eq!(*Variant::BitFlip { at: 2, bit: 0 }.apply(&mut bytes), [0x10, 0x20, 0x31]);
/// assert_eq!(*Variant::Value { at: 0, value: 0xff }.apply(&mut bytes), [0xff, 0x20, 0x30]);
/// assert_eq!(bytes, [0x10, 0x20, 0x30]);
/// assert_eq!(Variant::BitFlip { at: 2, bit: 7 }.to_string(), "flip of bit 7 at 2");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
  /// The bytes before offset `at`, the input's end there.
  Cut {
    /// The offset where the bytes end.
    at: usize,
  },
  /// The bytes with bit `bit` of the byte at `at` flipped, bit 0 the least significant.
  BitFlip {
    /// The offset of the byte.
    at: usize,
    /// The bit, 0 to 7.
    bit: u32,
  },
  /// The bytes with the byte at `at` set to `value`, which differs from its own.
  Value {
    /// The offset of the byte.
    at: usize,
    /// Its new value.
    value: u8,
  },
}

impl Variant {
  /// The variant applied to `bytes`, the one copy of a fixture's bytes that a sweep keeps: a cut gives the bytes
  /// before its offset, and a mutation the whole copy with its byte changed, which the variant's bytes give back
  /// when they are dropped. No variant copies the fixture, which made a sweep's work grow with the square of a
  /// fixture's length, as the review of plan Phase 3, task 19, found. A place beyond `bytes` gives them as they
  /// are.
  #[must_use]
  pub fn apply<'bytes>(&self, bytes: &'bytes mut [u8]) -> Applied<'bytes> {
    let (at, value) = match self {
      Variant::Cut { at } => {
        let end = (*at).min(bytes.len());
        return Applied {
          bytes,
          end,
          restore: None,
        };
      }
      Variant::BitFlip { at, bit } => (*at, bytes.get(*at).map(|byte| byte ^ 1_u8.rotate_left(*bit))),
      Variant::Value { at, value } => (*at, Some(*value)),
    };
    let end = bytes.len();
    let restore = match (bytes.get_mut(at), value) {
      (Some(byte), Some(value)) => Some((at, mem::replace(byte, value))),
      _ => None,
    };
    Applied { bytes, end, restore }
  }
}

/// A variant's bytes, applied to a sweep's copy of a fixture's bytes, which they give back as they were when they
/// are dropped.
///
/// ```
/// use cc_media_probe_testkit::sweep::Variant;
///
/// let mut bytes = vec![0x00; 4];
/// {
///   let applied = Variant::Value { at: 1, value: 0x7f }.apply(&mut bytes);
///   assert_eq!(*applied, [0x00, 0x7f, 0x00, 0x00]);
///   assert_eq!(applied.len(), 4);
/// }
/// assert_eq!(bytes, [0x00; 4]);
/// ```
pub struct Applied<'bytes> {
  /// The sweep's copy, the byte of a mutation changed.
  bytes: &'bytes mut [u8],
  /// Where the variant's bytes end: a cut's offset, or the copy's length.
  end: usize,
  /// The offset of the byte that a mutation changed, and its own value, which the drop puts back.
  restore: Option<(usize, u8)>,
}

impl Deref for Applied<'_> {
  type Target = [u8];

  /// The variant's bytes.
  fn deref(&self) -> &[u8] {
    self.bytes.get(..self.end).unwrap_or_default()
  }
}

impl Drop for Applied<'_> {
  /// Puts the byte that a mutation changed back.
  fn drop(&mut self) {
    if let Some((at, byte)) = self.restore
      && let Some(slot) = self.bytes.get_mut(at)
    {
      *slot = byte;
    }
  }
}

impl fmt::Display for Variant {
  /// Writes `cut at 12`, `flip of bit 3 at 12` or `value 0x7f at 12`.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Variant::Cut { at } => write!(formatter, "{CUT_AT} {at}"),
      Variant::BitFlip { at, bit } => write!(formatter, "{FLIP_OF_BIT} {bit} {AT} {at}"),
      Variant::Value { at, value } => write!(formatter, "{VALUE} {value:#04x} {AT} {at}"),
    }
  }
}

/// The variants of `bytes` at each of `places`, in their order: at each place, the cut there, each of the eight bits
/// of its byte flipped, and the byte set to each of the nine values, the boundaries of 8-bit arithmetic, other than
/// its own (plan section 9.2, as the maintainer chose on 2026-12-07). A place beyond `bytes` gives none.
///
/// ```
/// use cc_media_probe_testkit::sweep::{Variant, variants};
///
/// let all: Vec<Variant> = variants(&[0x00], &[0]).collect();
/// assert_eq!(all.len(), 1 + 8 + 8);
/// assert_eq!(all[0], Variant::Cut { at: 0 });
/// assert_eq!(all[1], Variant::BitFlip { at: 0, bit: 0 });
/// assert!(!all.contains(&Variant::Value { at: 0, value: 0x00 }));
/// assert!(all.contains(&Variant::Value { at: 0, value: 0x64 }));
/// assert_eq!(variants(&[0x00], &[1]).count(), 0);
/// ```
pub fn variants<'bytes>(bytes: &'bytes [u8], places: &'bytes [usize]) -> impl Iterator<Item = Variant> + 'bytes {
  places
    .iter()
    .filter_map(|at| bytes.get(*at).map(|byte| (*at, *byte)))
    .flat_map(|(at, byte)| {
      let flips = (0..BITS_PER_BYTE).map(move |bit| Variant::BitFlip { at, bit });
      let values = BYTE_VALUES
        .into_iter()
        .filter(move |value| *value != byte)
        .map(move |value| Variant::Value { at, value });
      iter::once(Variant::Cut { at }).chain(flips).chain(values)
    })
}
