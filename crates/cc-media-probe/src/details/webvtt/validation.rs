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

//! WebVTT, sections 4.1, 4.3 and 6.2: what the blocks of a header text can hold. Each block may be absent, so that no
//! field tells whether the header was read to its end.

use super::constants::{
  ANCHOR_SEPARATOR, ARROW, DECIMAL_POINT, LARGEST_PERCENTAGE, LINE_ENDS, LINE_SEPARATOR, PERCENT, SETTING_SEPARATORS,
  ZERO,
};
use super::{WebVttRegion, WebVttRegionValues};
use crate::details::Shape;

/// The shape of a header's text after the signature, its style blocks and its regions.
pub(super) fn shape(signature_text: Option<&str>, style_blocks: &[String], regions: &[WebVttRegion]) -> Shape {
  let line = signature_text.is_none_or(|text| !text.is_empty() && text.trim() == text && !text.contains(LINE_ENDS));
  let styles = style_blocks.iter().all(|style| {
    !style.is_empty()
      && !style.contains(ARROW)
      && style
        .split(LINE_SEPARATOR)
        .all(|line| !line.is_empty() && !line.contains(LINE_ENDS))
  });
  let settings = regions.iter().all(|entry| region(entry.fields()) == Shape::Complete);
  if line && styles && settings {
    Shape::Optional {
      empty: signature_text.is_none() && style_blocks.is_empty() && regions.is_empty(),
    }
  } else {
    Shape::Invalid
  }
}

/// The shape of one region: each setting that it states with a value that the setting can have.
pub(super) fn region(values: &WebVttRegionValues) -> Shape {
  let identifier = values
    .identifier
    .as_ref()
    .is_none_or(|name| !name.is_empty() && !name.contains(ARROW) && !name.contains(SETTING_SEPARATORS));
  let anchors = [&values.region_anchor, &values.viewport_anchor];
  if identifier
    && values.width.as_deref().is_none_or(is_percentage)
    && anchors.iter().all(|setting| setting.as_deref().is_none_or(is_anchor))
    && values.scroll_up != Some(false)
  {
    Shape::Complete
  } else {
    Shape::Invalid
  }
}

/// Whether `text` is a WebVTT percentage of at most 100: digits, then a point and more digits where it has a fraction,
/// and a percent sign.
pub(crate) fn is_percentage(text: &str) -> bool {
  let Some(number) = text.strip_suffix(PERCENT) else {
    return false;
  };
  let (whole, fraction) = number
    .split_once(DECIMAL_POINT)
    .map_or((number, None), |(whole, fraction)| (whole, Some(fraction)));
  let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
  let above_zero = fraction.is_some_and(|fraction| fraction.bytes().any(|digit| digit != ZERO));
  digits(whole)
    && fraction.is_none_or(digits)
    && whole
      .parse::<u64>()
      .is_ok_and(|whole| whole < LARGEST_PERCENTAGE || (whole == LARGEST_PERCENTAGE && !above_zero))
}

/// Whether `text` is an anchor: two percentages with a comma between them.
pub(crate) fn is_anchor(text: &str) -> bool {
  text
    .split_once(ANCHOR_SEPARATOR)
    .is_some_and(|(horizontal, vertical)| is_percentage(horizontal) && is_percentage(vertical))
}
