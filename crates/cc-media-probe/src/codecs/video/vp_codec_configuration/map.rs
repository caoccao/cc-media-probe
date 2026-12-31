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

//! VP Codec ISO Media File Format Binding v1.0, "VP Codec Configuration Box", with the field guide's section 5.2: the
//! normalized fields of a `vpcC` box, which states them as the bitstream does (field guide section 5). VP8's profile is
//! its frame tag's version, so the box gives VP8 none, its own profile kept in the details; VP8 is 8-bit 4:2:0 in every
//! container (RFC 6386 section 2), and a box that says otherwise only warns. A value that the binding, the codec or the
//! profile does not allow is kept in the details and gives no normalized field, with a warning that names it (the
//! maintainer's choice of 2026-12-10).

use super::constants::{
  BIT_DEPTH, CHROMA_SUBSAMPLING, FLAGS, INITIALIZATION_DATA, LEVEL, LEVEL_DIVISOR, PROFILE, UNDEFINED_LEVEL,
};
use super::rules::{VpCodec, chroma_allowed, depth_allowed, level_listed, profile_defined};
use crate::Limit;
use crate::codecs::video::color::described;
use crate::codecs::video::constants::EIGHT_BITS;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::vp_codec_configuration::VpCodecConfigurationValues;
use crate::details::vp_codec_configuration::validation::vp8_matrix;
use crate::input::Budget;
use crate::model::{ChromaFormat, Level, Profile, UNSPECIFIED_CODE_POINT};

/// The normalized fields of the `vpcC` box `values` of `codec`, with a warning for each value that its rules do not
/// allow; without a budget, the warnings alone.
pub(crate) fn normalized(
  codec: VpCodec,
  values: &VpCodecConfigurationValues,
  findings: &mut Vec<CodecFinding>,
  budget: Option<&mut Budget>,
) -> Result<VideoHeader, Limit> {
  if values.flags.is_some_and(|flags| flags != 0) {
    findings.push(FLAGS);
  }
  let profile = values.profile.filter(|&profile| profile_defined(codec, profile));
  if values.profile != profile {
    findings.push(PROFILE);
  }
  let level = values.level.filter(|&level| level_listed(level));
  if values.level != level {
    findings.push(LEVEL);
  }
  let depth = values.bit_depth.filter(|&depth| depth_allowed(codec, profile, depth));
  if values.bit_depth != depth {
    findings.push(BIT_DEPTH);
  }
  let matrix = values.matrix_coefficients;
  let chroma = values
    .chroma_subsampling
    .filter(|&chroma| chroma_allowed(codec, profile, matrix, chroma));
  if values.chroma_subsampling != chroma {
    findings.push(CHROMA_SUBSAMPLING);
  }
  if values.initialization_data_size.is_some_and(|size| size != 0) {
    findings.push(INITIALIZATION_DATA);
  }
  let stated = |code_point: Option<u8>| code_point.unwrap_or(UNSPECIFIED_CODE_POINT);
  let code_points = [
    stated(values.color_primaries),
    stated(values.transfer_characteristics),
    // Keep the original matrix for the chroma warning above. VP8's fixed sampling wins.
    stated(matrix.filter(|&code| codec != VpCodec::Vp8 || vp8_matrix(code))),
  ];
  let color = described(code_points, values.video_full_range_flag, findings);
  let Some(budget) = budget else {
    return Ok(VideoHeader::default());
  };
  let (bit_depth, chroma_format) = match codec {
    VpCodec::Vp8 => (Some(EIGHT_BITS), Some(ChromaFormat::Chroma420)),
    // Both 4:2:0 sitings give 4:2:0.
    VpCodec::Vp9 => (
      depth,
      chroma.map(crate::details::vp_codec_configuration::validation::sampling),
    ),
  };
  let profile = match codec {
    VpCodec::Vp8 => None,
    VpCodec::Vp9 => profile
      .map(|profile| Profile::retained(None, Some(u64::from(profile)), budget))
      .transpose()?,
  };
  let level = level
    .filter(|&level| level != UNDEFINED_LEVEL)
    .map(|level| named_level(level, budget))
    .transpose()?;
  Ok(VideoHeader {
    profile,
    level,
    bit_depth: bit_depth.map(u64::from),
    chroma_format,
    color,
    ..VideoHeader::default()
  })
}

/// The level of a listed `level`, ten times the level: the name of 41 is "4.1", and that of 50 "5".
fn named_level(level: u8, budget: &mut Budget) -> Result<Level, Limit> {
  let major = level.checked_div(LEVEL_DIVISOR).unwrap_or_default();
  let minor = level.checked_rem(LEVEL_DIVISOR).unwrap_or_default();
  let name = if minor == 0 {
    format!("{major}")
  } else {
    format!("{major}.{minor}")
  };
  Level::retained(Some(&name), Some(u64::from(level)), budget)
}
