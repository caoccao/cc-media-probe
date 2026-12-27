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

//! VP9 Bitstream & Decoding Process Specification v0.7, sections 6.2 and 7.2, with the field guide's section 5.2: the
//! normalized fields of a VP9 header. A frame gives its profile, the bit depth that its profile and `ten_or_twelve_bit`
//! give, its chroma format from `subsampling_x` and `subsampling_y`, the matrix coefficients and range of its
//! `color_space` and `color_range` (the maintainer's choice at plan Phase 4, task 6), and its frame size as the coded
//! and the visible size before container cropping; the render size stays in the details. An intra-only frame of profile
//! 0 implies 8 bits, 4:2:0 and `CS_BT_601` once its sync code is read whole, whatever cuts the fields after it (the
//! review of revision 199 of plan Phase 4, task 6, part 6a). A value that section 7.2 forbids gives no field that would
//! come from it, with a warning.

use super::Vp9Frame;
use super::constants::{
  COLOR_SPACE, COLOR_SPACE_MATRICES, COLOR_SPACE_PROFILE, IMPLIED_COLOR_SPACE, RESERVED, RESERVED_COLOR_SPACE,
  SUBSAMPLING,
};
use crate::Limit;
use crate::codecs::video::color::described;
use crate::codecs::video::constants::{EIGHT_BITS, TEN_BITS, TWELVE_BITS};
use crate::codecs::video::vp_codec_configuration::FIRST_HIGH_DEPTH_PROFILE;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::vp9::constants::{KEY_FRAME, RGB_COLOR_SPACE};
use crate::input::Budget;
use crate::model::{ChromaFormat, ChromaSubsampling, Profile, Size, UNSPECIFIED_CODE_POINT};

/// The normalized fields of a frame's uncompressed header.
pub(super) fn frame(
  frame: &Vp9Frame,
  findings: &mut Vec<CodecFinding>,
  budget: Option<&mut Budget>,
) -> Result<VideoHeader, Limit> {
  let values = &frame.values;
  if values.reserved_zero == Some(true) || values.color_reserved_zero == Some(true) {
    findings.push(RESERVED);
  }
  // An intra-only frame of profile 0 holds no color configuration and implies `CS_BT_601` once past its sync code.
  let implied = values.profile == Some(0) && values.frame_type != Some(KEY_FRAME) && frame.synchronized;
  let space = values.color_space.or(implied.then_some(IMPLIED_COLOR_SPACE));
  if space == Some(RESERVED_COLOR_SPACE) {
    findings.push(COLOR_SPACE);
  }
  let odd = values.profile.map(|profile| profile & 1 == 1);
  let red_green_blue = space == Some(RGB_COLOR_SPACE);
  let forbidden = red_green_blue && odd == Some(false);
  if forbidden {
    findings.push(COLOR_SPACE_PROFILE);
  }
  // `subsampling_x` and `subsampling_y`, as the color configuration reads or sets them.
  let subsampling = match (space, odd) {
    (Some(_), Some(false)) if !red_green_blue => Some((true, true)),
    (Some(_), Some(true)) if red_green_blue => Some((false, false)),
    (Some(_), Some(true)) => values.subsampling_x.zip(values.subsampling_y),
    _ => None,
  };
  let chroma_format = subsampling.and_then(|(horizontal, vertical)| {
    if odd == Some(true) && horizontal && vertical {
      findings.push(SUBSAMPLING);
      return None;
    }
    Some(match (horizontal, vertical) {
      (true, true) => ChromaFormat::Chroma420,
      (true, false) => ChromaFormat::Chroma422,
      (false, false) => ChromaFormat::Chroma444,
      (false, true) => ChromaFormat::Other(ChromaSubsampling::of_factors(0, 1)),
    })
  });
  let matrix = space.and_then(|space| {
    COLOR_SPACE_MATRICES
      .iter()
      .find(|(known, _)| *known == space)
      .map(|&(_, matrix)| matrix)
  });
  let range = if red_green_blue { Some(true) } else { values.color_range };
  let color = (!forbidden)
    .then(|| {
      let code_points = [
        UNSPECIFIED_CODE_POINT,
        UNSPECIFIED_CODE_POINT,
        matrix.unwrap_or(UNSPECIFIED_CODE_POINT),
      ];
      described(code_points, range, findings)
    })
    .flatten();
  let (Some(budget), Some(profile)) = (budget, values.profile) else {
    return Ok(VideoHeader::default());
  };
  let bit_depth = if profile < FIRST_HIGH_DEPTH_PROFILE {
    Some(u64::from(EIGHT_BITS))
  } else {
    values
      .ten_or_twelve_bit
      .map(|twelve| u64::from(if twelve { TWELVE_BITS } else { TEN_BITS }))
  };
  let size = values
    .frame_width_minus_one
    .zip(values.frame_height_minus_one)
    .and_then(|(width, height)| Size::new(u64::from(width).saturating_add(1), u64::from(height).saturating_add(1)));
  Ok(VideoHeader {
    profile: Some(Profile::retained(None, Some(u64::from(profile)), budget)?),
    coded_size: size,
    visible_size: size,
    bit_depth,
    chroma_format,
    color,
    ..VideoHeader::default()
  })
}
