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

//! The normalized color of the ITU-T H.273 code points that a video header states (`itu-t-h-273` Tables 2 to 4;
//! field guide section 3.1): an unspecified code point supplies no component, and a reserved one is kept as stated
//! with a warning, as the maintainer chose at plan Phase 3, task 10. A header that states no component and no range
//! gives no color.

use super::constants::RESERVED_CODE_POINT;
use crate::codecs::CodecFinding;
use crate::model::{COLOR_CODE_POINTS, CodePoint, ColorComponent, ColorDescription, Provenance};

/// The components of a color description, in the order of their code points.
const COMPONENTS: [ColorComponent; COLOR_CODE_POINTS] = [
  ColorComponent::Primaries,
  ColorComponent::TransferCharacteristics,
  ColorComponent::MatrixCoefficients,
];

/// The color of `code_points`, the primaries first, and of the range that `full_range` states, from the bitstream.
pub(crate) fn described(
  code_points: [u8; COLOR_CODE_POINTS],
  full_range: Option<bool>,
  findings: &mut Vec<CodecFinding>,
) -> Option<ColorDescription> {
  if COMPONENTS
    .iter()
    .zip(code_points)
    .any(|(component, value)| component.code_point(value) == CodePoint::Reserved)
  {
    findings.push(RESERVED_CODE_POINT);
  }
  let color = ColorDescription::of_code_points(code_points, full_range, &Provenance::Bitstream);
  let stated = color.primaries().is_some()
    || color.transfer_characteristics().is_some()
    || color.matrix_coefficients().is_some()
    || color.range().is_some();
  stated.then_some(color)
}
