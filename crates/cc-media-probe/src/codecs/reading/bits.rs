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

//! Most-significant-bit first audio header fields. See the project descriptions of ISO/IEC
//! 14496-3 section 2, 13818-7 section 2 and 11172-3 section 2.

use super::record::Stop;
use crate::utilities::{BitReader, BitRemainder, MostSignificantFirst, ReadError};

pub(crate) struct Bits<'bytes> {
  reader: BitReader<'bytes, MostSignificantFirst>,
  // Includes bytes held by the assembler beyond this call's examination allowance.
  buffered: usize,
  length: Option<usize>,
  /// The end of a structure that states its own length, in bytes from the reader's first byte.
  end: Option<usize>,
}

impl<'bytes> Bits<'bytes> {
  pub(crate) fn new(bytes: &'bytes [u8], buffered: usize, length: Option<usize>, remainder: BitRemainder) -> Self {
    Self {
      reader: BitReader::resume(bytes, remainder),
      buffered,
      length,
      end: None,
    }
  }

  pub(crate) fn remainder(&self) -> BitRemainder {
    self.reader.remainder()
  }

  pub(crate) fn loaded(&self) -> usize {
    self.reader.loaded()
  }

  pub(crate) fn read<Value: TryFrom<u64>>(&mut self, bits: u32) -> Result<Value, Stop> {
    let value = self.reader.bits(bits).map_err(|error| self.failed(error))?;
    Value::try_from(value).map_err(|_| Stop::Malformed)
  }

  pub(crate) fn flag(&mut self) -> Result<bool, Stop> {
    self.reader.bit().map_err(|error| self.failed(error))
  }

  /// Ends the fields at `end` bytes from the reader's first byte, as a structure that states its own length ends them:
  /// a field that needs a byte past it is malformed, whatever bytes follow, and so is a structure already read past it.
  pub(crate) fn bound(&mut self, end: usize) -> Result<(), Stop> {
    self.end = Some(end);
    self.reader.bound(end);
    if self.loaded() > end {
      Err(Stop::Malformed)
    } else {
      Ok(())
    }
  }

  /// The latest end of the fields, in bits from the first byte: the end of a structure that states its own length, or
  /// the record's known end, whichever comes first; none where neither is known.
  pub(crate) fn known_end(&self) -> u64 {
    self.end.into_iter().chain(self.length).min().map_or(u64::MAX, |bytes| {
      u64::try_from(bytes)
        .unwrap_or(u64::MAX)
        .saturating_mul(u64::from(u8::BITS))
    })
  }

  /// The bits read from the first byte, for fields that start at a byte boundary, as without a remainder.
  pub(crate) fn position(&self) -> u64 {
    u64::try_from(self.loaded())
      .unwrap_or(u64::MAX)
      .saturating_mul(u64::from(u8::BITS))
      .saturating_sub(u64::from(self.remainder().unread()))
  }

  /// A short read past the end of a structure that states its own length is malformed, since no byte can complete it.
  fn failed(&self, error: ReadError) -> Stop {
    match (error, self.end) {
      (ReadError::Short { needed }, Some(end)) if needed > end => Stop::Malformed,
      (error, _) => error.into(),
    }
  }

  /// The two frame syntaxes start with a run of ones. Reject the first differing bit immediately.
  pub(crate) fn synchronize(&mut self, width: u32) -> Result<(), Stop> {
    for _ in 0..width {
      if !self.flag()? {
        return Err(Stop::Malformed);
      }
    }
    Ok(())
  }

  /// A synchronization word of `width` bits, compared bit by bit, so that its first differing bit rejects it.
  pub(crate) fn expect(&mut self, width: u32, pattern: u32) -> Result<(), Stop> {
    for index in (0..width).rev() {
      let expected = pattern.checked_shr(index).unwrap_or_default() & 1 == 1;
      if self.flag()? != expected {
        return Err(Stop::Malformed);
      }
    }
    Ok(())
  }

  /// Pass over `count` bits of fields that the details do not keep.
  pub(crate) fn skip(&mut self, count: u32) -> Result<(), Stop> {
    self.reader.skip(u64::from(count)).map_err(|error| self.failed(error))
  }

  /// A field of `width` bits that follows a set flag of one bit, passed over.
  pub(crate) fn optional(&mut self, width: u32) -> Result<(), Stop> {
    if self.flag()? { self.skip(width) } else { Ok(()) }
  }

  /// The bytes from the first through those that `width` more bits need.
  fn end_for(&self, width: u32) -> usize {
    self.loaded().saturating_add(self.remainder().bytes_for(width))
  }

  /// Whether the bytes to the record's known end, or those that the assembler holds, hold `width` more bits.
  pub(crate) fn holds(&self, width: u32) -> bool {
    self.length.unwrap_or(self.buffered) >= self.end_for(width)
  }

  /// Whether an optional field of `width` bits fits before the record's end, as an extension's identifier must to mean
  /// anything: a wait for the bytes held to reach the field's end where they do not yet, which examines none of them,
  /// whether the record's known end shows that it fits or the end is not known (`HeaderParser::needs_only_length`; the
  /// review of revision 254 of plan Phase 4, task 9).
  pub(crate) fn has(&self, width: u32) -> Result<bool, Stop> {
    let end = self.end_for(width);
    match self.length {
      Some(length) if length < end => Ok(false),
      _ if self.buffered >= end => Ok(true),
      Some(_) => Err(Stop::Short(end)),
      None => Err(Stop::Resume(None)),
    }
  }
}
