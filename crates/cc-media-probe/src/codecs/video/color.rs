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

//! The normalized color of the ITU-T H.273 code points that a video header states (`itu-t-h-273` Tables 2 to 4;
//! field guide section 3.1): an unspecified code point supplies no component, and a reserved one is kept as stated
//! with a warning, as the maintainer chose at plan Phase 3, task 10. A header that states no component and no range
//! gives no color. A codec whose own tables define fewer code points than H.273 gives a component only for those, with
//! H.273's meaning, which the codec's agrees with (the review of revision 207 of plan Phase 4, task 7).

use super::constants::RESERVED_CODE_POINT;
use crate::codecs::CodecFinding;
use crate::model::{
  COLOR_CODE_POINTS, CodePoint, ColorComponent, ColorDescription, Provenance, UNSPECIFIED_CODE_POINT,
};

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
  if reserved(code_points) {
    findings.push(RESERVED_CODE_POINT);
  }
  stated(code_points, full_range)
}

/// Whether a code point of `code_points`, the primaries first, is one that its table reserves, which `described` warns
/// of.
pub(crate) fn reserved(code_points: [u8; COLOR_CODE_POINTS]) -> bool {
  COMPONENTS
    .iter()
    .zip(code_points)
    .any(|(component, value)| component.code_point(value) == CodePoint::Reserved)
}

/// The color of `code_points` and of the range that `full_range` states, as `described` gives it, without its warning.
pub(crate) fn stated(code_points: [u8; COLOR_CODE_POINTS], full_range: Option<bool>) -> Option<ColorDescription> {
  let color = ColorDescription::of_code_points(code_points, full_range, &Provenance::Bitstream);
  let stated = color.primaries().is_some()
    || color.transfer_characteristics().is_some()
    || color.matrix_coefficients().is_some()
    || color.range().is_some();
  stated.then_some(color)
}

/// The color of a codec's own `code_points`, the primaries first, each of those read on its own: a code point that
/// `defined` does not hold for its component, which the codec's table forbids or reserves, supplies no component and
/// gives `finding` once, and one that `unknown` names, the codec's own "unknown", or one not read, supplies none either,
/// as H.273's unspecified 2 does; the others take H.273's meanings (the reviews of revisions 207 and 208 of plan Phase
/// 4, task 7).
pub(crate) fn codec_color(
  code_points: [Option<u8>; COLOR_CODE_POINTS],
  defined: [&[u8]; COLOR_CODE_POINTS],
  unknown: Option<u8>,
  finding: CodecFinding,
  findings: &mut Vec<CodecFinding>,
) -> Option<ColorDescription> {
  let mut stated = [UNSPECIFIED_CODE_POINT; COLOR_CODE_POINTS];
  let mut undefined = false;
  for ((slot, code), table) in stated.iter_mut().zip(code_points).zip(defined) {
    let Some(code) = code else { continue };
    if !table.contains(&code) {
      undefined = true;
    } else if unknown != Some(code) {
      *slot = code;
    }
  }
  if undefined {
    findings.push(finding);
  }
  described(stated, None, findings)
}
