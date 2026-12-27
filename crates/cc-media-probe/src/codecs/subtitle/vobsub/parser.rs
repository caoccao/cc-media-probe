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

//! `ietf-draft-cellar-codec`, section 5.1: the reader of a VobSub index text, as Matroska's private data holds it
//! without its comments, its languages and its timestamps. A text states no length of its own, so it is read once it
//! is held to its end (`Record::text`), and one that is cut gives nothing. A text that holds no line with a name is no
//! index, and malformed.

use super::constants::CHARGE;
use super::index::Index;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Fields, Record, Stop, reserved};
use crate::codecs::subtitle::lines::Lines;
use crate::details::vobsub::VobSubSettingValues;
use crate::details::{CodecDetails, VobSubDetails, VobSubSetting};
use crate::input::Budget;

/// What the reader of a VobSub index text established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct VobSubHeader {
  /// What the lines gave.
  pub(super) index: Index,
  /// The bytes of the text, which the details read again.
  read: usize,
}

impl Fields for VobSubHeader {
  type Format = ();
  const CHARGE: usize = CHARGE;

  fn has_fields(&self) -> bool {
    self.index.holds_lines()
  }

  fn read(&mut self, (): (), record: &mut Record<'_>) -> Result<(), Stop> {
    let (text, whole) = record.text()?;
    if !whole {
      return Err(record.more());
    }
    for line in Lines::new(text, whole, 0) {
      self.index.take(line.bytes);
    }
    self.read = text.len();
    if self.index.holds_lines() {
      Ok(())
    } else {
      Err(Stop::Malformed)
    }
  }
}

impl BuildDetails for VobSubHeader {
  /// The lines, read again from the text.
  fn details(&self, bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let colors = self.index.palette.iter().flatten();
    let mut palette = reserved(self.index.palette.map_or(0, |colors| colors.len()), budget)?;
    palette.extend(colors);
    let mut settings: Vec<VobSubSetting> = reserved(self.index.settings, budget)?;
    let mut index = Index::default();
    for line in Lines::new(bytes.get(..self.read).unwrap_or_default(), true, 0) {
      if let Some((name, value)) = index.take(line.bytes) {
        let name = Some(budget.retain_text(name.as_bytes(), 0)?);
        let value = (!value.is_empty())
          .then(|| budget.retain_text(value.as_bytes(), 0))
          .transpose()?;
        settings.push(VobSubSetting::new(VobSubSettingValues { name, value }));
      }
    }
    Ok(CodecDetails::VobSub(VobSubDetails::new(
      self.index.values,
      (palette, settings),
      Vec::new(),
    )))
  }
}
