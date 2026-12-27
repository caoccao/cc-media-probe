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
//! that is not stored or stored without data (sections 6.1 and 11.1.19).

use super::constants::{LONGEST_NUMBER, PRINTABLE, SEGMENT_IDENTIFIER_LENGTH, SINGLE_PRECISION_LENGTH};
use super::header::big_endian;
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
  if let Some(default) = definition.default.filter(|_| data.is_empty()) {
    return Ok(default.into());
  }
  let value = match definition.element_type {
    ElementType::Unsigned => Value::Unsigned(big_endian(number(data)?)),
    ElementType::Signed => Value::Signed(signed(number(data)?)),
    ElementType::Date => match data.len() {
      0 | LONGEST_NUMBER => Value::Signed(signed(data)),
      _ => return Err(ValueFault::Length),
    },
    ElementType::Float => Value::Float(match data.len() {
      0 | LONGEST_NUMBER => double(big_endian(data)),
      SINGLE_PRECISION_LENGTH => FloatingPointValue::from_bits(big_endian(data), FloatingPointWidth::Single),
      _ => return Err(ValueFault::Length),
    }),
    ElementType::Text => Value::Text(
      Some(before_null(data))
        .filter(|text| text.iter().all(|byte| PRINTABLE.contains(byte)))
        .and_then(|text| std::str::from_utf8(text).ok())
        .ok_or(ValueFault::Characters)?,
    ),
    ElementType::UnicodeText => {
      Value::Text(std::str::from_utf8(before_null(data)).map_err(|_| ValueFault::Characters)?)
    }
    ElementType::Master | ElementType::Binary => Value::Binary(data),
  };
  allowed(definition.allowed_as(standing), &value, data.len()).map(|()| value)
}

/// The data of an integer, of at most 8 bytes (sections 7.1 and 7.2).
fn number(data: &[u8]) -> Result<&[u8], ValueFault> {
  Some(data)
    .filter(|data| data.len() <= LONGEST_NUMBER)
    .ok_or(ValueFault::Length)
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
fn before_null(data: &[u8]) -> &[u8] {
  data.split(|byte| *byte == NULL_OCTET).next().unwrap_or_default()
}

/// Whether the row allows `value`, read from `length` bytes. No bound holds a number that is none.
fn allowed(allowed: Allowed, value: &Value, length: usize) -> Result<(), ValueFault> {
  let (fits, fault) = match (allowed, value) {
    (Allowed::Length(expected), _) => (widen(length) == expected, ValueFault::Length),
    (Allowed::NotEmpty, _) => (length > 0, ValueFault::Length),
    (Allowed::SegmentIdentifier, _) if length != SEGMENT_IDENTIFIER_LENGTH => (false, ValueFault::Length),
    (Allowed::SegmentIdentifier, Value::Binary(data)) => (data.iter().any(|byte| *byte != 0), ValueFault::Range),
    (Allowed::Integers(least, most), Value::Unsigned(value)) => ((least..=most).contains(value), ValueFault::Range),
    (Allowed::OneOf(values), Value::Unsigned(value)) => (values.contains(value), ValueFault::Range),
    (Allowed::Floats(least, most), Value::Float(value)) => {
      ((least..=most).contains(&value.to_f64()), ValueFault::Range)
    }
    (Allowed::Positive, Value::Float(value)) => (value.to_f64() > 0.0, ValueFault::Range),
    _ => (true, ValueFault::Range),
  };
  if fits { Ok(()) } else { Err(fault) }
}
