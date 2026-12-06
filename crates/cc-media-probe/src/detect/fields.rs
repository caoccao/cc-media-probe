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

use super::bits::{Bit, Bits};
use super::evaluation::Evaluation;
use super::view::View;

/// What the bytes read say of a header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
  /// A field read contradicts it.
  Contradicted,
  /// Nothing read contradicts it, and the bytes end before it does.
  Short,
  /// It was read whole, and nothing contradicts it.
  Whole,
}

/// Reads a header's fields, most significant bit first, keeping whether a check failed or a field was beyond the
/// bytes read.
pub(crate) struct Fields<'bytes> {
  bits: Bits<'bytes>,
  contradicted: bool,
  short: bool,
}

impl<'bytes> Fields<'bytes> {
  /// A reader over `bytes`, the part of the header that was read.
  pub(crate) fn new(bytes: &'bytes [u8]) -> Self {
    Self {
      bits: Bits::new(bytes),
      contradicted: false,
      short: false,
    }
  }

  /// A reader over the header of `length` bytes at `offset` of `view`, as far as the bytes read hold it.
  pub(crate) fn at(view: &View<'bytes>, offset: usize, length: usize) -> Self {
    Self::new(view.available(offset, length))
  }

  /// The next field of `width` bits, or `None` where the bytes read end inside it.
  pub(crate) fn read(&mut self, width: u32) -> Option<u32> {
    let value = self.bits.read(width);
    if value.is_none() {
      self.short = true;
    }
    value
  }

  /// Skips a field of `width` bits.
  pub(crate) fn skip(&mut self, width: u32) {
    if self.bits.skip(width).is_none() {
      self.short = true;
    }
  }

  /// Expects the next field of `width` bits to be `value`, comparing each bit that the bytes read hold, those after
  /// an unknown bit included.
  pub(crate) fn expect(&mut self, width: u32, value: u32) {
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
  pub(crate) fn check(&mut self, holds: Option<bool>) {
    if holds == Some(false) {
      self.contradicted = true;
    }
  }

  /// What the fields read say of the header.
  pub(crate) fn verdict(&self) -> Verdict {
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
  /// The check of a certain signature that this verdict gives, where an input of `needed` bytes holds the signature
  /// whole: no match, or a wait for those bytes.
  pub(crate) fn signature(self, needed: usize) -> Result<(), Evaluation> {
    match self {
      Verdict::Contradicted => Err(Evaluation::NoMatch),
      Verdict::Short => Err(Evaluation::pending(needed)),
      Verdict::Whole => Ok(()),
    }
  }
}
