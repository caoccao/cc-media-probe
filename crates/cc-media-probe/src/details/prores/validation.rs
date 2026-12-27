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

//! SMPTE RDD 36, sections 5.1, 5.1.1 and 6.1.1: the fields that a ProRes frame's header can give together, as its
//! reader keeps them. The frame's size leads where an ISO sample holds it, and the frame header's fields follow in
//! order, each byte's fields together. The reader stops malformed at the field whose value shows that the rest cannot
//! fit: a frame too short for a header through its version, a header too short for its version or longer than its
//! frame, a header of version 0 or 1 too short for its fixed fields, and one too short for the matrices that its flags
//! load; a later version keeps the fields through it alone.

use super::ProResValues;
use super::constants::{
  ALPHA_CHANNEL_TYPE_BITS, CHROMA_FORMAT_BITS, CODE_BITS, FIXED_HEADER_LENGTH, FRAME_PREFIX_LENGTH,
  INTERLACE_MODE_BITS, LARGEST_VERSION, MATRIX_LENGTH, SHORTEST_FRAME, VERSION_END,
};
use crate::details::Shape;

/// The shape of a ProRes frame header's fields.
pub(super) fn shape(values: &ProResValues) -> Shape {
  if !Shape::fits_width(values.chroma_format, CHROMA_FORMAT_BITS)
    || !Shape::fits_width(values.interlace_mode, INTERLACE_MODE_BITS)
    || !Shape::fits_width(values.aspect_ratio_information, CODE_BITS)
    || !Shape::fits_width(values.frame_rate_code, CODE_BITS)
    || !Shape::fits_width(values.alpha_channel_type, ALPHA_CHANNEL_TYPE_BITS)
    || values.chroma_format.is_some() != values.interlace_mode.is_some()
    || values.aspect_ratio_information.is_some() != values.frame_rate_code.is_some()
    || values.load_luma_quantization_matrix.is_some() != values.load_chroma_quantization_matrix.is_some()
  {
    return Shape::Invalid;
  }
  let header = Shape::sequence(&[
    values.frame_header_size.is_some(),
    values.bitstream_version.is_some(),
    values.encoder_identifier.is_some(),
    values.horizontal_size.is_some(),
    values.vertical_size.is_some(),
    values.chroma_format.is_some(),
    values.aspect_ratio_information.is_some(),
    values.color_primaries.is_some(),
    values.transfer_characteristic.is_some(),
    values.matrix_coefficients.is_some(),
    values.alpha_channel_type.is_some(),
    values.load_luma_quantization_matrix.is_some(),
  ]);
  if header == Shape::Invalid {
    return Shape::Invalid;
  }
  let frame = values.frame_size;
  if frame.is_some_and(|size| size < SHORTEST_FRAME) {
    return last(header == Shape::Empty);
  }
  if let Some(size) = values.frame_header_size {
    let overruns = frame.is_some_and(|frame| u32::from(size).saturating_add(FRAME_PREFIX_LENGTH) > frame);
    if size < VERSION_END || overruns {
      return last(values.bitstream_version.is_none());
    }
  }
  let stops_at_version = values.encoder_identifier.is_none();
  if let Some(version) = values.bitstream_version {
    if version > LARGEST_VERSION {
      return Shape::Future {
        stopped: stops_at_version,
      };
    }
    if values.frame_header_size.is_some_and(|size| size < FIXED_HEADER_LENGTH) {
      return last(stops_at_version);
    }
  }
  if let (Some(luma), Some(chroma), Some(size)) = (
    values.load_luma_quantization_matrix,
    values.load_chroma_quantization_matrix,
    values.frame_header_size,
  ) {
    let matrices = u16::from(luma).saturating_add(u16::from(chroma));
    if size < FIXED_HEADER_LENGTH.saturating_add(matrices.saturating_mul(MATRIX_LENGTH)) {
      return Shape::Malformed;
    }
  }
  match header {
    Shape::Empty if frame.is_some() => Shape::Prefix,
    other => other,
  }
}

/// A field whose value shows the frame malformed, which must be the last field kept.
fn last(is_last: bool) -> Shape {
  if is_last { Shape::Malformed } else { Shape::Invalid }
}
