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

//! The stored fields of the first display definition and page composition segments of a DVB subtitle stream (ETSI EN
//! 300 743 V1.6.1, sections 7.2.1 and 7.2.2). Each completed field survives truncation.

#[cfg(feature = "serde")]
use crate::details::detail_value::DecimalIdentifier;
use crate::details::header::header_details;

header_details! {
  /// The fields of the page composition segment that the first display set of a DVB subtitle stream holds, and of the
  /// display definition segment ahead of it, where there is one (ETSI EN 300 743 V1.6.1, sections 7.2.1 and 7.2.2).
  /// Each field is kept as stored; a cut leaves the fields after it absent. The regions, the color tables and the
  /// pictures are not read.
  ///
  /// ```
  /// use cc_media_probe::details::{CodecDetails, DvbSubtitleDetails};
  ///
  /// fn segments(details: &CodecDetails) -> Option<&DvbSubtitleDetails> {
  ///     match details {
  ///         CodecDetails::DvbSubtitle(segments) => Some(segments),
  ///         _ => None,
  ///     }
  /// }
  /// ```
  DvbSubtitleDetails, DvbSubtitleValues {
    /// `dds_version_number`: the version of the display definition segment.
    display_definition_version_number: u8,
    /// `display_window_flag`: whether the subtitles are rendered in a window of the display.
    display_window_flag: bool,
    /// `display_width`: the display's width in pixels, minus 1.
    display_width: u16,
    /// `display_height`: the display's height in lines, minus 1.
    display_height: u16,
    /// `display_window_horizontal_position_minimum`: the window's first pixel, where `display_window_flag` is set.
    display_window_horizontal_position_minimum: u16,
    /// `display_window_horizontal_position_maximum`: the window's last pixel.
    display_window_horizontal_position_maximum: u16,
    /// `display_window_vertical_position_minimum`: the window's first line.
    display_window_vertical_position_minimum: u16,
    /// `display_window_vertical_position_maximum`: the window's last line.
    display_window_vertical_position_maximum: u16,
    /// `page_id` of the page composition segment: the composition page of the subtitle service.
    composition_page_identifier: u16 => DecimalIdentifier,
    /// `page_time_out`: the seconds after which the page is erased.
    page_time_out: u8,
    /// `page_version_number`: the version of the page composition segment.
    page_version_number: u8,
    /// `page_state`: 0 for a page update, 1 for an acquisition point and 2 for a change of mode.
    page_state: u8,
  }
  fits = DvbSubtitleDetails::fits;
}

#[cfg(feature = "serde")]
impl DvbSubtitleDetails {
  fn fits(&self) -> bool {
    super::form::fits(&self.kept.values)
  }
}

#[cfg(any(fuzzing, cc_media_probe_repository))]
impl DvbSubtitleDetails {
  fn shape(&self) -> crate::details::Shape {
    super::validation::shape(&self.kept.values)
  }
}
