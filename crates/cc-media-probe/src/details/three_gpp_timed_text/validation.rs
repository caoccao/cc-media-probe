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

//! 3GPP TS 26.245, section 5.16: the fields that a timed text sample description can give together. They follow in
//! order, and the font table comes after all of them, among boxes that a cut leaves out.

use super::{ThreeGppTimedTextFont, ThreeGppTimedTextFontValues, ThreeGppTimedTextValues};
use crate::details::Shape;

/// The shape of a sample description's fields with the fonts of its table.
pub(super) fn shape(values: &ThreeGppTimedTextValues, fonts: &[ThreeGppTimedTextFont]) -> Shape {
  let fields = Shape::sequence(&[
    values.display_flags.is_some(),
    values.horizontal_justification.is_some(),
    values.vertical_justification.is_some(),
    values.background_color.is_some(),
    values.text_box_top.is_some(),
    values.text_box_left.is_some(),
    values.text_box_bottom.is_some(),
    values.text_box_right.is_some(),
    values.start_character.is_some(),
    values.end_character.is_some(),
    values.font_identifier.is_some(),
    values.face_style_flags.is_some(),
    values.font_size.is_some(),
    values.text_color.is_some(),
  ]);
  let whole = fonts.iter().all(|entry| font(entry.fields()) == Shape::Complete);
  if fonts.is_empty() {
    fields
  } else if whole && fields == Shape::Complete {
    Shape::Frame {
      partial: false,
      forbidden: true,
    }
  } else {
    Shape::Invalid
  }
}

/// The shape of one font, which the parser reads whole: its identifier, and its name where it has one.
fn font(values: &ThreeGppTimedTextFontValues) -> Shape {
  if super::form::font_fits(values) && values.identifier.is_some() {
    Shape::Complete
  } else {
    Shape::Invalid
  }
}
