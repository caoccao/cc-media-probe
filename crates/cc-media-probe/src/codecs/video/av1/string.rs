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

//! RFC 6381 section 3.3 and the AV1 Codec ISO Media File Format Binding v1.3.0, section 5: the codecs parameter of an
//! ISO track of AV1, which a container with the sample entry `av01` asks for. Phase 4 gives it only from a
//! configuration record whose `configOBUs` hold a sequence header read whole: its profile, its first level and tier
//! and its bit depth, then its monochrome flag, its subsampling with the sample position, and its color, left out where
//! they equal the binding's defaults (the maintainer's choice at plan Phase 4, task 6). A record without a sequence
//! header gives none, since the binding then takes the color from the sample entry's `colr` box, which Phase 6 reads.

use super::constants::{
  AV1_ENTRY, DEFAULT_CODE_POINT, DEFAULT_STRING_FIELDS, FIRST_RESERVED_LEVEL, MAXIMUM_PARAMETERS_LEVEL, TIER_LETTERS,
};
use super::parser::{Av1Header, Stage};
use super::stated;
use crate::codecs::video::constants::TWO_DIGIT_LIMIT;
use crate::details::av1::constants::RECORD_VERSION;

/// The codecs parameter of the configuration record that `header` read whole with its sequence header, as in
/// `av01.0.04M.10.0.112.09.16.09.0`; none where the record holds no sequence header, where it is cut, of another
/// version or malformed, or where a level is reserved or a field needs more than its digits.
pub(crate) fn codec_string(header: &Av1Header) -> Option<String> {
  let values = &header.kept.values;
  if header.stage != Stage::Done
    || header.kept.configuration.version != Some(RECORD_VERSION)
    || values.film_grain_parameters_present.is_none()
  {
    return None;
  }
  let stated = stated::header(values, &header.kept.points);
  let profile = stated.profile?;
  let level = stated
    .level
    .filter(|&level| !(FIRST_RESERVED_LEVEL..MAXIMUM_PARAMETERS_LEVEL).contains(&level))?;
  let tier = TIER_LETTERS.get(usize::from(stated.tier?))?;
  let depth = stated.depth?;
  let monochrome = u8::from(stated.monochrome?);
  let (horizontal, vertical) = stated.subsampling?;
  let position = stated.position?;
  let code_points = if values.color_description_present_flag == Some(true) {
    [
      values.color_primaries?,
      values.transfer_characteristics?,
      values.matrix_coefficients?,
    ]
  } else {
    [DEFAULT_CODE_POINT; crate::model::COLOR_CODE_POINTS]
  };
  if code_points.iter().any(|&value| value >= TWO_DIGIT_LIMIT) {
    return None;
  }
  let [primaries, transfer, matrix] = code_points;
  // sRGB, outside monochrome, implies the full swing, which `color_config()` sets without reading it (section 5.5.2).
  let range = u8::from(values.color_range.unwrap_or(true));
  let (horizontal, vertical) = (u8::from(horizontal), u8::from(vertical));
  let mandatory = format!("{AV1_ENTRY}.{profile}.{level:02}{tier}.{depth:02}");
  let optional =
    format!(".{monochrome}.{horizontal}{vertical}{position}.{primaries:02}.{transfer:02}.{matrix:02}.{range}");
  Some(if optional == DEFAULT_STRING_FIELDS {
    mandatory
  } else {
    mandatory + &optional
  })
}
