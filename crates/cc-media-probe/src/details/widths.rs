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

//! The values that a field of a codec header can have by itself: as many bits as its syntax element, and those that an
//! Exp-Golomb code gives. It is all that the reader of the form asks of such a field (JSON guide section 8). How the
//! fields stand together is for `Shape`.

/// Whether a stored quantity fits its unsigned field, narrower than its Rust representation.
pub(crate) fn fits_width(value: Option<impl Into<u64>>, width: u32) -> bool {
  value.is_none_or(|value| value.into().checked_shr(width).unwrap_or_default() == 0)
}

/// Whether no value is the one that an Exp-Golomb code within 31 leading zero bits never gives (ITU-T H.264 section
/// 9.1): `u32::MAX` for a `ue(v)`, `i32::MIN` for an `se(v)`.
pub(crate) fn codes_fit(unsigned: &[Option<u32>], signed: &[Option<i32>]) -> bool {
  !unsigned.contains(&Some(u32::MAX)) && !signed.contains(&Some(i32::MIN))
}

/// Whether the position `index`, where one is given, is that of one of `entries`.
#[cfg(feature = "serde")]
pub(crate) fn names_an_entry<Entry>(index: Option<u32>, entries: &[Entry]) -> bool {
  index.is_none_or(|index| usize::try_from(index).is_ok_and(|index| index < entries.len()))
}

/// Whether each field of `$values` that is named fits the bits beside it.
macro_rules! fields_fit {
  ($values:expr, { $($field:ident: $width:expr),+ $(,)? }) => {
    $($crate::details::widths::fits_width($values.$field, $width))&&+
  };
}

pub(crate) use fields_fit;
