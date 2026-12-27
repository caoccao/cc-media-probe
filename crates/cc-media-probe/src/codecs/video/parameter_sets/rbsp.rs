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

//! ITU-T H.264, sections 7.2, 7.3.1, 7.3.2.11, 7.4.1 and 9.1, ITU-T H.265, sections 7.2, 7.3.1.1, 7.3.2.11, 7.4.2 and
//! 9.2, and ITU-T H.266, sections 7.2, 7.3.1.1, 7.3.2.16, 7.4.2 and 9.2, which write it alike (the sections below are H.264's): the raw byte sequence payload of a parameter set's
//! NAL unit, read bit by bit with each `emulation_prevention_three_byte` skipped and the byte sequences that a NAL unit
//! may not hold refused, by the bit reader that detection shares. A unit whose end is known, by its stated length, the
//! next start code or a packet's end, ends its syntax at its `rbsp_stop_one_bit`, the last bit of 1 of its payload,
//! whose byte is the last: a field that the bits before it cannot hold, or that leaves fewer bits than the rest of the
//! set takes at its fewest, makes the set malformed where it is read (plan section 7.4, "Malformed"). A unit whose
//! well-formed bytes end before its own end, at zero bytes that end it or at a byte sequence that no NAL unit holds,
//! takes the last bit of 1 before them as its stop bit, so that the fields before them are kept, and is malformed at
//! its trailing bits (the review of revision 215 of plan Phase 4, task 8). A unit that the end of a stream cut keeps
//! the fields that its bytes hold, since running out of bytes is never malformed. The fields that a walk reads as it
//! meets their bytes, a slice header's first and an SEI NAL unit's first message, share the judgment of those bytes,
//! the reading of an Exp-Golomb code bit by bit, with the lengths that the rest of a code may take, and the zero bits
//! that an emulation prevention byte forces on the next byte (sections 7.4.1 and 9.1; R36).

use super::constants::{
  EMULATION_PREVENTION, ESCAPED_ZERO_BITS, FORBIDDEN_AFTER_ZEROS, LARGEST_ESCAPED_BYTE, PREFIX_ZEROS,
};
use crate::utilities::{BitReader, MAXIMUM_LEADING_ZERO_BITS, MostSignificantFirst, ReadError};

/// The judgment of a NAL unit's payload byte by byte, as a walk meets its bytes: each `emulation_prevention_three_byte`
/// found, which belongs to no field, and the byte sequences that a NAL unit may not hold refused (section 7.4.1). The
/// reading of a slice header's first fields and the scan of an SEI NAL unit's first message share it (R36).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Escapes {
  /// The zero bytes just read, at most the two after which `0x03` is an emulation prevention byte.
  zero_bytes: u8,
  /// Whether the last byte read is an emulation prevention byte, after which a byte above `0x03` may not come.
  escaped: bool,
}

impl Escapes {
  /// Judges `byte`, the next of the payload: whether it belongs to the RBSP, as every byte but an emulation prevention
  /// byte does; malformed where it makes a sequence that a NAL unit may not hold, `0x000000`, `0x000001` or
  /// `0x000002`, or `0x000003` before a byte above `0x03`.
  pub(crate) fn byte(&mut self, byte: u8) -> Result<bool, Halt> {
    let after_zeros = self.zero_bytes >= PREFIX_ZEROS;
    if (after_zeros && byte <= FORBIDDEN_AFTER_ZEROS) || (self.escaped && byte > LARGEST_ESCAPED_BYTE) {
      return Err(Halt::Malformed);
    }
    self.escaped = after_zeros && byte == EMULATION_PREVENTION;
    self.zero_bytes = if byte == 0 {
      self.zero_bytes.saturating_add(1).min(PREFIX_ZEROS)
    } else {
      0
    };
    Ok(!self.escaped)
  }

