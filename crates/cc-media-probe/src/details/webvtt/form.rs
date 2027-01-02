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

//! The text that each block of a WebVTT header can have by itself (WebVTT, sections 4.1, 4.3 and 6.2), which is all
//! that the reader of the form asks of it, in a region alone as in its details (JSON guide section 8.14).

use super::WebVttRegionValues;
use super::constants::{
  ANCHOR_SEPARATOR, ARROW, DECIMAL_POINT, LARGEST_PERCENTAGE, LINE_ENDS, LINE_SEPARATOR, PERCENT, SETTING_SEPARATORS,
  ZERO,
};

/// Whether the text after the signature is one line without white space around it, and each style block has text on
/// every line and no arrow.
pub(super) fn fits(signature_text: Option<&str>, style_blocks: &[String]) -> bool {
  let line = signature_text.is_none_or(|text| !text.is_empty() && text.trim() == text && !text.contains(LINE_ENDS));
  let styles = style_blocks.iter().all(|style| {
    !style.is_empty()
      && !style.contains(ARROW)
      && style
        .split(LINE_SEPARATOR)
        .all(|line| !line.is_empty() && !line.contains(LINE_ENDS))
  });
  line && styles
}

/// Whether each setting that a region states has a value that the setting can have.
pub(super) fn region_fits(values: &WebVttRegionValues) -> bool {
  let identifier = values
    .identifier
    .as_ref()
    .is_none_or(|name| !name.is_empty() && !name.contains(ARROW) && !name.contains(SETTING_SEPARATORS));
  let anchors = [&values.region_anchor, &values.viewport_anchor];
  identifier
    && values.width.as_deref().is_none_or(is_percentage)
    && anchors.iter().all(|setting| setting.as_deref().is_none_or(is_anchor))
    && values.scroll_up != Some(false)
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
