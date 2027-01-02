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

//! The fields that a `vpcC` box can give together (`webm-vp-codec-isobmff`, "VP Codec Configuration Box"): the
//! version and flags of its full box, then its record's fields in order, the three that share a byte read together, a
//! cut leaving the fields after it absent, and a box of another version keeping its version alone; a box holds its
//! version, which the parser reads first (consistency check, section 8).

use super::constants::SUPPORTED_VERSION;
use super::{VpCodecConfigurationDetails, VpCodecConfigurationValues};
use crate::details::Shape;
use crate::details::versions::holds_only;

/// The shape of the fields of a `vpcC` box.
pub(crate) fn shape(values: &VpCodecConfigurationValues) -> Shape {
  if !super::form::fits(values) {
    return Shape::Invalid;
  }
  if values.version.is_some_and(|version| version != SUPPORTED_VERSION) {
    return Shape::Future {
      stopped: holds_only!(values, VpCodecConfigurationValues, [version]),
    };
  }
  let shared = values.bit_depth.is_some();
  if values.chroma_subsampling.is_some() != shared || values.video_full_range_flag.is_some() != shared {
    return Shape::Invalid;
  }
  let fields = Shape::sequence(&[
    values.version.is_some(),
    values.flags.is_some(),
    values.profile.is_some(),
    values.level.is_some(),
    shared,
    values.color_primaries.is_some(),
    values.transfer_characteristics.is_some(),
    values.matrix_coefficients.is_some(),
    values.initialization_data_size.is_some(),
  ]);
  // A record is kept once its version is read, so an empty one was never a box's.
  if fields == Shape::Empty { Shape::Invalid } else { fields }
}

/// The shape of a header's fields, `Invalid` unless its own `fits`: those of its box, where it has one, and then those
/// of its frame, of the shape `frame`.
pub(crate) fn before_frame(fits: bool, configuration: Option<&VpCodecConfigurationDetails>, frame: Shape) -> Shape {
  if !fits {
    return Shape::Invalid;
  }
  let values = VpCodecConfigurationDetails::values_of(configuration);
  values.map_or(Shape::Empty, shape).followed_by(frame)
}

/// VP Codec ISO Media File Format Binding, `VPCodecConfigurationRecord`. The two sitings of 4:2:0
/// describe the same plane ratios.
pub(crate) fn sampling(code: u8) -> crate::model::ChromaFormat {
  super::constants::CHROMA_FORMATS
    .iter()
    .find(|(known, _)| *known == code)
    .map_or(crate::model::ChromaFormat::Chroma420, |(_, format)| format.clone())
}

/// The identity matrix requires 4:4:4 in the VP binding. VP8 always uses 4:2:0 (RFC 6386 section 2).
pub(crate) fn vp8_matrix(code: u8) -> bool {
  code != 0
}

/// The VP9 profile, when defined, determines whether the depth must exceed eight bits.
pub(crate) fn vp9_depth(profile: Option<u8>, depth: u8) -> bool {
  use crate::details::vp9::constants::{EIGHT_BITS, FIRST_HIGH_DEPTH_PROFILE, RESERVED_PROFILE};
  let high = profile
    .filter(|&number| number <= RESERVED_PROFILE)
    .map(|number| number >= FIRST_HIGH_DEPTH_PROFILE);
  super::constants::BIT_DEPTHS.contains(&depth) && high.is_none_or(|high| high == (depth != EIGHT_BITS))
}

/// The subsampling must agree with the profile. The identity matrix requires full resolution.
pub(crate) fn vp9_chroma(profile: Option<u8>, matrix: Option<u8>, chroma: u8) -> bool {
  use super::constants::{CHROMA_420_COLOCATED, CHROMA_444};
  let known = profile.filter(|&number| number <= crate::details::vp9::constants::RESERVED_PROFILE);
  let profiled = known.is_none_or(|number| (chroma <= CHROMA_420_COLOCATED) == (number & 1 == 0));
  chroma <= CHROMA_444 && profiled && (matrix != Some(0) || chroma == CHROMA_444)
}
