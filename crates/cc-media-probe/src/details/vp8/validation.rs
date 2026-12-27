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

//! RFC 6386 section 9.1 and the VP codec ISO binding: the fields that a VP8 key frame's uncompressed data chunk and a
//! `vpcC` box can give together. The frame tag's four fields are read together, and so are each dimension and its
//! scale; only a key frame's are kept, and one of a version above 3 keeps its frame tag alone.

use super::Vp8Values;
use super::constants::{
  DIMENSION_BITS, FIRST_PARTITION_SIZE_BITS, FRAME_TYPE_BITS, KEY_FRAME, LARGEST_VERSION, SCALE_BITS, VERSION_BITS,
};
use crate::details::Shape;
use crate::details::VpCodecConfigurationDetails;
use crate::details::vp_codec_configuration::validation::shape as box_shape;

/// The shape of a VP8 header's fields, those of its frame beside those of its `vpcC` box.
pub(super) fn shape(values: &Vp8Values, configuration: Option<&VpCodecConfigurationDetails>) -> Shape {
  if !Shape::fits_width(values.frame_type, FRAME_TYPE_BITS)
    || !Shape::fits_width(values.version, VERSION_BITS)
    || !Shape::fits_width(values.first_partition_size, FIRST_PARTITION_SIZE_BITS)
    || !Shape::fits_width(values.width, DIMENSION_BITS)
    || !Shape::fits_width(values.horizontal_scale, SCALE_BITS)
    || !Shape::fits_width(values.height, DIMENSION_BITS)
    || !Shape::fits_width(values.vertical_scale, SCALE_BITS)
  {
    return Shape::Invalid;
  }
  let configuration = VpCodecConfigurationDetails::values_of(configuration);
  Shape::beside_configuration(configuration.map_or(Shape::Empty, box_shape), frame(values))
}

/// The shape of the frame's fields.
fn frame(values: &Vp8Values) -> Shape {
  let tag = values.frame_type.is_some();
  if values.version.is_some() != tag
    || values.show_frame.is_some() != tag
    || values.first_partition_size.is_some() != tag
    || values.frame_type.is_some_and(|kind| kind != KEY_FRAME)
    || values.width.is_some() != values.horizontal_scale.is_some()
    || values.height.is_some() != values.vertical_scale.is_some()
  {
    return Shape::Invalid;
  }
  if values.version.is_some_and(|version| version > LARGEST_VERSION) {
    return Shape::Future {
      stopped: values.width.is_none() && values.height.is_none(),
    };
  }
  Shape::sequence(&[tag, values.width.is_some(), values.height.is_some()])
}
