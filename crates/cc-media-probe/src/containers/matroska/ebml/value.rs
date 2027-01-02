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

//! The value of an element's data, by its row of the schema (RFC 8794, sections 6.1, 7 and 13).
//!
//! A value that the specification forbids is a fault of that element alone: its header is intact, so the walk goes on,
//! and what reads the element reports the fault and gives no value, never the default, which stands for an element
//! that is not stored or stored without data (sections 6.1 and 11.1.19). The details of a report keep what was stored
//! (`stored_value`; plan Phase 5, task 1).

use super::constants::{
  BIT_RULE, DATE_LENGTH_RULE, DECODED_RULE, FLOAT_LENGTH_RULE, INTEGER_LENGTH_RULE, LENGTH_RULE, LONGEST_NUMBER,
  NAME_RULE, NOT_EMPTY_RULE, NOT_ZERO_RULE, POSITIVE_RULE, PRINTABLE, PRINTABLE_RULE, RANGE_RULE,
  SEGMENT_IDENTIFIER_LENGTH, SINGLE_PRECISION_LENGTH,
};
use super::header::big_endian;
use crate::containers::matroska::schema::constants::NOT_ZERO;
use crate::containers::matroska::schema::{Allowed, DefaultValue, Definition, Derivation, ElementType, Standing};
use crate::model::{FloatingPointValue, FloatingPointWidth};
use crate::utilities::ebml::NULL_OCTET;
use crate::utilities::widen;

/// The value of an element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value<'data> {
  /// An unsigned integer.
  Unsigned(u64),
  /// A signed integer, or a date, in nanoseconds since the start of 2001, UTC.
  Signed(i64),
  /// A floating-point number, as stored.
  Float(FloatingPointValue),
  /// A text, without what follows its first null octet.
  Text(&'data str),
  /// Bytes.
  Binary(&'data [u8]),
  /// The value that follows from other elements, of an element whose default does and that is stored without data. What
  /// reads the parent has those elements and gives it, as it does where the element is not stored.
  Derived(Derivation),
}

/// Why an element's data give no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ValueFault {
  /// Their length is none of the type's or not the one that the row asks for.
  Length,
  /// They hold bytes that the text cannot.
  Characters,
  /// The value is none that the row allows.
  Range,
  /// The row allows the value, and no block can name a track by it (RFC 9559, section 10).
  Name,
}

impl ValueFault {
  /// The rule that a value breaks by this fault, of the element of `definition` where it stands so, for the warning
  /// that names the element. A length that no number has breaks the rule of the type, and any other that of the row,
  /// since no row gives a number a length of its own.
  pub(in crate::containers::matroska) fn broken_rule(
    self,
    definition: &Definition,
    standing: Standing,
  ) -> &'static str {
    match (self, definition.element_type, definition.allowed_as(standing)) {
      (Self::Characters, ElementType::UnicodeText, _) => DECODED_RULE,
      (Self::Characters, ..) => PRINTABLE_RULE,
      (Self::Length, ElementType::Unsigned | ElementType::Signed, _) => INTEGER_LENGTH_RULE,
      (Self::Length, ElementType::Float, _) => FLOAT_LENGTH_RULE,
      (Self::Length, ElementType::Date, _) => DATE_LENGTH_RULE,
      (Self::Length, _, Allowed::NotEmpty) => NOT_EMPTY_RULE,
      (Self::Length, ..) => LENGTH_RULE,
      (Self::Range, _, NOT_ZERO) => NOT_ZERO_RULE,
      (Self::Range, _, Allowed::Positive) => POSITIVE_RULE,
      (Self::Range, _, Allowed::SegmentIdentifier) => BIT_RULE,
      (Self::Range, ..) => RANGE_RULE,
      (Self::Name, ..) => NAME_RULE,
    }
  }
}

impl<'data> From<DefaultValue> for Value<'data> {
  fn from(default: DefaultValue) -> Value<'data> {
    match default {
      DefaultValue::Unsigned(value) => Value::Unsigned(value),
      DefaultValue::Signed(value) => Value::Signed(value),
      DefaultValue::Float(value) => Value::Float(double(value.to_bits())),
      DefaultValue::Text(value) => Value::Text(value),
      DefaultValue::Derived(derivation) => Value::Derived(derivation),
    }
  }
}

/// The floating-point number of double precision with those bits.
fn double(bits: u64) -> FloatingPointValue {
  FloatingPointValue::from_bits(bits, FloatingPointWidth::Double)
}

