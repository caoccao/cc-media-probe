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

//! `BitReader`, which reads fields of bits from bytes in memory in one of two orders, which its type names:
//!
//! - **The most significant bit first,** `MostSignificantFirst`, as `read_bits( n )` reads a bitstream (ITU-T H.264
//!   clause 7.2; ITU-T H.265 clause 7.2): a field's first bit is its most significant one, and each byte gives its
//!   most significant bit first.
//! - **The least significant bit first,** `LeastSignificantFirst`, the bitpacking convention of the Vorbis I
//!   specification, section 2.1.4: a field's first bit is its least significant one, and each byte gives its least
//!   significant bit first.
//!
//! The order is a type so that a read that one order alone defines cannot be asked of the other: no specification
//! codes an Exp-Golomb code least significant bit first, so only a reader of the most significant bit first reads
//! one, as the maintainer chose on 2026-11-30, after the review of plan Phase 3, task 9, found a reader of the other
//! order giving 5 for the code of 4.
//!
//! A reader of a NAL unit's payload skips each `emulation_prevention_three_byte` as it reads, a `0x03` after two zero
//! bytes of the payload (ITU-T H.264 clauses 7.3.1 and 7.4.1; ITU-T H.265 clauses 7.3.1.1 and 7.4.2.1), so that it
//! reads the raw byte sequence payload without a copy, and the bytes that a short read needed count the unit's own
//! bytes, which the header assembler holds, as the maintainer chose on 2026-11-30. The byte sequences that "shall not
//! occur at any byte-aligned position" within the NAL unit are invalid, as the review found: `0x000000`, `0x000001`
//! and `0x000002`, and `0x000003` followed by a byte beyond `0x03`. Its bytes start after the NAL unit header, where
//! the syntax starts to look for emulation prevention bytes, and the sequences are looked for there too.
//!
//! A read of no bits gives 0 and reads nothing, as `read_bits( 0 )` does. A read that runs past the bytes needs the
//! fewest bytes with which it could end, with a value or as invalid, the smallest total that a parser can make
//! progress with (plan section 7.4). That is each of its bits that it has not read, so that the bytes reach as far
//! as the first byte that it lacked and as many more as the rest of those bits fill, as the review found a field of
//! 32 bits over one byte needing 2. An emulation prevention byte already met counts among them; one that later bytes
//! hold cannot be known yet. In a NAL unit's payload, a read needs no more bytes than would complete the first
//! forbidden sequence that the next bytes could form, which would end it as invalid sooner: after two zero bytes, or
//! an emulation prevention byte, the next byte, and otherwise the bytes that a run of three zero bytes needs beyond
//! the zero bytes before it. The second review of the task found a read of 64 bits over `00 00` needing 8 bytes,
//! where a third byte of `0x01` ends it.

use std::cmp::Ordering;
use std::marker::PhantomData;

use super::constants::{
  EMULATION_PREVENTION_THREE_BYTE, ESCAPING_ZERO_BYTES, FORBIDDEN_SEQUENCE_LENGTH, LARGEST_ESCAPED_BYTE,
};
use super::error::ReadError;

/// The order of a field's bits within the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BitOrder {
  /// A field's first bit is its most significant one, and each byte gives its most significant bit first.
  MostSignificantFirst,
  /// A field's first bit is its least significant one, and each byte gives its least significant bit first.
  LeastSignificantFirst,
}

/// The order of a bit reader's fields, as a type.
pub(crate) trait FieldOrder {
  /// The order.
  const ORDER: BitOrder;
}

/// Fields that come most significant bit first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MostSignificantFirst;

impl FieldOrder for MostSignificantFirst {
  const ORDER: BitOrder = BitOrder::MostSignificantFirst;
}

/// Fields that come least significant bit first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LeastSignificantFirst;

impl FieldOrder for LeastSignificantFirst {
  const ORDER: BitOrder = BitOrder::LeastSignificantFirst;
}

