/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The payloads of the two SEI messages that the reader keeps (ITU-T H.265, sections D.2.28 and D.2.35), each read
//! whole, which the public records `H265MasteringDisplayDetails` and `H265ContentLightLevelDetails` hold.

use crate::details::h265::constants::PRIMARIES;
use crate::form_record::form_record;

form_record! {
  /// `mastering_display_colour_volume()`: each coordinate in units of 0.00002 and each luminance of 0.0001 candelas per
  /// square meter, as stored.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H265MasteringDisplayValues {
    /// `display_primaries_x[ c ]`.
    pub(crate) display_primaries_x: [u16; PRIMARIES],
    /// `display_primaries_y[ c ]`.
    pub(crate) display_primaries_y: [u16; PRIMARIES],
    /// `white_point_x`.
    pub(crate) white_point_x: u16,
    /// `white_point_y`.
    pub(crate) white_point_y: u16,
    /// `max_display_mastering_luminance`.
    pub(crate) maximum_display_mastering_luminance: u32,
    /// `min_display_mastering_luminance`.
    pub(crate) minimum_display_mastering_luminance: u32,
  }
}

form_record! {
  /// `content_light_level_info()`, in candelas per square meter, 0 where no bound is stated.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub(crate) struct H265ContentLightLevelValues {
    /// `max_content_light_level`.
    pub(crate) maximum_content_light_level: u16,
    /// `max_pic_average_light_level`.
    pub(crate) maximum_picture_average_light_level: u16,
  }
}
