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

//! VP9 Bitstream & Decoding Process Specification v0.7, sections 6.2 and 7.2, and the VP codec ISO binding: the fields
//! that the uncompressed header of a VP9 key frame or intra-only frame and a `vpcC` box can give together. The header's
//! fields follow their order from the first bit, after `frame_marker`, each that the frame's branch leaves out absent;
//! `frame_sync_code`, which is not kept, belongs to the field after it, and a cut falls where the next field needs a
//! byte that the header does not hold. A frame that shows an earlier one or refers to earlier ones keeps nothing.

use super::Vp9Values;
use super::constants::{
  COLOR_SPACE_BITS, DIMENSION_BITS, FIRST_HIGH_DEPTH_PROFILE, FRAME_MARKER_BITS, KEY_FRAME, PROFILE_BITS,
  REFRESH_FRAME_FLAGS_BITS, RESERVED_PROFILE, RESET_FRAME_CONTEXT_BITS, RGB_COLOR_SPACE, SYNCHRONIZATION_CODE_BITS,
};
use crate::details::Shape;
use crate::details::VpCodecConfigurationDetails;
use crate::details::vp_codec_configuration::validation::shape as box_shape;

/// The shape of a VP9 header's fields, those of its frame beside those of its `vpcC` box.
pub(super) fn shape(values: &Vp9Values, configuration: Option<&VpCodecConfigurationDetails>) -> Shape {
  if !Shape::fits_width(values.profile, PROFILE_BITS)
    || !Shape::fits_width(values.frame_type, 1)
    || !Shape::fits_width(values.reset_frame_context, RESET_FRAME_CONTEXT_BITS)
    || !Shape::fits_width(values.color_space, COLOR_SPACE_BITS)
  {
    return Shape::Invalid;
  }
  let configuration = VpCodecConfigurationDetails::values_of(configuration);
  Shape::beside_configuration(configuration.map_or(Shape::Empty, box_shape), frame(values))
}

/// The shape of the frame's fields.
fn frame(values: &Vp9Values) -> Shape {
  let key = values.frame_type == Some(KEY_FRAME);
  let shown = values.show_frame == Some(true);
  // A frame that shows an earlier one, or an inter frame, holds no header and keeps nothing.
  if values.show_existing_frame == Some(true) || values.intra_only == Some(false) || (!key && shown) {
    return Shape::Invalid;
  }
  let profile = values.profile;
  let odd = profile.is_some_and(|profile| profile & 1 == 1);
  let width = |condition: bool, bits: u32| if condition { bits } else { 0 };
  let mut fields = vec![
    (PROFILE_BITS, profile.is_some()),
    (
      width(profile == Some(RESERVED_PROFILE), 1),
      values.reserved_zero.is_some(),
    ),
    (1, values.show_existing_frame.is_some()),
    (1, values.frame_type.is_some()),
    (1, values.show_frame.is_some()),
    (1, values.error_resilient_mode.is_some()),
  ];
  // Each field of every branch stays in the order of the syntax: one that the frame's branch does not read has no
  // width, so that it must be absent.
  let inter = values.frame_type.is_some() && !key;
  let resilient = values.error_resilient_mode == Some(false);
  fields.extend([
    (
      width(inter && values.show_frame == Some(false), 1),
      values.intra_only.is_some(),
    ),
    (
      width(inter && resilient, RESET_FRAME_CONTEXT_BITS),
      values.reset_frame_context.is_some(),
    ),
  ]);
  let synchronized = fields.len();
  let configured = key || (inter && profile.is_some_and(|profile| profile > 0));
  let red_green_blue = values.color_space == Some(RGB_COLOR_SPACE);
  let known = values.color_space.is_some();
  fields.extend([
    (
      width(
        configured && profile.is_some_and(|profile| profile >= FIRST_HIGH_DEPTH_PROFILE),
        1,
      ),
      values.ten_or_twelve_bit.is_some(),
    ),
    (width(configured, COLOR_SPACE_BITS), known),
    (width(known && !red_green_blue, 1), values.color_range.is_some()),
    (
      width(odd && known && !red_green_blue, 1),
      values.subsampling_x.is_some(),
    ),
    (
      width(odd && known && !red_green_blue, 1),
      values.subsampling_y.is_some(),
    ),
    (width(odd && known, 1), values.color_reserved_zero.is_some()),
    (
      width(inter, REFRESH_FRAME_FLAGS_BITS),
      values.refresh_frame_flags.is_some(),
    ),
  ]);
  let different = values.render_and_frame_size_different == Some(true);
  fields.extend([
    (DIMENSION_BITS, values.frame_width_minus_one.is_some()),
    (DIMENSION_BITS, values.frame_height_minus_one.is_some()),
    (1, values.render_and_frame_size_different.is_some()),
    (
      width(different, DIMENSION_BITS),
      values.render_width_minus_one.is_some(),
    ),
    (
      width(different, DIMENSION_BITS),
      values.render_height_minus_one.is_some(),
    ),
  ]);
  // The sync code belongs to the first field that the frame's branch reads after it.
  if values.frame_type.is_some()
    && let Some(field) = fields.iter_mut().skip(synchronized).find(|(bits, _)| *bits > 0)
  {
    field.0 = field.0.saturating_add(SYNCHRONIZATION_CODE_BITS);
  }
  Shape::bit_sequence(FRAME_MARKER_BITS, &fields)
}
