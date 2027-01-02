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

//! The values that each field of a font of a 3GPP timed text font table can have by itself (3GPP TS 26.245, section
//! 5.16), which is all that the reader of the form asks of it, in the record alone as in its details (JSON guide
//! section 8.14). The other fields of a sample description take every value of their types.

use super::ThreeGppTimedTextFontValues;
use super::constants::{LONGEST_FONT_NAME, LONGEST_UTF16_NAME};
use crate::model::TextEncoding;
use crate::utilities::{byte_order_mark, decodes};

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

/// Whether the name of a font is kept once, as text or as the bytes that do not decode, within the 255 bytes that the
/// table can hold of it in UTF-8 or in UTF-16.
pub(super) fn font_fits(values: &ThreeGppTimedTextFontValues) -> bool {
  let text = values.name.as_ref().is_none_or(|name| {
    let fits = name.len() <= LONGEST_FONT_NAME || name.encode_utf16().count() <= LONGEST_UTF16_NAME;
    !name.is_empty() && fits
  });
  let bytes = values
    .undecoded_name
    .as_ref()
    .is_none_or(|name| (1..=LONGEST_FONT_NAME).contains(&name.len()) && undecoded(name));
  text && bytes && (values.name.is_none() || values.undecoded_name.is_none())
}