  /// Whether the last byte read is an emulation prevention byte, so that the next, `0x00` to `0x03`, starts with six
  /// zero bits.
  pub(crate) fn escaped(self) -> bool {
    self.escaped
  }

  /// The zero bytes just read, at most the two after which an emulation prevention byte may come.
  pub(crate) fn zero_bytes(self) -> u8 {
    self.zero_bytes
  }
}

/// An unsigned Exp-Golomb code, `ue(v)`, read bit by bit as a walk meets the bytes of its unit (section 9.1): the
/// reading of a slice header's first fields and the scan of an SEI NAL unit's first message share it (R36).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Code {
  /// The leading zero bits read.
  zeros: u32,
  /// The bits of the suffix still to read, once the bit of 1 after the leading zero bits is read.
  suffix: Option<u32>,
  /// The bits of the suffix read so far.
  value: u32,
}

impl Code {
  /// Reads the next bit of the code: its value once the bit is its last, after which the next bit starts another
  /// code; malformed at more than 31 leading zero bits, beyond every range that the specification gives a code.
  pub(crate) fn bit(&mut self, bit: bool) -> Result<Option<u32>, Halt> {
    let left = match self.suffix {
      // leadingZeroBits (9-1)
      None if !bit => {
        self.zeros = self.zeros.saturating_add(1);
        return if self.zeros > MAXIMUM_LEADING_ZERO_BITS {
          Err(Halt::Malformed)
        } else {
          Ok(None)
        };
      }
      None => self.zeros,
      Some(left) => {
        self.value = self.value.wrapping_shl(1) | u32::from(bit);
        left.saturating_sub(1)
      }
    };
    self.suffix = Some(left);
    if left > 0 {
      return Ok(None);
    }
    // codeNum = 2^leadingZeroBits − 1 + read_bits( leadingZeroBits ) (9-2), at most 2^32 − 2 with 31 leading zeros
    let code = 1_u32
      .wrapping_shl(self.zeros)
      .wrapping_sub(1)
      .saturating_add(self.value);
    *self = Self::default();
    Ok(Some(code))
  }

  /// The fewest bits that the rest of the code takes, whatever bits come next: the rest of its suffix, or, while its
  /// leading zero bits are read, its bit of 1 and as many bits of suffix as those zero bits.
  pub(crate) fn fewest(&self) -> u32 {
    self.suffix.unwrap_or_else(|| self.zeros.saturating_add(1))
  }

  /// The lengths that the rest of the code may take, whatever bits come next, each with the values that the code may
  /// then have: the rest of its suffix once the bit of 1 after its leading zero bits is read, and before, one length
  /// for each count of leading zero bits from those read to 31 (section 9.1).
  pub(crate) fn lengths(self) -> impl Iterator<Item = Length> {
    let most = if self.suffix.is_some() {
      self.zeros
    } else {
      MAXIMUM_LEADING_ZERO_BITS
    };
    (self.zeros..=most).map(move |zeros| {
      // The leading zero bits and the bit of 1 still to read, then the bits of the suffix.
      let (prefix, suffix) = match self.suffix {
        Some(left) => (0, left),
        None => (zeros.saturating_sub(self.zeros).saturating_add(1), zeros),
      };
      // codeNum = 2^leadingZeroBits − 1 + read_bits( leadingZeroBits ) (9-2), the bits of the suffix read the highest
      let lowest = 1_u32
        .wrapping_shl(zeros)
        .wrapping_sub(1)
        .saturating_add(self.value.wrapping_shl(suffix));
      Length {
        bits: u64::from(prefix.saturating_add(suffix)),
        leading: self
          .suffix
          .is_none()
          .then(|| u64::from(zeros.saturating_sub(self.zeros))),
        suffix: u64::from(suffix),
        lowest,
        highest: lowest.saturating_add(1_u32.wrapping_shl(suffix).wrapping_sub(1)),
      }
    })
  }
}

