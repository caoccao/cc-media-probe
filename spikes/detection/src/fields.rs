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

//! A header's fields read over the bytes that detection holds, which may end inside it. Every check runs on the fields
//! that those bytes hold, a field's leading bits included where a fixed value is expected, so that a byte read that
//! contradicts the header rules it out at once; a header that the bytes end before is short only where nothing read
//! contradicts it (the review of the G3.5 proposal, which read one MPEG audio frame followed by a byte that no sync
//! starts with identified at `Low`).

use crate::bits::{Bit, Bits, Partial};
use crate::evaluation::Evaluation;
use crate::run::Unit;
use crate::view::View;

/// What the bytes read say of a header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
  /// A field read contradicts it.
  Contradicted,
  /// Nothing read contradicts it, and the bytes end before it does.
  Short,
  /// It was read whole, and nothing contradicts it.
  Whole,
}

/// Reads a header's fields, most significant bit first, keeping whether a check failed or a field was beyond the
/// bytes read.
pub struct Fields<'bytes> {
  bits: Bits<'bytes>,
  contradicted: bool,
  short: bool,
}

impl<'bytes> Fields<'bytes> {
  /// A reader over `bytes`, the part of the header that was read.
  pub fn new(bytes: &'bytes [u8]) -> Self {
    Self {
      bits: Bits::new(bytes),
      contradicted: false,
      short: false,
    }
  }

  /// A reader over `bytes`, whose bits that `known` sets were read.
  pub fn masked(bytes: &'bytes [u8], known: &'bytes [u8]) -> Self {
    Self {
      bits: Bits::masked(bytes, known),
      contradicted: false,
      short: false,
    }
  }

  /// A reader over the header of `length` bytes at `offset` of `view`, as far as the bytes read hold it.
  pub fn at(view: &View<'bytes>, offset: usize, length: usize) -> Self {
    Self::new(view.available(offset, length))
  }

  /// The next field of `width` bits, or `None` where the bytes read end inside it.
  pub fn read(&mut self, width: u32) -> Option<u32> {
    let value = self.bits.read(width);
    if value.is_none() {
      self.short = true;
    }
    value
  }

  /// The next field of `width` bits as far as the bytes read hold it.
  pub fn partial(&mut self, width: u32) -> Partial {
    let partial = self.bits.read_partial(width);
    if !partial.whole() {
      self.short = true;
    }
    partial
  }

  /// The next field of `width` bits as far as the bytes read hold it: its least value of at least `minimum` that the
  /// bits read allow, which bounds a length, and whether it was read whole; a field that no value of at least
  /// `minimum` agrees with contradicts the header.
  pub fn least_from(&mut self, width: u32, minimum: u32) -> (u32, bool) {
    let partial = self.partial(width);
    let least = partial.least(minimum);
    self.check(Some(least.is_some()));
    (least.unwrap_or(minimum), partial.whole())
  }

  /// Skips a field of `width` bits.
  pub fn skip(&mut self, width: u32) {
    if self.bits.skip(width).is_none() {
      self.short = true;
    }
  }

  /// Expects the next field of `width` bits to be `value`, comparing each bit that the bytes read hold, those after
  /// an unknown bit included.
  pub fn expect(&mut self, width: u32, value: u32) {
    for bit in (0..width).rev() {
      match self.bits.next() {
        Bit::Known(read) if read != value.checked_shr(bit).unwrap_or_default() & 1 => {
          self.contradicted = true;
          return;
        }
        Bit::Known(_) => {}
        Bit::Unknown => self.short = true,
        Bit::End => {
          self.short = true;
          return;
        }
      }
    }
  }

  /// Records a check over fields read: `Some(false)` contradicts the header, and `None`, a check whose fields the
  /// bytes did not hold, says nothing.
  pub fn check(&mut self, holds: Option<bool>) {
    if holds == Some(false) {
      self.contradicted = true;
    }
  }

  /// What the fields read say of the header.
  pub fn verdict(&self) -> Verdict {
    if self.contradicted {
      Verdict::Contradicted
    } else if self.short {
      Verdict::Short
    } else {
      Verdict::Whole
    }
  }
}

impl Verdict {
  /// The unit of a run that this verdict gives for a header of `header` bytes in a unit of at least `least` bytes,
  /// which the fields read allow: invalid, short of its header, or the unit that `whole` gives once the header was
  /// read whole.
  pub fn unit(self, header: usize, least: usize, whole: impl FnOnce() -> Unit) -> Unit {
    match self {
      Verdict::Contradicted => Unit::Invalid,
      Verdict::Short => Unit::short_of(header, least),
      Verdict::Whole => whole(),
    }
  }

  /// The check of a certain signature that this verdict gives, where an input of `needed` bytes holds the signature
  /// whole: no match, or a wait for those bytes.
  pub fn signature(self, needed: usize) -> Result<(), Evaluation> {
    match self {
      Verdict::Contradicted => Err(Evaluation::NoMatch),
      Verdict::Short => Err(Evaluation::pending(needed)),
      Verdict::Whole => Ok(()),
    }
  }
}
