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

//! `ietf-draft-cellar-codec`, section 5.1: what each line of a VobSub index text gives. Lines that begin with "#" are
//! comments; the example of the section gives every other line as a name, a colon and a value, and the draft gives no
//! grammar for the values, so that the frame size and the palette alone are read as its example writes them, and every
//! other line is kept as its name and its value.

use crate::details::vobsub::VobSubValues;
use crate::details::vobsub::constants::{COMMENT, NAME_END, PALETTE, SIZE};
use crate::details::vobsub::lines::{Palette, frame_size, palette};

/// What the lines read so far gave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Index {
  /// The frame size of the first line that states one.
  pub(super) values: VobSubValues,
  /// The palette of the first line that states one.
  pub(super) palette: Option<Palette>,
  /// The other lines with a name.
  pub(super) settings: usize,
  /// Whether a `size` line states no size.
  pub(super) invalid_size: bool,
  /// Whether a `palette` line states no palette.
  pub(super) invalid_palette: bool,
  /// Whether a line was left out.
  pub(super) left_out: bool,
}

impl Index {
  /// Takes the line `bytes`, and gives its name and its value where the index keeps it as text.
  pub(super) fn take<'text>(&mut self, bytes: &'text [u8]) -> Option<(&'text str, &'text str)> {
    let Ok(line) = str::from_utf8(bytes).map(str::trim) else {
      self.left_out = true;
      return None;
    };
    if line.is_empty() || line.starts_with(COMMENT) {
      return None;
    }
    let named = line
      .split_once(NAME_END)
      .map(|(name, value)| (name.trim_end(), value.trim_start()))
      .filter(|(name, _)| !name.is_empty());
    let Some((name, value)) = named else {
      self.left_out = true;
      return None;
    };
    if name == SIZE && self.values.frame_width.is_none() {
      if let Some((width, height)) = frame_size(value) {
        (self.values.frame_width, self.values.frame_height) = (Some(width), Some(height)); // size
        return None;
      }
      self.invalid_size = true;
    }
    if name == PALETTE && self.palette.is_none() {
      self.palette = palette(value); // palette
      if self.palette.is_some() {
        return None;
      }
      self.invalid_palette = true;
    }
    self.settings = self.settings.saturating_add(1);
    Some((name, value))
  }

  /// Whether any line gave something.
  pub(super) fn holds_lines(&self) -> bool {
    self.values.frame_width.is_some() || self.palette.is_some() || self.settings > 0
  }
}
