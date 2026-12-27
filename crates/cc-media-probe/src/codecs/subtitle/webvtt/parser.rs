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

//! WebVTT, section 4.1: the reader of a header text, "all global blocks before the first subtitle entry", which starts
//! at the signature (`ietf-draft-cellar-codec`, section 5.4.1; `iso-iec-14496-30.md`, section 2). A text states no
//! length of its own, so it is read once it is held to its end (`Record::text`), and one that is cut gives nothing but
//! a fault that its bytes show. The header ends at the first cue, where the text holds one. A text without its
//! signature, and one whose bytes are not UTF-8, as every WebVTT text is, are malformed; the blocks before the fault
//! are kept.

use super::blocks::{Blocks, End, Kind, Part, signature};
use super::constants::{CHARGE, LINE_SEPARATOR};
use super::region::Settings;
use crate::Limit;
use crate::codecs::reading::{BuildDetails, Fields, Record, Stop, reserved};
use crate::codecs::subtitle::lines::Lines;
use crate::details::webvtt::WebVttValues;
use crate::details::{CodecDetails, WebVttDetails, WebVttRegion};
use crate::input::Budget;

/// What the reader of a WebVTT header text established: the places of what the details keep, from which they are built.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WebVttHeader {
  /// The text after the signature on its line.
  signature_text: Part,
  /// The lines after the signature line, to the end of the last block read whole.
  blocks: Part,
  /// The style blocks read whole.
  styles: usize,
  /// The regions read whole.
  regions: usize,
  /// Whether a region states a setting with a value that its syntax does not allow.
  pub(super) invalid_setting: bool,
}

impl Fields for WebVttHeader {
  type Format = ();
  const CHARGE: usize = CHARGE;

  fn read(&mut self, (): (), record: &mut Record<'_>) -> Result<(), Stop> {
    let (text, whole) = record.text()?;
    match self.header(text, whole) {
      End::Whole | End::Cue => Ok(()),
      End::Cut => {
        *self = Self::default();
        Err(record.more())
      }
      End::Fault => Err(Stop::Malformed),
    }
  }
}

impl WebVttHeader {
  /// Reads the signature line and the blocks after it, and says why the reading ended.
  fn header(&mut self, text: &[u8], whole: bool) -> End {
    let (start, on_the_line) = match signature(text, whole) {
      Ok(line) => line,
      Err(end) => return end,
    };
    (self.signature_text, self.blocks) = (on_the_line, Part { start, end: start });
    let mut blocks = Blocks::new(text, whole, start);
    loop {
      match blocks.next_block() {
        Ok((Kind::Style, _)) => self.styles = self.styles.saturating_add(1),
        Ok((Kind::Region, body)) => {
          self.regions = self.regions.saturating_add(1);
          self.invalid_setting |= Settings::of(body).invalid;
        }
        Err(end) => return end,
      }
      self.blocks.end = blocks.kept();
    }
  }
}

impl BuildDetails for WebVttHeader {
  /// The blocks read whole, read again from the text up to the last of them.
  fn details(&self, bytes: &[u8], budget: &mut Budget, _stream: usize) -> Result<CodecDetails, Limit> {
    let on_the_line = self.signature_text.of(bytes);
    let signature_text = (!on_the_line.is_empty())
      .then(|| budget.retain_text(on_the_line, 0))
      .transpose()?;
    let mut styles: Vec<String> = reserved(self.styles, budget)?;
    let mut regions: Vec<WebVttRegion> = reserved(self.regions, budget)?;
    let read = bytes.get(..self.blocks.end).unwrap_or_default();
    let mut blocks = Blocks::new(read, true, self.blocks.start);
    while let Ok((kind, body)) = blocks.next_block() {
      match kind {
        Kind::Style => styles.push(style(body, budget)?),
        Kind::Region => regions.push(Settings::of(body).keep(budget)?),
      }
    }
    Ok(CodecDetails::WebVtt(WebVttDetails::new(
      WebVttValues::default(),
      (signature_text,),
      (styles, regions),
      Vec::new(),
    )))
  }
}

/// The style sheet of a block, with a line feed between its lines, whatever terminators the text has.
fn style(body: &[u8], budget: &mut Budget) -> Result<String, Limit> {
  let lines = || Lines::new(body, true, 0).filter_map(|line| str::from_utf8(line.bytes).ok());
  let length = lines()
    .map(|line| line.len().saturating_add(1))
    .fold(0, usize::saturating_add);
  let mut sheet = budget.reserve_text(length.saturating_sub(1))?;
  for line in lines() {
    if !sheet.is_empty() {
      sheet.push(LINE_SEPARATOR);
    }
    sheet.push_str(line);
  }
  Ok(sheet)
}
