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

//! The fields of a parameter set of ITU-T H.264, ITU-T H.265 or ITU-T H.266 (section 7.3.2 of each) as they are read,
//! which the readers of every kind of set share (R36): each value is kept where its slot puts it, and then the bits before
//! the payload's stop bit must hold the fewest that the fields not read take along the set's branch
//! (`details::parameter_sets::layout`; plan section 7.4, "Malformed").

use super::rbsp::{Halt, Rbsp};
use crate::details::parameter_sets::Decimal;
use crate::details::parameter_sets::constants::{LARGEST_SUBLAYERS_MINUS_ONE, SUBLAYER_COUNT_BITS};

/// The fields of a parameter set as they are read, with the payload that they come from.
pub(crate) struct Reading<'reading, 'bytes, Fields> {
  /// The payload.
  pub(crate) rbsp: &'reading mut Rbsp<'bytes>,
  /// The fields read so far.
  pub(crate) fields: &'reading mut Fields,
  /// The fewest bits that the fields of a record not read take.
  pub(crate) fewest: &'reading dyn Fn(&Fields) -> u64,
}

/// Reads the set of `rbsp` with `read` and gives `take` its fields, all of them or those that its bytes or its fault
/// let it have.
pub(crate) fn read_fields<Fields: Default>(
  mut rbsp: Rbsp<'_>,
  read: impl FnOnce(&mut Rbsp<'_>, &mut Fields) -> Result<(), Halt>,
  take: impl FnOnce(Fields),
) -> Result<(), Halt> {
  let mut fields = Fields::default();
  let result = read(&mut rbsp, &mut fields);
  take(fields);
  result
}

impl<Fields> Reading<'_, '_, Fields> {
  /// Whether the bits before the stop bit hold the fewest that the fields not read take.
  pub(crate) fn room(&self) -> Result<(), Halt> {
    self.rbsp.room((self.fewest)(self.fields))
  }

  /// Keeps `value` where `slot` puts it.
  fn kept<Value: Copy>(&mut self, value: Value, slot: fn(&mut Fields) -> &mut Option<Value>) -> Result<Value, Halt> {
    *slot(self.fields) = Some(value);
    self.room().map(|()| value)
  }

  /// A flag, kept where `slot` puts it.
  pub(crate) fn flag(&mut self, slot: fn(&mut Fields) -> &mut Option<bool>) -> Result<bool, Halt> {
    let value = self.rbsp.flag()?;
    self.kept(value, slot)
  }

  /// A field of `width` bits, kept where `slot` puts it.
  pub(crate) fn bits<Value: TryFrom<u64> + Copy>(
    &mut self,
    width: u32,
    slot: fn(&mut Fields) -> &mut Option<Value>,
  ) -> Result<Value, Halt> {
    let value = self.rbsp.bits(width)?;
    self.kept(value, slot)
  }

  /// A `ue(v)`, kept where `slot` puts it.
  pub(crate) fn unsigned(&mut self, slot: fn(&mut Fields) -> &mut Option<u32>) -> Result<u32, Halt> {
    let value = self.rbsp.unsigned()?;
    self.kept(value, slot)
  }

  /// The temporal sublayers of a set less 1, kept where `slot` puts them, malformed beyond 6.
  pub(crate) fn sublayers(&mut self, slot: fn(&mut Fields) -> &mut Option<u8>) -> Result<u8, Halt> {
    let value = self.bits(SUBLAYER_COUNT_BITS, slot)?;
    Some(value)
      .filter(|&value| value <= LARGEST_SUBLAYERS_MINUS_ONE)
      .ok_or(Halt::Malformed)
  }

  /// An `se(v)`, kept where `slot` puts it.
  pub(crate) fn signed(&mut self, slot: fn(&mut Fields) -> &mut Option<i32>) -> Result<i32, Halt> {
    let value = self.rbsp.signed()?;
    self.kept(value, slot)
  }

  /// A `ue(v)` that identifies a set, kept where `slot` puts it.
  pub(crate) fn identifier(&mut self, slot: fn(&mut Fields) -> &mut Option<Decimal<u32>>) -> Result<u32, Halt> {
    let value = self.rbsp.unsigned()?;
    self.kept(Decimal(value), slot).map(|identifier| identifier.0)
  }
}
