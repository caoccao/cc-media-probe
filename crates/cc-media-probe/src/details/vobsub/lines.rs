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

//! `ietf-draft-cellar-codec`, section 5.1: what the value of a `size` and of a `palette` line of a VobSub index text
//! states, as the section's example writes them, for the reader of the index and for the rules of its details, which
//! keep no such line as text where it gives a field.

use super::constants::{COLOR_BYTES, COLOR_DIGITS, COLOR_SEPARATOR, DIMENSIONS_SEPARATOR, PALETTE_COLORS};
use crate::utilities::decode_bytes;

/// The colors of a palette, each red, green and blue.
pub(crate) type Palette = [[u8; COLOR_BYTES]; PALETTE_COLORS];

/// The width and the height of a `size` line, such as `720x480`.
pub(crate) fn frame_size(value: &str) -> Option<(u32, u32)> {
  let (width, height) = value.split_once(DIMENSIONS_SEPARATOR)?;
  let dimension = |text: &str| {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| text.parse().ok()).flatten()
  };
  dimension(width).zip(dimension(height))
}

/// The colors of a `palette` line, 16 of six hexadecimal digits each. A text of another length is no color, whatever it
/// holds, so that no more than a color's digits are ever copied.
pub(crate) fn palette(value: &str) -> Option<Palette> {
  let mut colors = Palette::default();
  let mut texts = value.split(COLOR_SEPARATOR).map(str::trim);
  for color in &mut colors {
    let digits = texts.next().filter(|text| text.len() == COLOR_DIGITS)?;
    *color = decode_bytes(&digits.to_ascii_lowercase())?.try_into().ok()?;
  }
  texts.next().is_none().then_some(colors)
}
