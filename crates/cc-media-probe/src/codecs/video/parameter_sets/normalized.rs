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

//! The normalized values of the fields that H.264's, H.265's and H.266's sequence parameter sets state alike (ITU-T
//! H.264, sections 6.2, 7.4.2.1.1 and E.2.1; ITU-T H.265, sections 6.2, 7.4.3.2.1 and E.3.1; ITU-T H.266, sections 6.2
//! and 7.4.3.4, with ITU-T H.274, section 7.3; field guide section 5.1; R36):
//! the chroma format, the cropping window's size, the common bit depth, the sample aspect ratio and the color, each
//! that a forbidden value, or one forbidden beside another field, would give withheld, with a warning through the
//! function that the caller gives.

use super::constants::{
  CHROMATICITY_MATRICES, CHROMATICITY_PRIMARIES, COLOR_GREEN_ORANGE_MATRIX, FOUR_FOUR_FOUR, FOUR_TWO_TWO,
  FOUR_TWO_ZERO, FULL_CHROMA_MATRICES, MONOCHROME, SAMPLE_ASPECT_RATIOS, SMALLEST_BIT_DEPTH, STATED_DEPTHS,
  SUBSAMPLING, WINDOW_SIDES,
};
use crate::codecs::CodecFinding;
use crate::codecs::video::color::{reserved, stated};
use crate::codecs::video::constants::RESERVED_CODE_POINT;
use crate::details::parameter_sets::VideoSignalValues;
use crate::details::parameter_sets::constants::EXTENDED_SAMPLE_ASPECT_RATIO;
use crate::model::{COLOR_CODE_POINTS, ChromaFormat, ColorDescription, Rational, Size, UNSPECIFIED_CODE_POINT};

/// The samples of a set as its color is judged beside them: its `chroma_format_idc`, and its bit depths, luma's and
/// chroma's, each less 8.
#[derive(Clone, Copy)]
pub(crate) struct Samples {
  /// `chroma_format_idc`.
  pub(crate) format: Option<u32>,
  /// `bit_depth_luma_minus8` and `bit_depth_chroma_minus8`.
  pub(crate) depths: [Option<u32>; STATED_DEPTHS],
}

/// The chroma format of `chroma_format_idc`; none beyond 3.
pub(crate) fn chroma_format(format: u32) -> Option<ChromaFormat> {
  match format {
    MONOCHROME => Some(ChromaFormat::Monochrome),
    FOUR_TWO_ZERO => Some(ChromaFormat::Chroma420),
    FOUR_TWO_TWO => Some(ChromaFormat::Chroma422),
    FOUR_FOUR_FOUR => Some(ChromaFormat::Chroma444),
    _ => None,
  }
}

/// The luma samples of a unit of the cropping window along each axis, for `chroma_format_idc` `format` and, where the
/// components are coded apart, one of each; none beyond 3, which has no unit (ITU-T H.264, equations 7-19 to 7-22;
/// ITU-T H.265, Table 6-1).
pub(crate) fn window_units(format: u32, separate: bool) -> Option<(u64, u64)> {
  match format {
    _ if separate => Some((1, 1)),
    MONOCHROME | FOUR_FOUR_FOUR => Some((1, 1)),
    FOUR_TWO_ZERO => Some((SUBSAMPLING, SUBSAMPLING)),
    FOUR_TWO_TWO => Some((SUBSAMPLING, 1)),
    _ => None,
  }
}

/// The size within the window whose offsets, left, right, top and bottom, are `offsets` in units of `units`, of a coded
/// frame of `coded`: none where an offset was not read, and none where those read leave no sample, which `empty` warns
/// of though the set ends before the others.
pub(crate) fn window(
  coded: (u64, u64),
  offsets: [Option<u32>; WINDOW_SIDES],
  units: (u64, u64),
  empty: impl FnOnce(),
) -> Option<Size> {
  let [left, right, top, bottom] = offsets.map(|offset| u64::from(offset.unwrap_or_default()));
  let horizontal = left.saturating_add(right).saturating_mul(units.0);
  let vertical = top.saturating_add(bottom).saturating_mul(units.1);
  let visible = coded
    .0
    .checked_sub(horizontal)
    .zip(coded.1.checked_sub(vertical))
    .filter(|&(width, height)| width > 0 && height > 0)
    .and_then(|(width, height)| Size::new(width, height));
  if visible.is_none() {
    empty();
  }
  visible.filter(|_| offsets.iter().all(Option::is_some))
}

