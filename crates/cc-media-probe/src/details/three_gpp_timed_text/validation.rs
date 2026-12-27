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

use super::constants::{LONGEST_FONT_NAME, LONGEST_UTF16_NAME};
use super::{ThreeGppTimedTextFont, ThreeGppTimedTextFontValues, ThreeGppTimedTextValues};
use crate::details::Shape;
use crate::model::TextEncoding;
use crate::utilities::{byte_order_mark, decodes};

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

/// The encoding of a font's name and the bytes before its text, "expressed in UTF-8 characters, unless preceded by a
/// UTF-16 byte-order-mark".
pub(crate) fn name_encoding(name: &[u8]) -> (TextEncoding, usize) {
  let marks = [TextEncoding::Utf16BigEndian, TextEncoding::Utf16LittleEndian];
  byte_order_mark(name, &marks).unwrap_or((TextEncoding::Utf8, 0))
}

/// Whether `name` holds bytes that its encoding does not decode.
fn undecoded(name: &[u8]) -> bool {
  let (encoding, mark) = name_encoding(name);
  decodes(&encoding, name.get(mark..).unwrap_or_default()) == Some(false)
}

/// The shape of one font: its identifier, and its name as text or as the bytes that do not decode, within the 255
/// bytes that the table can hold of it in UTF-8 or in UTF-16.
pub(super) fn font(values: &ThreeGppTimedTextFontValues) -> Shape {
  let text = values.name.as_ref().is_none_or(|name| {
    let fits = name.len() <= LONGEST_FONT_NAME || name.encode_utf16().count() <= LONGEST_UTF16_NAME;
    !name.is_empty() && fits
  });
  let bytes = values
    .undecoded_name
    .as_ref()
    .is_none_or(|name| (1..=LONGEST_FONT_NAME).contains(&name.len()) && undecoded(name));
  if values.identifier.is_none() || !text || !bytes || (values.name.is_some() && values.undecoded_name.is_some()) {
    Shape::Invalid
  } else {
    Shape::Complete
  }
}