/// Bits already fetched at a boundary of a plain, most-significant-first bitstream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BitRemainder {
  current: u8,
  unread: u32,
}

impl BitRemainder {
  /// New bytes required to complete a field starting in this remainder.
  pub(crate) fn bytes_for(self, width: u32) -> usize {
    let extra = width.saturating_sub(self.unread).div_ceil(u8::BITS);
    usize::try_from(extra).unwrap_or(usize::MAX)
  }

  /// The bits of the byte loaded last that are not read yet.
  pub(crate) fn unread(self) -> u32 {
    self.unread
  }
}

/// A reader of fields of bits from bytes in memory, from the first bit of their first byte, in `Order`.
#[derive(Clone, Debug)]
pub(crate) struct BitReader<'bytes, Order> {
  /// The bytes.
  bytes: &'bytes [u8],
  /// The order of the bits.
  order: PhantomData<Order>,
  /// Whether an emulation prevention byte is skipped.
  unescaping: bool,
  /// The index of the next byte to load.
  next: usize,
  /// The byte loaded last.
  current: u8,
  /// How many of its bits are unread.
  unread: u32,
  /// How many zero bytes of the payload were loaded in a row, up to the two before an emulation prevention byte.
  zeros: u8,
  /// The emulation prevention bytes skipped, which hold no bit of the raw byte sequence payload.
  skipped: usize,
}

