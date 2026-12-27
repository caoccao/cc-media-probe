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

//! `MasteringDisplayDetails` and `ContentLightLevelDetails`, the payloads of the two SEI messages that give a
//! stream's mastering display and content light level (ITU-T H.265, sections D.2.28 and D.2.35).

use super::{ContentLightLevelValues, MasteringDisplayValues};
use crate::details::parameter_sets::{detail_values, stored_record};

stored_record! {
  /// The payload of the first mastering display colour volume SEI message read (ITU-T H.265, sections D.2.28 and
  /// D.3.28), as stored, a value outside the range that the specification gives it, which leaves it unknown, among
  /// them.
  ///
  /// ```
  /// use cc_media_probe::details::H265Details;
  ///
  /// fn stored_white_point(details: &H265Details) -> Option<(u16, u16)> {
  ///     details.mastering_display().map(|display| (display.white_point_x(), display.white_point_y()))
  /// }
  /// ```
  MasteringDisplayDetails holds MasteringDisplayValues;
}

impl MasteringDisplayDetails {
  /// `display_primaries_x[ c ]`, in units of 0.00002: green, blue and red, as the specification suggests.
  #[must_use]
  pub fn display_primaries_x(&self) -> &[u16] {
    &self.fields.display_primaries_x
  }

  /// `display_primaries_y[ c ]`, in units of 0.00002, in the same order.
  #[must_use]
  pub fn display_primaries_y(&self) -> &[u16] {
    &self.fields.display_primaries_y
  }

  /// `white_point_x`, in units of 0.00002.
  #[must_use]
  pub fn white_point_x(&self) -> u16 {
    self.fields.white_point_x
  }

  /// `white_point_y`, in units of 0.00002.
  #[must_use]
  pub fn white_point_y(&self) -> u16 {
    self.fields.white_point_y
  }

  /// `max_display_mastering_luminance`, in units of 0.0001 candelas per square meter.
  #[must_use]
  pub fn maximum_display_mastering_luminance(&self) -> u32 {
    self.fields.maximum_display_mastering_luminance
  }

  /// `min_display_mastering_luminance`, in units of 0.0001 candelas per square meter.
  #[must_use]
  pub fn minimum_display_mastering_luminance(&self) -> u32 {
    self.fields.minimum_display_mastering_luminance
  }
}

stored_record! {
  /// The payload of the first content light level information SEI message read (ITU-T H.265, sections D.2.35 and
  /// D.3.35), as stored, 0 where it states no bound.
  ///
  /// ```
  /// use cc_media_probe::details::H265Details;
  ///
  /// fn stored_light_level(details: &H265Details) -> Option<u16> {
  ///     details.content_light_level().map(|level| level.maximum_content_light_level())
  /// }
  /// ```
  ContentLightLevelDetails holds ContentLightLevelValues;
}

impl ContentLightLevelDetails {
  /// `max_content_light_level`, in candelas per square meter.
  #[must_use]
  pub fn maximum_content_light_level(&self) -> u16 {
    self.fields.maximum_content_light_level
  }

  /// `max_pic_average_light_level`, in candelas per square meter.
  #[must_use]
  pub fn maximum_picture_average_light_level(&self) -> u16 {
    self.fields.maximum_picture_average_light_level
  }
}

detail_values! {
  MasteringDisplayDetails,
  ContentLightLevelDetails,
}
