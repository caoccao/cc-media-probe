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

//! ETSI EN 300 743 V1.6.1, sections 4.8, 7.2.1 and 7.2.2: the fields that a display definition segment and the page
//! composition segment after it can give together. The first is optional, and is read whole before the second. Each
//! segment is held to the packet before the first of its fields, so that a lack of bytes alone cuts them, but for a
//! definition too short for the window that its flag announces, which is malformed at that flag.

use super::DvbSubtitleValues;
use super::constants::{PAGE_STATE_BITS, VERSION_BITS};
use crate::details::Shape;

/// The shape of the two segments' fields.
pub(super) fn shape(values: &DvbSubtitleValues) -> Shape {
  if !Shape::fits_width(values.display_definition_version_number, VERSION_BITS)
    || !Shape::fits_width(values.page_version_number, VERSION_BITS)
    || !Shape::fits_width(values.page_state, PAGE_STATE_BITS)
  {
    return Shape::Invalid;
  }
  // The version and the state share a byte, as the version of a display definition and its flag do.
  if values.page_version_number.is_some() != values.page_state.is_some()
    || values.display_definition_version_number.is_some() != values.display_window_flag.is_some()
  {
    return Shape::Invalid;
  }
  let composition = Shape::sequence(&[
    values.composition_page_identifier.is_some(),
    values.page_time_out.is_some(),
    values.page_state.is_some(),
  ]);
  let window_alone = values.display_window_flag == Some(true) && values.display_width.is_none();
  match (definition(values), composition) {
    // Nothing follows the page's fields that could be malformed or missing.
    (Shape::Empty | Shape::Complete, Shape::Complete) => Shape::Frame {
      partial: false,
      forbidden: false,
    },
    (Shape::Empty, Shape::Empty) => Shape::Empty,
    // A later segment can be malformed after a whole definition.
    (Shape::Complete, Shape::Empty) => Shape::Prefix,
    (Shape::Prefix, Shape::Empty) if window_alone => Shape::Prefix,
    (Shape::Empty | Shape::Complete, Shape::Prefix) | (Shape::Prefix, Shape::Empty) => Shape::Cut,
    _ => Shape::Invalid,
  }
}

/// The shape of a display definition segment's fields, its window's among them where its flag is set.
fn definition(values: &DvbSubtitleValues) -> Shape {
  let window = [
    values.display_window_horizontal_position_minimum.is_some(),
    values.display_window_horizontal_position_maximum.is_some(),
    values.display_window_vertical_position_minimum.is_some(),
    values.display_window_vertical_position_maximum.is_some(),
  ];
  let fixed = [
    values.display_window_flag.is_some(),
    values.display_width.is_some(),
    values.display_height.is_some(),
  ];
  if values.display_window_flag == Some(true) {
    Shape::sequence(&[&fixed[..], &window[..]].concat())
  } else if window.contains(&true) {
    Shape::Invalid
  } else {
    Shape::sequence(&fixed)
  }
}