/// A length that the rest of an Exp-Golomb code may take, with the values that the code may then have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Length {
  /// The bits of the code still to read.
  pub(crate) bits: u64,
  /// The leading zero bits still to read before the bit of 1 that ends them, while the bit is to read.
  pub(crate) leading: Option<u64>,
  /// The bits of the suffix still to read after that bit, whose value is the code's less the lowest.
  pub(crate) suffix: u64,
  /// The lowest value of the code.
  pub(crate) lowest: u32,
  /// The highest value of the code.
  pub(crate) highest: u32,
}

/// Fields that a walk reads bit by bit as it meets the bytes of their unit, each byte once: the first fields of a slice
/// header and the first message of an SEI NAL unit, which share the bits that an emulation prevention byte forces on
/// the next byte (R36).
pub(crate) trait BitFields: Copy {
  /// Reads the next bit of the payload: malformed where it contradicts the syntax.
  fn next_bit(&mut self, bit: bool) -> Result<(), Halt>;

  /// The judgment of the bytes read.
  fn escapes(&self) -> Escapes;

  /// The fields after the bits that the bytes read force on the next byte, with the count of those bits: after an
  /// emulation prevention byte, the six zero bits that the next byte, 0x00 to 0x03, starts with (section 7.4.1), and
  /// none otherwise; none where those zero bits contradict the syntax.
  fn forced(&self) -> Option<(Self, u64)> {
    let mut after = *self;
    if !self.escapes().escaped() {
      return Some((after, 0));
    }
    for _ in 0..ESCAPED_ZERO_BITS {
      after.next_bit(false).ok()?;
    }
    Some((after, u64::from(ESCAPED_ZERO_BITS)))
  }
}

/// The first fields of a slice header, which a walk reads bit by bit as it meets the bytes of the slice's payload, each
/// byte once, whatever the deliveries: the payload's last bit of 1 is its `rbsp_stop_one_bit`, so that the fields hold
/// only once a bit of 1 follows them (the review of revision 223 of plan Phase 4, task 8; R36).
pub(crate) trait SliceHeader: BitFields {
  /// Judges `byte`, the next of the payload, as `Escapes::byte` does.
  fn judge(&mut self, byte: u8) -> Result<bool, Halt>;

  /// Whether every field is read and a bit of 1 followed the last.
  fn holds(&self) -> bool;

  /// The fewest bits that the fields still to read and the bit of 1 after them take, whatever bits come next.
  fn unconstrained_fewest(&self) -> u64;

  /// Reads `byte`, the next of the slice's payload after its NAL unit header: whether the fields hold now; malformed
  /// where an Exp-Golomb code has more than 31 leading zero bits, the six zero bits that an emulation prevention byte
  /// forces on the next byte among them whatever the unit's length (the review of revision 233 of plan Phase 4, task
  /// 8), or where the byte makes a sequence that a NAL unit may not hold.
  fn read(&mut self, byte: u8) -> Result<bool, Halt> {
    // No NAL unit holds 0x000000, 0x000001 or 0x000002, nor 0x000003 before a byte above 0x03, and an
    // emulation_prevention_three_byte belongs to no field, the next byte, 0x00 to 0x03, starting with six zero bits
    // (section 7.4.1).
    if !self.judge(byte)? {
      return self.forced().map(|_| false).ok_or(Halt::Malformed);
    }
    for shift in (0..u8::BITS).rev() {
      self.next_bit(byte.wrapping_shr(shift) & 1 == 1)?;
      if self.holds() {
        return Ok(true);
      }
    }
    Ok(false)
  }

  /// The fewest bits of the payload that the fields still to read and the bit of 1 after them take: the bits that the
  /// bytes read force on the next byte, then those that the fields take whatever bits come next; more than any payload
  /// holds where the forced bits contradict the syntax.
  fn fewest_bits(&self) -> u64 {
    self.forced().map_or(u64::MAX, |(after, forced)| {
      after.unconstrained_fewest().saturating_add(forced)
    })
  }
}

