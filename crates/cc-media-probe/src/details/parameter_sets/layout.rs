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

//! The walk over a parameter set's fields in their order, along the branch of the syntax that its values take, each
//! with the fewest bits that it can take and whether it was read, which each codec's `layout` gives and which the
//! reader and the rules of the details share (R36): a value not read takes the branch of the fewest bits, so that the
//! fields after the last one read give the fewest bits that the rest of the set can take, which the bits before its
//! `rbsp_stop_one_bit` must hold (plan section 7.4, "Malformed"), and the rules check the fields read in their order
//! (consistency check, sections 8.11 to 8.13).

use super::constants::{FEWEST_CODE_BITS, LARGEST_SUBLAYERS_MINUS_ONE, SUBLAYER_COUNT_BITS};

/// What a field of a walk is to the details.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
  /// A field that the details keep.
  Kept,
  /// A field that the details keep and that the set may end before, as those that `more_rbsp_data()` announces.
  Optional,
  /// A run that the details pass over, which counts as read once the kept field after it is.
  Run,
}

/// What a field's value is to its reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Value {
  /// One that its syntax element holds, or none.
  Read,
  /// One that its syntax element holds, and beyond what the reader's storage and loops do, so that the set is malformed
  /// there and no field after it is read.
  Stopping,
  /// One that no reader gives, since its syntax element does not hold it.
  Impossible,
}

/// One field of a parameter set along the branch that its values take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Item {
  /// Whether the branch reads it.
  pub(crate) taken: bool,
  /// Whether it was read; a run's is unknown, and false.
  pub(crate) present: bool,
  /// What it is to the details.
  pub(crate) role: Role,
  /// The fewest bits that it takes on the branch.
  pub(crate) fewest: u64,
  /// What its value, where it was read, is to its reader.
  pub(crate) value: Value,
}

/// The fields that a walk visits.
pub(crate) struct Walk<'visit> {
  /// Takes each field in its order.
  pub(crate) visit: &'visit mut dyn FnMut(Item),
}

/// What `value`, a field of `width` bits beyond whose value `most` its reader stops, is to that reader.
fn number_kind(width: u32, value: Option<u64>, most: u64) -> Value {
  match value {
    Some(value) if value.checked_shr(width).unwrap_or_default() != 0 => Value::Impossible,
    Some(value) if value > most => Value::Stopping,
    _ => Value::Read,
  }
}