impl<'bytes> BitReader<'bytes, MostSignificantFirst> {
  /// A reader of `bytes` whose fields come most significant bit first.
  pub(crate) fn most_significant_first(bytes: &'bytes [u8]) -> BitReader<'bytes, MostSignificantFirst> {
    BitReader::of(bytes, false)
  }

  /// Save the unused part of a byte so the next delivery need not repeat it.
  pub(crate) fn remainder(&self) -> BitRemainder {
    BitRemainder {
      current: if self.unread == 0 { 0 } else { self.current },
      unread: self.unread,
    }
  }

  /// Start a plain bitstream with the remainder of an earlier byte.
  pub(crate) fn resume(bytes: &'bytes [u8], remainder: BitRemainder) -> Self {
    Self {
      current: remainder.current,
      unread: remainder.unread,
      ..Self::most_significant_first(bytes)
    }
  }

  /// A reader of `bytes`, the payload of a NAL unit after its header, most significant bit first, which skips each
  /// emulation prevention byte.
  pub(crate) fn unescaping(bytes: &'bytes [u8]) -> BitReader<'bytes, MostSignificantFirst> {
    BitReader::of(bytes, true)
  }
}

impl<'bytes> BitReader<'bytes, LeastSignificantFirst> {
  /// A reader of `bytes` whose fields come least significant bit first.
  pub(crate) fn least_significant_first(bytes: &'bytes [u8]) -> BitReader<'bytes, LeastSignificantFirst> {
    BitReader::of(bytes, false)
  }
}

impl<'bytes, Order: FieldOrder> BitReader<'bytes, Order> {
  /// A reader at the start of `bytes`.
  fn of(bytes: &'bytes [u8], unescaping: bool) -> BitReader<'bytes, Order> {
    BitReader {
      bytes,
      order: PhantomData,
      unescaping,
      next: 0,
      current: 0,
      unread: 0,
      zeros: 0,
      skipped: 0,
    }
  }

  /// Bytes fetched so far, including a partially consumed byte.
  pub(crate) fn loaded(&self) -> usize {
    self.next
  }

  /// The bits read of the raw byte sequence payload: those of the bytes loaded, but for the emulation prevention bytes
  /// skipped, less those of the byte loaded last that are unread (ITU-T H.264 clause 7.3.1).
  pub(crate) fn position(&self) -> u64 {
    let bytes = u64::try_from(self.next.saturating_sub(self.skipped)).unwrap_or(u64::MAX);
    bytes
      .saturating_mul(u64::from(u8::BITS))
      .saturating_sub(u64::from(self.unread))
  }

  /// Ends the bytes `end` bytes from their first, as a structure that states its own length ends them, so that a read
  /// past it is short of a byte beyond `end`, which no later delivery gives; the bytes loaded before stay read.
  pub(crate) fn bound(&mut self, end: usize) {
    self.bytes = self.bytes.get(..end).unwrap_or(self.bytes);
  }

  /// The next bit.
  pub(crate) fn bit(&mut self) -> Result<bool, ReadError> {
    self.bits(1).map(|bit| bit == 1)
  }

  /// The unsigned integer of the next `count` bits, at most 64; a wider field is invalid.
  pub(crate) fn bits(&mut self, count: u32) -> Result<u64, ReadError> {
    if count > u64::BITS {
      return Err(ReadError::Invalid);
    }
    self.field(count, 0)
  }

  /// Passes over the next `count` bits.
  pub(crate) fn skip(&mut self, count: u64) -> Result<(), ReadError> {
    let mut left = count;
    while left > 0 {
      let step = left.min(u64::from(u64::BITS));
      left = left.saturating_sub(step);
      self.field(u32::try_from(step).unwrap_or(u64::BITS), left)?;
    }
    Ok(())
  }

  /// The unsigned integer of the next `count` bits, at most 64, of a read that can end `after` bits beyond them at
  /// the earliest, all of which it needs where the bytes end first.
  pub(super) fn field(&mut self, count: u32, after: u64) -> Result<u64, ReadError> {
    let mut value = 0_u64;
    let mut filled = 0_u32;
    while filled < count {
      if self.unread == 0 {
        let missing = u64::from(count.saturating_sub(filled)).saturating_add(after);
        self.load().map_err(|error| error.widened(self.deciding(missing)))?;
      }
      let taken = count.saturating_sub(filled).min(self.unread);
      let chunk = self.take(taken);
      // A chunk holds at most 8 bits and the field at most 64, so no shift loses a bit.
      value = match Order::ORDER {
        BitOrder::MostSignificantFirst => value.wrapping_shl(taken) | chunk,
        BitOrder::LeastSignificantFirst => value | chunk.wrapping_shl(filled),
      };
      filled = filled.saturating_add(taken);
    }
    Ok(value)
  }

  /// The bits after which a read whose `missing` bits start at the byte that it lacked could end: all of them, or, in
  /// a NAL unit's payload, no more than the bytes that would complete a forbidden sequence, as many as a run of three
  /// zero bytes needs beyond the zero bytes loaded last. After an emulation prevention byte, whose next byte the load
  /// lacked, two zero bytes were loaded last, so that byte alone decides.
  fn deciding(&self, missing: u64) -> u64 {
    if !self.unescaping {
      return missing;
    }
    let forbidding = FORBIDDEN_SEQUENCE_LENGTH.saturating_sub(self.zeros);
    missing.min(u64::from(forbidding).saturating_mul(u64::from(u8::BITS)))
  }

  /// The next `count` unread bits of the loaded byte, at most as many as are unread, in the reader's order.
  fn take(&mut self, count: u32) -> u64 {
    let shift = match Order::ORDER {
      BitOrder::MostSignificantFirst => self.unread.saturating_sub(count),
      BitOrder::LeastSignificantFirst => u8::BITS.saturating_sub(self.unread),
    };
    self.unread = self.unread.saturating_sub(count);
    let mask = 1_u32.wrapping_shl(count).wrapping_sub(1);
    u64::from(u32::from(self.current).wrapping_shr(shift) & mask)
  }

  /// Loads the next byte, past an emulation prevention byte where the reader skips them, which also refuses the byte
  /// sequences that a NAL unit may not hold. An emulation prevention byte is passed only together with the byte after
  /// it, so a load that lacks that byte leaves the reader after the two zero bytes.
  fn load(&mut self) -> Result<(), ReadError> {
    let mut byte = self.byte_at(self.next)?;
    if self.unescaping && self.zeros >= ESCAPING_ZERO_BYTES {
      match byte.cmp(&EMULATION_PREVENTION_THREE_BYTE) {
        // 0x000000, 0x000001 and 0x000002 "shall not occur" (ITU-T H.264 clause 7.4.1)
        Ordering::Less => return Err(ReadError::Invalid),
        Ordering::Equal => {
          // emulation_prevention_three_byte, discarded (ITU-T H.264 clause 7.4.1)
          let after = self.next.saturating_add(1);
          byte = self.byte_at(after)?;
          // nor any four-byte sequence 0x000003xx other than 0x00000300 to 0x00000303
          if byte > LARGEST_ESCAPED_BYTE {
            return Err(ReadError::Invalid);
          }
          self.next = after;
          self.zeros = 0;
          self.skipped = self.skipped.saturating_add(1);
        }
        Ordering::Greater => {}
      }
    }
    self.zeros = if byte == 0 {
      self.zeros.saturating_add(1).min(ESCAPING_ZERO_BYTES)
    } else {
      0
    };
    self.next = self.next.saturating_add(1);
    self.current = byte;
    self.unread = u8::BITS;
    Ok(())
  }

  /// The byte at `index`, or the short read that needed it.
  fn byte_at(&self, index: usize) -> Result<u8, ReadError> {
    self.bytes.get(index).copied().ok_or(ReadError::Short {
      needed: index.saturating_add(1),
    })
  }
}

#[cfg(test)]
mod tests {
  use super::BitReader;
  use crate::utilities::readers::ReadError;

  #[test]
  fn reads_the_vorbis_coding_example_least_significant_bit_first() {
    // The bytestream of the Vorbis I specification's coding example, section 2.1.6: 12 in 4 bits, −1 in 3 bits, 17 in
    // 7 bits and 6969 in 13 bits.
    let bytes = [0b1111_1100, 0b0100_1000, 0b1100_1110, 0b0000_0110];
    let mut reader = BitReader::least_significant_first(&bytes);
    assert_eq!(reader.bits(4), Ok(12));
    assert_eq!(reader.bits(3), Ok(0b111));
    assert_eq!(reader.bits(7), Ok(17));
    assert_eq!(reader.bits(13), Ok(6969));
    // The decoding example, section 2.1.7: two 2-bit fields from the start, b00 and b11.
    let mut reader = BitReader::least_significant_first(&bytes);
    assert_eq!((reader.bits(2), reader.bits(2)), (Ok(0b00), Ok(0b11)));
    // Past the end of the packet, section 2.1.8, the read is short.
    let mut reader = BitReader::least_significant_first(&bytes);
    assert_eq!(reader.bits(32), Ok(0x06ce_48fc));
    assert_eq!(reader.bit(), Err(ReadError::Short { needed: 5 }));
    let mut reader = BitReader::least_significant_first(&bytes);
    assert_eq!(reader.skip(20), Ok(()));
    assert_eq!(reader.bits(13), Err(ReadError::Short { needed: 5 }));
  }

  #[test]
  fn reads_fields_most_significant_bit_first_across_bytes() {
    let bytes = [0b1010_0101, 0b1100_0011, 0xff, 0x00, 0x12, 0x34, 0x56, 0x78, 0x9a];
    let mut reader = BitReader::most_significant_first(&bytes);
    assert_eq!(reader.bit(), Ok(true));
    assert_eq!(reader.bits(0), Ok(0));
    assert_eq!(reader.bits(3), Ok(0b010));
    assert_eq!(reader.bits(8), Ok(0b0101_1100));
    assert_eq!(reader.bits(4), Ok(0b0011));
    assert_eq!(reader.skip(16), Ok(()));
    assert_eq!(reader.bits(40), Ok(0x12_3456_789a));
    let mut reader = BitReader::most_significant_first(&bytes);
    assert_eq!(reader.skip(8), Ok(()));
    assert_eq!(reader.bits(64), Ok(0xc3ff_0012_3456_789a));
    assert_eq!(reader.bits(65), Err(ReadError::Invalid));
  }

  #[test]
  fn says_how_many_bytes_a_short_read_needed() {
    let mut reader = BitReader::most_significant_first(&[0xff, 0xff]);
    assert_eq!(reader.bits(12), Ok(0xfff));
    assert_eq!(reader.bits(5), Err(ReadError::Short { needed: 3 }));
    // A field of 32 or 64 bits over one byte needs 4 or 8, as the review of plan Phase 3, task 9, found.
    for (count, needed) in [(32, 4), (64, 8)] {
      let mut reader = BitReader::most_significant_first(&[0xff]);
      assert_eq!(reader.bits(count), Err(ReadError::Short { needed }), "{count}");
    }
    // The 4 bits left of the byte, and 8 or 9 bits more, which fill one byte or two.
    let mut reader = BitReader::least_significant_first(&[0xff]);
    assert_eq!(reader.bits(4), Ok(0xf));
    assert_eq!(reader.bits(12), Err(ReadError::Short { needed: 2 }));
    let mut reader = BitReader::least_significant_first(&[0xff]);
    assert_eq!(reader.skip(4), Ok(()));
    assert_eq!(reader.bits(13), Err(ReadError::Short { needed: 3 }));
    // A skip needs each of its bits, past the 64 of one step, to the largest count.
    let mut reader = BitReader::most_significant_first(&[]);
    assert_eq!(reader.skip(65), Err(ReadError::Short { needed: 9 }));
    assert_eq!(reader.skip(u64::MAX), Err(ReadError::Short { needed: 1 << 61 }));
  }

  #[test]
  fn a_bound_ends_the_bytes_whatever_follows_them() {
    let mut reader = BitReader::most_significant_first(&[0xff, 0xff, 0xff]);
    assert_eq!(reader.bits(4), Ok(0xf));
    reader.bound(2);
    assert_eq!(reader.bits(12), Ok(0xfff));
    assert_eq!(reader.bit(), Err(ReadError::Short { needed: 3 }));
    // A bound past the bytes leaves them as they are.
    let mut reader = BitReader::most_significant_first(&[0xff]);
    reader.bound(4);
    assert_eq!(reader.bits(9), Err(ReadError::Short { needed: 2 }));
  }

  #[test]
  fn skips_each_emulation_prevention_byte_as_it_reads() {
    // The NAL unit syntax (ITU-T H.264 clause 7.3.1): each 0x000003 gives two payload bytes and discards the 0x03,
    // which 0x00 to 0x03 may follow; a 0x03 after a discarded one, or after a single zero byte, is a payload byte.
    let escaped = [
      0x00, 0x00, 0x03, 0x01, 0x00, 0x00, 0x03, 0x03, 0x00, 0x03, 0x00, 0x00, 0x03, 0x00, 0x01, 0x00, 0x00, 0x03, 0x02,
    ];
    let payload: [u8; 15] = [
      0x00, 0x00, 0x01, 0x00, 0x00, 0x03, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x02,
    ];
    let mut reader = BitReader::unescaping(&escaped);
    for byte in payload {
      assert_eq!(reader.bits(8), Ok(u64::from(byte)));
    }
    assert_eq!(reader.bit(), Err(ReadError::Short { needed: 20 }));
    // The same bytes read most significant bit first keep every byte.
    let mut reader = BitReader::most_significant_first(&escaped);
    assert_eq!(reader.bits(24), Ok(0x00_0003));
  }

  #[test]
  fn counts_the_emulation_prevention_bytes_met_among_the_bytes_that_a_short_read_needed() {
    let mut reader = BitReader::unescaping(&[0x00, 0x00, 0x03]);
    assert_eq!(reader.bits(16), Ok(0));
    assert_eq!(reader.bit(), Err(ReadError::Short { needed: 4 }));
    // Two payload bytes from four bytes, and 16 bits more, of which the first byte needed is the fifth.
    let mut reader = BitReader::unescaping(&[0x00, 0x00, 0x03, 0x01]);
    assert_eq!(reader.bits(16), Ok(0));
    assert_eq!(reader.bits(24), Err(ReadError::Short { needed: 6 }));
  }

  #[test]
  fn needs_no_more_bytes_than_a_forbidden_sequence_that_would_end_the_read() {
    // A read of 64 bits over 00 00, which a third byte of 0x00 to 0x02 ends, as the second review of plan Phase 3,
    // task 9, found the reader needing 8; after one zero byte, two more; after another byte, three zero bytes; and the
    // byte after an emulation prevention byte, which a byte beyond 0x03 ends.
    for (bytes, needed) in [
      (&[0x00, 0x00][..], 3),
      (&[0x00], 3),
      (&[0xff], 4),
      (&[], 3),
      (&[0x00, 0x00, 0x03], 4),
      (&[0x00, 0x00, 0x03, 0x00], 6),
    ] {
      let mut reader = BitReader::unescaping(bytes);
      assert_eq!(reader.bits(64), Err(ReadError::Short { needed }), "{bytes:02x?}");
    }
    // Each such byte then ends the read, while a read that the bytes fill first needs only them.
    let mut reader = BitReader::unescaping(&[0x00, 0x00, 0x01]);
    assert_eq!(reader.bits(64), Err(ReadError::Invalid));
    let mut reader = BitReader::unescaping(&[0x00, 0x00, 0x03, 0x04]);
    assert_eq!(reader.bits(64), Err(ReadError::Invalid));
    let mut reader = BitReader::unescaping(&[0xff]);
    assert_eq!(reader.bits(9), Err(ReadError::Short { needed: 2 }));
    // A reader that skips no emulation prevention byte needs every bit of the field.
    let mut reader = BitReader::most_significant_first(&[0x00, 0x00]);
    assert_eq!(reader.bits(64), Err(ReadError::Short { needed: 8 }));
  }

  #[test]
  fn refuses_the_byte_sequences_that_an_escaped_payload_may_not_hold() {
    // ITU-T H.264 clause 7.4.1 and ITU-T H.265 clause 7.4.2.1, as the review of plan Phase 3, task 9, found the
    // reader taking 00 00 03 04 as 00 00 04, and 00 00 01 as a payload.
    for bytes in [
      &[0x00, 0x00, 0x00][..],
      &[0x00, 0x00, 0x01],
      &[0x00, 0x00, 0x02],
      &[0x00, 0x00, 0x03, 0x04],
      &[0x00, 0x00, 0x03, 0xff],
    ] {
      let mut reader = BitReader::unescaping(bytes);
      assert_eq!(reader.bits(16), Ok(0), "{bytes:02x?}");
      assert_eq!(reader.bits(8), Err(ReadError::Invalid), "{bytes:02x?}");
    }
    // A sequence after other bytes, and one that a field crosses.
    let mut reader = BitReader::unescaping(&[0x01, 0x00, 0x00, 0x01]);
    assert_eq!(reader.bits(20), Ok(0x1000));
    assert_eq!(reader.bits(12), Err(ReadError::Invalid));
    // Each byte that may follow an emulation prevention byte, and the same bytes in a reader that skips none.
    for last in 0x00..=0x03 {
      let bytes = [0x00, 0x00, 0x03, last];
      assert_eq!(BitReader::unescaping(&bytes).bits(24), Ok(u64::from(last)));
    }
    assert_eq!(BitReader::most_significant_first(&[0x00, 0x00, 0x00]).bits(24), Ok(0));
    // A byte beyond 0x03 after two zero bytes is a payload byte.
    assert_eq!(BitReader::unescaping(&[0x00, 0x00, 0x04]).bits(24), Ok(0x04));
  }
}