/// Whether data of `length` bytes can give the element of `definition` a value, where it stands so: what its header
/// alone tells, so that a walk holds no data that give none.
pub(in crate::containers::matroska) fn can_hold(definition: &Definition, standing: Standing, length: u64) -> bool {
  let longest = widen(LONGEST_NUMBER);
  let fits_type = match definition.element_type {
    // Sections 7.1 and 7.2.
    ElementType::Unsigned | ElementType::Signed => length <= longest,
    // Section 7.6.
    ElementType::Date => length == 0 || length == longest,
    // Section 7.3.
    ElementType::Float => length == 0 || length == widen(SINGLE_PRECISION_LENGTH) || length == longest,
    ElementType::Text | ElementType::UnicodeText | ElementType::Master | ElementType::Binary => true,
  };
  let fits_row = match definition.allowed_as(standing) {
    Allowed::Length(expected) => length == expected,
    Allowed::SegmentIdentifier => length == widen(SEGMENT_IDENTIFIER_LENGTH),
    Allowed::NotEmpty => length > 0,
    _ => true,
  };
  fits_type && (fits_row || (length == 0 && definition.default.is_some()))
}

/// The value that `data` give the element of `definition`, which is no master element, where it stands so. Data without
/// a byte give the default or, without one, 0, an empty text or no bytes (section 6.1).
///
/// # Errors
///
/// How the data break the type or the row, by the values of the document's version.
pub(crate) fn read_value<'data>(
  definition: &Definition,
  standing: Standing,
  data: &'data [u8],
) -> Result<Value<'data>, ValueFault> {
  if !can_hold(definition, standing, widen(data.len())) {
    return Err(ValueFault::Length);
  }
  if let Some(default) = definition.default.filter(|_| data.is_empty()) {
    return Ok(default.into());
  }
  let value = match definition.element_type {
    ElementType::Text => Value::Text(
      Some(before_null(data))
        .filter(|text| text.iter().all(|byte| PRINTABLE.contains(byte)))
        .and_then(|text| std::str::from_utf8(text).ok())
        .ok_or(ValueFault::Characters)?,
    ),
    ElementType::UnicodeText => {
      Value::Text(std::str::from_utf8(before_null(data)).map_err(|_| ValueFault::Characters)?)
    }
    _ => stored_value(definition, data).ok_or(ValueFault::Length)?,
  };
  if allowed(definition.allowed_as(standing), &value) {
    Ok(value)
  } else {
    Err(ValueFault::Range)
  }
}

/// What `data` store in the element of `definition`, whether or not the element can have that value: a number by the
/// type, and anything else as its bytes, a text too, since those can be none. A number of a length that its type does
/// not have is none.
pub(in crate::containers::matroska) fn stored_value<'data>(
  definition: &Definition,
  data: &'data [u8],
) -> Option<Value<'data>> {
  Some(match definition.element_type {
    ElementType::Unsigned => Value::Unsigned(big_endian(data)),
    ElementType::Signed | ElementType::Date => Value::Signed(signed(data)),
    ElementType::Float => Value::Float(stored_float(data)?),
    ElementType::Text | ElementType::UnicodeText | ElementType::Master | ElementType::Binary => Value::Binary(data),
  })
}

/// The original bits before applying the field's range (RFC 8794 section 7.3).
fn stored_float(data: &[u8]) -> Option<FloatingPointValue> {
  match data.len() {
    0 | LONGEST_NUMBER => Some(double(big_endian(data))),
    SINGLE_PRECISION_LENGTH => Some(FloatingPointValue::from_bits(
      big_endian(data),
      FloatingPointWidth::Single,
    )),
    _ => None,
  }
}

/// The value of `data`, at most 8 bytes, in two's complement, the leftmost bit the sign (section 7.1).
fn signed(data: &[u8]) -> i64 {
  let bits = u32::try_from(LONGEST_NUMBER.saturating_sub(data.len()))
    .unwrap_or_default()
    .saturating_mul(u8::BITS);
  let raised = big_endian(data).checked_shl(bits).unwrap_or_default();
  raised.cast_signed().checked_shr(bits).unwrap_or_default()
}

/// The text of `data`, which ends at its first null octet (section 13).
pub(in crate::containers::matroska) fn before_null(data: &[u8]) -> &[u8] {
  data.split(|byte| *byte == NULL_OCTET).next().unwrap_or_default()
}

/// Whether the row allows `value`, whose length it allows (`can_hold`). No bound holds a number that is none.
fn allowed(allowed: Allowed, value: &Value) -> bool {
  match (allowed, value) {
    (Allowed::SegmentIdentifier, Value::Binary(data)) => data.iter().any(|byte| *byte != 0),
    (Allowed::Integers(least, most), Value::Unsigned(value)) => (least..=most).contains(value),
    (Allowed::OneOf(values), Value::Unsigned(value)) => values.contains(value),
    (Allowed::Floats(least, most), Value::Float(value)) => (least..=most).contains(&value.to_f64()),
    (Allowed::Positive, Value::Float(value)) => value.to_f64().is_finite() && value.to_f64() > 0.0,
    _ => true,
  }
}