impl Walk<'_> {
  /// A field of `role` and of `bits` bits, which the branch reads where `taken`.
  pub(crate) fn item(&mut self, role: Role, taken: bool, bits: u64, present: bool) {
    self.judged(role, taken, bits, present, Value::Read);
  }

  /// A field as `item` visits it, whose value is one of `value`.
  pub(crate) fn judged(&mut self, role: Role, taken: bool, bits: u64, present: bool, value: Value) {
    let fewest = if taken { bits } else { 0 };
    (self.visit)(Item {
      taken,
      present,
      role,
      fewest,
      value,
    });
  }

  /// A kept flag, which the branch reads where `taken`: whether it is set.
  pub(crate) fn flag(&mut self, taken: bool, value: Option<bool>) -> bool {
    self.field(taken, 1, value.is_some());
    taken && value == Some(true)
  }

  /// A kept unsigned Exp-Golomb code, which the branch reads where `taken`: its value where it was read.
  pub(crate) fn code(&mut self, taken: bool, value: Option<u32>) -> Option<u32> {
    self.count(taken, value, u32::MAX)
  }

  /// A kept code as `code` visits it, beyond whose value `most` its reader stops.
  pub(crate) fn count(&mut self, taken: bool, value: Option<u32>, most: u32) -> Option<u32> {
    let kind = match value {
      Some(u32::MAX) => Value::Impossible,
      Some(value) if value > most => Value::Stopping,
      _ => Value::Read,
    };
    self.judged(Role::Kept, taken, FEWEST_CODE_BITS, value.is_some(), kind);
    value.filter(|_| taken)
  }

  /// A kept field of `width` bits, which the branch reads where `taken`: its value where it was read.
  pub(crate) fn number<Number: Copy + Into<u64>>(
    &mut self,
    taken: bool,
    width: u32,
    value: Option<Number>,
  ) -> Option<u64> {
    self.number_within(taken, width, value, u64::MAX)
  }

  /// A kept field as `number` visits it, beyond whose value `most` its reader stops.
  pub(crate) fn number_within<Number: Copy + Into<u64>>(
    &mut self,
    taken: bool,
    width: u32,
    value: Option<Number>,
    most: u64,
  ) -> Option<u64> {
    let value = value.map(Into::into);
    let kind = number_kind(width, value, most);
    self.judged(Role::Kept, taken, bits(width), value.is_some(), kind);
    value.filter(|_| taken)
  }

  /// The temporal sublayers less 1 of a set that states `value` of them, beyond 6 of which its reader stops.
  pub(crate) fn sublayers(&mut self, value: Option<u8>) -> u32 {
    self.number_within(true, SUBLAYER_COUNT_BITS, value, LARGEST_SUBLAYERS_MINUS_ONE.into());
    value.map_or_default(u32::from)
  }

  /// Two kept fields of `width` bits each whose bits alternate, which the branch reads where `taken`: a reader keeps
  /// both once it read the last bit of either, so that no reader gives one alone.
  pub(crate) fn pair<Number: Copy + Into<u64>>(
    &mut self,
    taken: bool,
    width: u32,
    first: Option<Number>,
    second: Option<Number>,
  ) {
    let alone = first.is_some() != second.is_some();
    for value in [first, second] {
      let kind = if alone {
        Value::Impossible
      } else {
        number_kind(width, value.map(Into::into), u64::MAX)
      };
      self.judged(Role::Kept, taken, bits(width), value.is_some(), kind);
    }
  }

  /// A kept field of `bits` bits, which the branch reads where `taken`.
  pub(crate) fn field(&mut self, taken: bool, bits: u64, present: bool) {
    self.item(Role::Kept, taken, bits, present);
  }

  /// A kept field that decides the branch: its value where it was read.
  pub(crate) fn value<Value: Copy>(&mut self, taken: bool, bits: u64, value: Option<Value>) -> Option<Value> {
    self.field(taken, bits, value.is_some());
    value.filter(|_| taken)
  }

  /// A run of `bits` bits that the details pass over, which the branch reads where `taken`.
  pub(crate) fn run(&mut self, taken: bool, bits: u64) {
    self.item(Role::Run, taken, bits, false);
  }

  /// A kept field of one bit that `more_rbsp_data()` announces, so the set may end before it.
  pub(crate) fn optional(&mut self, present: bool) {
    self.item(Role::Optional, true, 0, present);
  }
}

/// The bits of a field of `width` bits.
pub(crate) fn bits(width: u32) -> u64 {
  u64::from(width)
}

/// The fewest bits that the fields of a walk not read take, a run passed over counting as read once the kept field
/// after it is.
#[cfg(any(fuzzing, cc_media_probe_repository))]
#[derive(Default)]
struct Fewest {
  /// The bits of the fields not read so far.
  total: u64,
  /// The bits of the runs since the last kept field.
  pending: u64,
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl Fewest {
  /// Counts `item`; a field that the branch does not read takes no bit and decides nothing of the runs before it.
  fn visit(&mut self, item: Item) {
    if !item.taken {
      return;
    }
    if item.role == Role::Run {
      self.pending = self.pending.saturating_add(item.fewest);
    } else if item.present {
      self.pending = 0;
    } else {
      self.total = self.total.saturating_add(self.pending).saturating_add(item.fewest);
      self.pending = 0;
    }
  }

  /// The fewest bits of the fields not read.
  fn total(&self) -> u64 {
    self.total.saturating_add(self.pending)
  }
}

/// The fewest bits that the fields not read of the walk `items` take.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) fn fewest_bits(items: impl FnOnce(&mut dyn FnMut(Item))) -> u64 {
  let mut fewest = Fewest::default();
  items(&mut |item| fewest.visit(item));
  fewest.total()
}
