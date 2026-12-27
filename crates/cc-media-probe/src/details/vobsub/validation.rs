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

//! `ietf-draft-cellar-codec`, section 5.1: what the lines of a VobSub index text can hold. Any line may be absent, but
//! a text without a line that has a name is no index, and one that is cut gives none, so that an index with a line was
//! read whole. The first line that states a size, or a palette, gives the field, so that none is kept as text without
//! it.

use super::constants::{COLOR_BYTES, COMMENT, LINE_ENDS, NAME_END, PALETTE, PALETTE_COLORS, SIZE};
use super::lines;
use super::{VobSubSetting, VobSubSettingValues, VobSubValues};
use crate::details::Shape;

/// The shape of an index's frame size, palette and other lines.
pub(super) fn shape(values: &VobSubValues, palette: &[[u8; COLOR_BYTES]], settings: &[VobSubSetting]) -> Shape {
  let has_size = values.frame_width.is_some();
  let read = settings.iter().all(|line| setting(line.fields()) == Shape::Complete);
  let gives_a_field = settings.iter().any(|line| match (line.name(), line.value()) {
    (Some(SIZE), Some(value)) => !has_size && lines::frame_size(value).is_some(),
    (Some(PALETTE), Some(value)) => palette.is_empty() && lines::palette(value).is_some(),
    _ => false,
  });
  if has_size != values.frame_height.is_some()
    || !read
    || gives_a_field
    || !(palette.is_empty() || palette.len() == PALETTE_COLORS)
  {
    Shape::Invalid
  } else if !has_size && palette.is_empty() && settings.is_empty() {
    Shape::Empty
  } else {
    Shape::Frame {
      partial: false,
      forbidden: false,
    }
  }
}

/// The shape of one line: a name that begins no comment, and a value where the line has one, both on one line.
pub(super) fn setting(values: &VobSubSettingValues) -> Shape {
  let trimmed = |text: &str| !text.is_empty() && text.trim() == text && !text.contains(LINE_ENDS);
  let name = values
    .name
    .as_deref()
    .is_some_and(|name| trimmed(name) && !name.starts_with(COMMENT) && !name.contains(NAME_END));
  if name && values.value.as_deref().is_none_or(trimmed) {
    Shape::Complete
  } else {
    Shape::Invalid
  }
}