/// Why the reading of a parameter set stopped before its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Halt {
  /// The bits contradict the syntax.
  Malformed,
  /// The bytes ended first, as the end of a stream cuts a unit.
  Ended,
}

/// How the bytes of a parameter set's NAL unit end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ending {
  /// At the unit's end, which its stated length, the next start code or a packet's end shows.
  Whole,
  /// At the unit's end too, where a byte sequence that no NAL unit holds follows them in a byte stream (section 7.4.1),
  /// which makes the unit malformed after its last field.
  Spoiled,
  /// Where the end of a stream cut the unit.
  Cut,
}

/// The payload of a parameter set's NAL unit, read bit by bit.
#[derive(Clone)]
pub(crate) struct Rbsp<'bytes> {
  /// The reader of the payload after the NAL unit header.
  bits: BitReader<'bytes, MostSignificantFirst>,
  /// The bit of the payload's `rbsp_stop_one_bit`, where the unit is whole.
  stop: Option<u64>,
  /// Whether bytes that no NAL unit holds there come after the stop bit's byte, so that the unit is malformed at its
  /// trailing bits.
  spoiled: bool,
}

impl<'bytes> Rbsp<'bytes> {
  /// The payload of `payload`, the NAL unit after its header, whose bytes end as `ending` says.
  pub(crate) fn new(payload: &'bytes [u8], ending: Ending) -> Self {
    let (stop, spoiled) = match ending {
      Ending::Cut => (None, false),
      Ending::Whole | Ending::Spoiled => {
        let (stop, spoiled) = stop_bit(payload);
        (Some(stop), spoiled || ending == Ending::Spoiled)
      }
    };
    Self {
      bits: BitReader::unescaping(payload),
      stop,
      spoiled,
    }
  }

  /// The value of a read, which a whole unit holds before its stop bit.
  fn checked<Value>(&self, result: Result<Value, ReadError>) -> Result<Value, Halt> {
    let value = result.map_err(|error| match error {
      ReadError::Short { .. } if self.stop.is_none() => Halt::Ended,
      ReadError::Short { .. } | ReadError::Invalid => Halt::Malformed,
    })?;
    if self.stop.is_some_and(|stop| self.bits.position() > stop) {
      return Err(Halt::Malformed);
    }
    Ok(value)
  }

  /// A flag, `u(1)`.
  pub(crate) fn flag(&mut self) -> Result<bool, Halt> {
    let bit = self.bits.bit();
    self.checked(bit)
  }

  /// An unsigned field of `width` bits, `u(n)`.
  pub(crate) fn bits<Value: TryFrom<u64>>(&mut self, width: u32) -> Result<Value, Halt> {
    let value = self.bits.bits(width);
    let value = self.checked(value)?;
    Value::try_from(value).map_err(|_| Halt::Malformed)
  }

  /// An unsigned Exp-Golomb code, `ue(v)`: one of more than 31 leading zero bits, beyond every range that the
  /// specification gives one, is malformed (section 9.1).
  pub(crate) fn unsigned(&mut self) -> Result<u32, Halt> {
    let value = self.bits.unsigned_exp_golomb();
    self.checked(value)
  }

  /// A signed Exp-Golomb code, `se(v)` (section 9.1.1).
  pub(crate) fn signed(&mut self) -> Result<i32, Halt> {
    let value = self.bits.signed_exp_golomb();
    self.checked(value)
  }

  /// Whether the bits before the stop bit leave room for `fewest` more bits, the fewest that the rest of the set takes.
  /// No unit holds the `u64::MAX` bits that a layout gives where the fields read contradict a size that the set states,
  /// so that a unit that the end of a stream cut is malformed there too.
  pub(crate) fn room(&self, fewest: u64) -> Result<(), Halt> {
    match self.stop {
      Some(stop) if self.bits.position().saturating_add(fewest) > stop => Err(Halt::Malformed),
      None if fewest == u64::MAX => Err(Halt::Malformed),
      _ => Ok(()),
    }
  }

