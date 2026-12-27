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

//! WebVTT, sections 4.3 and 6.2: the settings of a region definition block, as the parsing algorithm collects them.
//! Each is a name, a colon and a value; one of a name that the specification does not define is passed over, and a
//! later one of the same name takes the place of an earlier one.

use super::constants::{IDENTIFIER, LINES, REGION_ANCHOR, SCROLL, SCROLL_UP, SETTING_NAME_END, VIEWPORT_ANCHOR, WIDTH};
use crate::Limit;
use crate::details::WebVttRegion;
use crate::details::webvtt::WebVttRegionValues;
use crate::details::webvtt::validation::{is_anchor, is_percentage};
use crate::input::Budget;

/// The settings of one region as written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Settings<'text> {
  identifier: Option<&'text str>,
  width: Option<&'text str>,
  lines: Option<u32>,
  region_anchor: Option<&'text str>,
  viewport_anchor: Option<&'text str>,
  scroll_up: Option<bool>,
  /// Whether the block states a setting whose value its syntax does not allow.
  pub(super) invalid: bool,
}

impl<'text> Settings<'text> {
  /// The settings of the block whose lines after the first are `body`.
  pub(super) fn of(body: &'text [u8]) -> Settings<'text> {
    let mut settings = Settings::default();
    let text = str::from_utf8(body).unwrap_or_default();
    for (name, value) in text
      .split_ascii_whitespace()
      .filter_map(|setting| setting.split_once(SETTING_NAME_END))
      .filter(|(_, value)| !value.is_empty())
    {
      settings.set(name, value);
    }
    settings
  }

  fn set(&mut self, name: &str, value: &'text str) {
    let digits = value.bytes().all(|byte| byte.is_ascii_digit());
    match name {
      IDENTIFIER => self.identifier = Some(value),
      WIDTH if is_percentage(value) => self.width = Some(value),
      LINES if digits && let Ok(lines) = value.parse() => self.lines = Some(lines),
      REGION_ANCHOR if is_anchor(value) => self.region_anchor = Some(value),
      VIEWPORT_ANCHOR if is_anchor(value) => self.viewport_anchor = Some(value),
      SCROLL if value == SCROLL_UP => self.scroll_up = Some(true),
      WIDTH | LINES | REGION_ANCHOR | VIEWPORT_ANCHOR | SCROLL => self.invalid = true,
      _ => {}
    }
  }

  /// The region of the details, its texts charged to retained data.
  pub(super) fn keep(&self, budget: &mut Budget) -> Result<WebVttRegion, Limit> {
    let mut kept = |setting: Option<&str>| setting.map(|text| budget.retain_text(text.as_bytes(), 0)).transpose();
    Ok(WebVttRegion::new(WebVttRegionValues {
      identifier: kept(self.identifier)?,
      width: kept(self.width)?,
      lines: self.lines,
      region_anchor: kept(self.region_anchor)?,
      viewport_anchor: kept(self.viewport_anchor)?,
      scroll_up: self.scroll_up,
    }))
  }
}