/// The common bit depth of `depths`, luma and chroma each less 8, absent where they differ but in a `monochrome` set,
/// which has luma's alone (field guide section 3.4); one read beyond `largest` gives none, with the warning of
/// `beyond`, though the set ends before the other, but the chroma depth of a monochrome set, which warns too, leaves
/// luma's as it is (the review of revision 251 of plan Phase 4, task 9).
pub(crate) fn bit_depth(
  depths: [Option<u32>; STATED_DEPTHS],
  monochrome: bool,
  largest: u32,
  beyond: impl FnOnce(),
) -> Option<u64> {
  if depths.iter().flatten().any(|&depth| depth > largest) {
    beyond();
  }
  let [Some(luma), Some(chroma)] = depths else {
    return None;
  };
  let common = luma <= largest && (monochrome || luma == chroma);
  common.then(|| u64::from(luma.saturating_add(SMALLEST_BIT_DEPTH)))
}

/// The sample aspect ratio of `aspect_ratio_idc`, or of `sar_width` and `sar_height` for `EXTENDED_SAR`: absent where
/// it is unspecified, as where either of the two is 0, and, with the warning of `forbidden`, where the indication is
/// reserved or the two are not relatively prime (ITU-T H.264, section E.2.1 and Table E-1; ITU-T H.265, section E.3.1
/// and Table E.1; the review of revision 250 of plan Phase 4, task 9).
pub(crate) fn pixel_aspect_ratio(signal: &VideoSignalValues, forbidden: impl FnOnce()) -> Option<Rational> {
  let indication = signal.aspect_ratio_indication?;
  let ratio = if indication == EXTENDED_SAMPLE_ASPECT_RATIO {
    let (width, height) = (signal.sample_aspect_ratio_width?, signal.sample_aspect_ratio_height?);
    let ratio = Rational::new(i64::from(width), u64::from(height)).filter(|_| width > 0)?;
    // A ratio holds its lowest terms, which two numbers that are relatively prime are.
    (ratio.numerator() == i64::from(width)).then_some(ratio)
  } else {
    let index = usize::from(indication.checked_sub(1)?);
    SAMPLE_ASPECT_RATIOS
      .get(index)
      .and_then(|&(width, height)| Rational::new(i64::try_from(width).ok()?, height))
  };
  if ratio.is_none() {
    forbidden();
  }
  ratio
}

/// Whether `matrix` stands beside `primaries` and the `samples` of its set: 0, 16 and 17 need 4:4:4 chroma and one bit
/// depth, 8 one bit depth, or 4:4:4 chroma of one bit more than luma, and 12 and 13 primaries whose chromaticities are
/// stated (ITU-T H.264, section E.2.1; ITU-T H.265, section E.3.1).
fn matrix_stands(matrix: u8, primaries: u8, samples: &Samples) -> bool {
  let full = samples.format == Some(FOUR_FOUR_FOUR);
  let [luma, chroma] = samples.depths;
  let equal = luma == chroma;
  if FULL_CHROMA_MATRICES.contains(&matrix) {
    full && equal
  } else if matrix == COLOR_GREEN_ORANGE_MATRIX {
    equal || (full && chroma == luma.map(|luma| luma.saturating_add(1)))
  } else {
    !CHROMATICITY_MATRICES.contains(&matrix) || CHROMATICITY_PRIMARIES.contains(&primaries)
  }
}

/// The color that the video signal type states, its code points where it describes them, each finding given to `warn`:
/// a code point read that is reserved gives its own though the set ends before the others, and matrix coefficients that
/// cannot stand beside the primaries or the `samples` of the set are withheld with `forbidden` (the review of revision
/// 250 of plan Phase 4, task 9).
pub(crate) fn color(
  signal: &VideoSignalValues,
  samples: &Samples,
  forbidden: CodecFinding,
  warn: &mut dyn FnMut(CodecFinding),
) -> Option<ColorDescription> {
  signal.video_signal_type_present_flag.filter(|present| *present)?;
  let code_points = if signal.color_description_present_flag == Some(true) {
    [
      signal.color_primaries,
      signal.transfer_characteristics,
      signal.matrix_coefficients,
    ]
  } else {
    [Some(UNSPECIFIED_CODE_POINT); COLOR_CODE_POINTS]
  };
  if reserved(code_points.map(|code_point| code_point.unwrap_or(UNSPECIFIED_CODE_POINT))) {
    warn(RESERVED_CODE_POINT);
  }
  let [Some(primaries), Some(transfer), Some(mut matrix)] = code_points else {
    return None;
  };
  if !matrix_stands(matrix, primaries, samples) {
    warn(forbidden);
    matrix = UNSPECIFIED_CODE_POINT;
  }
  stated([primaries, transfer, matrix], signal.video_full_range_flag)
}