  /// The bits read so far, without those of emulation prevention bytes.
  pub(crate) fn position(&self) -> u64 {
    self.bits.position()
  }

  /// The bits from the next to the end of its byte, none at the start of one.
  pub(crate) fn unaligned(&self) -> u32 {
    self.bits.remainder().unread()
  }

  /// `more_rbsp_data()`: whether bits of the syntax come before the stop bit; unknown where the end of a stream cut the
  /// unit (section 7.2).
  pub(crate) fn more_data(&self) -> Option<bool> {
    self.stop.map(|stop| self.bits.position() < stop)
  }

  /// Whether the syntax may end here: at the stop bit where the unit's end is known, whatever bytes after it spoil the
  /// unit, and otherwise where `rbsp_trailing_bits()` ends the bytes held.
  pub(crate) fn ends(&self) -> Result<(), Halt> {
    match self.stop {
      Some(stop) if self.bits.position() == stop => Ok(()),
      Some(_) => Err(Halt::Malformed),
      None => self.clone().trailing(),
    }
  }

  /// Whether a set whose last fields are not read may end as its unit does: malformed where bytes that no NAL unit
  /// holds come after the stop bit's byte, whatever those fields are.
  pub(crate) fn deferred(&self) -> Result<(), Halt> {
    if self.spoiled { Err(Halt::Malformed) } else { Ok(()) }
  }

  /// `rbsp_trailing_bits()`: the stop bit and the zero bits to the end of its byte, the last of the payload.
  pub(crate) fn trailing(&mut self) -> Result<(), Halt> {
    if self.stop.is_some() {
      return self.deferred().and_then(|()| self.ends());
    }
    if !self.flag()? {
      return Err(Halt::Malformed);
    }
    let alignment = self.bits.remainder().unread();
    if self.bits::<u8>(alignment)? != 0 {
      return Err(Halt::Malformed);
    }
    match self.bits.bits(u8::BITS) {
      Err(ReadError::Short { .. }) => Ok(()),
      _ => Err(Halt::Malformed),
    }
  }
}

/// The bytes of `payload`, a NAL unit after its header, without its emulation prevention bytes: its RBSP, whose content
/// the comparison of two parameter sets takes byte for byte (section 7.4.1; `api.md` section 11.5). The bytes after a
/// sequence that no NAL unit holds are left out, which makes the unit malformed anyway.
pub(crate) fn content(payload: &[u8]) -> impl Iterator<Item = u8> + '_ {
  let mut bits = BitReader::unescaping(payload);
  std::iter::from_fn(move || bits.bits(u8::BITS).ok().and_then(|byte| u8::try_from(byte).ok()))
}

/// The bit of `payload`'s `rbsp_stop_one_bit`, the last bit of 1 of its well-formed bytes, after the emulation
/// prevention bytes are skipped, and whether bytes follow them that make the unit malformed: zero bytes at its end, or
/// a byte sequence that a NAL unit may not hold (section 7.4.1). A payload without a bit of 1 stops before its first
/// bit.
fn stop_bit(payload: &[u8]) -> (u64, bool) {
  let mut scan = BitReader::unescaping(payload);
  let mut stop = None;
  let mut last = 0_u64;
  let spoiled = loop {
    match scan.bits(u8::BITS) {
      Ok(byte) => {
        last = byte;
        if byte != 0 {
          let bit = scan
            .position()
            .saturating_sub(1)
            .saturating_sub(u64::from(byte.trailing_zeros()));
          stop = Some(bit);
        }
      }
      Err(ReadError::Short { .. }) => break last == 0,
      Err(ReadError::Invalid) => break true,
    }
  };
  stop.map_or((0, true), |stop| (stop, spoiled))
}
