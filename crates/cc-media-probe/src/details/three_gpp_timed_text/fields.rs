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

//! The stored fields of a 3GPP timed text sample description after the fields of every sample entry (3GPP TS 26.245,
//! section 5.16), with its font table. Each completed field survives truncation.

use super::ThreeGppTimedTextFont;
use super::constants::COLOR_LENGTH;
#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The fields of a 3GPP timed text sample description, the entry `tx3g`, with the fonts of its table (3GPP TS
  /// 26.245, section 5.16). Each field is kept as stored; a cut leaves the fields after it absent. The text of each
  /// sample can override the box, the style and the colors.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, ThreeGppTimedTextDetails};
  ///
  /// fn description(details: &CodecDetails) -> Option<&ThreeGppTimedTextDetails> {
  ///     match details {
  ///         CodecDetails::ThreeGppTimedText(description) => Some(description),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  ThreeGppTimedTextDetails, ThreeGppTimedTextValues {
    /// `displayFlags`: how the text scrolls, 0x20 in and 0x40 out with the direction in 0x180, whether karaoke is
    /// continuous, 0x800, whether the text runs vertically, 0x20000, and whether the background fills the whole text
    /// region, 0x40000.
    display_flags: u32,
    /// `horizontal-justification`: 0 for left, 1 for centered and -1 for right.
    horizontal_justification: i8,
    /// `vertical-justification`: 0 for top, 1 for centered and -1 for bottom.
    vertical_justification: i8,
    /// `background-color-rgba`: red, green, blue and the alpha value.
    background_color: [u8; COLOR_LENGTH],
    /// `top` of `default-text-box`, relative to the track's region, as the three after it are.
    text_box_top: i16,
    /// `left` of `default-text-box`.
    text_box_left: i16,
    /// `bottom` of `default-text-box`.
    text_box_bottom: i16,
    /// `right` of `default-text-box`.
    text_box_right: i16,
    /// `startChar` of `default-style`, always 0 in a sample description.
    start_character: u16,
    /// `endChar` of `default-style`, always 0 in a sample description.
    end_character: u16,
    /// `font-ID` of `default-style`: the default font, one of the table's.
    font_identifier: u16 => DecimalIdentifier,
    /// `face-style-flags` of `default-style`: 1 for bold, 2 for italic and 4 for underlined.
    face_style_flags: u8,
    /// `font-size` of `default-style`, in pixels.
    font_size: u8,
    /// `text-color-rgba` of `default-style`: red, green, blue and the alpha value.
    text_color: [u8; COLOR_LENGTH],
  }
  lists {
    /// The fonts of the font table `ftab`, in order, each read whole. Empty where none was read.
    fonts: ThreeGppTimedTextFont,
  }
}

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
impl ThreeGppTimedTextDetails {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values, self.fonts())
  }
}
