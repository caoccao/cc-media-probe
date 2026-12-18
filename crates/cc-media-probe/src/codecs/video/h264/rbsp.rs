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

//! ITU-T H.264, sections 7.2, 7.3.1, 7.3.2.11, 7.4.1 and 9.1: the raw byte sequence payload of a parameter set's NAL
//! unit, read bit by bit with each `emulation_prevention_three_byte` skipped and the byte sequences that a NAL unit may
//! not hold refused, by the bit reader that detection shares. A unit whose end is known, by its stated length, the
//! next start code or a packet's end, ends its syntax at its `rbsp_stop_one_bit`, the last bit of 1 of its payload,
//! whose byte is the last: a field that the bits before it cannot hold, or that leaves fewer bits than the rest of
//! the set takes at its fewest, makes the set malformed where it is read (plan section 7.4, "Malformed"). A unit whose
//! well-formed bytes end before its own end, at zero bytes that end it or at a byte sequence that no NAL unit holds,
//! takes the last bit of 1 before them as its stop bit, so that the fields before them are kept, and is malformed at
//! its trailing bits (the review of revision 215 of plan Phase 4, task 8). A unit that the end of a stream cut keeps
//! the fields that its bytes hold, since running out of bytes is never malformed.

use super::constants::{SCALING_MODULUS, SCALING_START};
use crate::utilities::{BitReader, MostSignificantFirst, ReadError};

/// Why the reading of a parameter set stopped before its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Halt {
  /// The bits contradict the syntax.
  Malformed,
  /// The bytes ended first, as the end of a stream cuts a unit.
  Ended,
}

/// How the bytes of a parameter set's NAL unit end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ending {
  /// At the unit's end, which its stated length, the next start code or a packet's end shows.
  Whole,
  /// At the unit's end too, where a byte sequence that no NAL unit holds follows them in a byte stream (section 7.4.1),
  /// which makes the unit malformed after its last field.
  Spoiled,
  /// Where the end of a stream cut the unit.
  Cut,
}

/// The payload of a parameter set's NAL unit, read bit by bit.
pub(super) struct Rbsp<'bytes> {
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
  pub(super) fn new(payload: &'bytes [u8], ending: Ending) -> Self {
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
  pub(super) fn flag(&mut self) -> Result<bool, Halt> {
    let bit = self.bits.bit();
    self.checked(bit)
  }

  /// An unsigned field of `width` bits, `u(n)`.
  pub(super) fn bits<Value: TryFrom<u64>>(&mut self, width: u32) -> Result<Value, Halt> {
    let value = self.bits.bits(width);
    let value = self.checked(value)?;
    Value::try_from(value).map_err(|_| Halt::Malformed)
  }

  /// An unsigned Exp-Golomb code, `ue(v)`: one of more than 31 leading zero bits, beyond every range that the
  /// specification gives one, is malformed (section 9.1).
  pub(super) fn unsigned(&mut self) -> Result<u32, Halt> {
    let value = self.bits.unsigned_exp_golomb();
    self.checked(value)
  }

  /// A signed Exp-Golomb code, `se(v)` (section 9.1.1).
  pub(super) fn signed(&mut self) -> Result<i32, Halt> {
    let value = self.bits.signed_exp_golomb();
    self.checked(value)
  }

  /// Whether the bits before the stop bit leave room for `fewest` more bits, the fewest that the rest of the set takes.
  pub(super) fn room(&self, fewest: u64) -> Result<(), Halt> {
    match self.stop {
      Some(stop) if self.bits.position().saturating_add(fewest) > stop => Err(Halt::Malformed),
      _ => Ok(()),
    }
  }

  /// `more_rbsp_data()`: whether bits of the syntax come before the stop bit; unknown where the end of a stream cut the
  /// unit (section 7.2).
  pub(super) fn more_data(&self) -> Option<bool> {
    self.stop.map(|stop| self.bits.position() < stop)
  }

  /// `rbsp_trailing_bits()`: the stop bit and the zero bits to the end of its byte, the last of the payload.
  pub(super) fn trailing(&mut self) -> Result<(), Halt> {
    if let Some(stop) = self.stop {
      return if self.bits.position() == stop && !self.spoiled {
        Ok(())
      } else {
        Err(Halt::Malformed)
      };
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

  /// Passes over `scaling_list( )` of `size` entries (section 7.3.2.1.1.1), each `delta_scale` read until one makes
  /// `nextScale` 0.
  pub(super) fn scaling_list(&mut self, size: usize) -> Result<(), Halt> {
    let mut last: i64 = SCALING_START;
    let mut next = last;
    for _ in 0..size {
      if next != 0 {
        let delta = i64::from(self.signed()?);
        next = last.saturating_add(delta).rem_euclid(SCALING_MODULUS);
      }
      if next != 0 {
        last = next;
      }
    }
    Ok(())
  }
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
