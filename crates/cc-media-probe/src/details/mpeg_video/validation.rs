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

//! ITU-T H.262, sections 6.2.2.1 to 6.2.2.5: the fields that an MPEG video sequence header and its extensions can give
//! together, as the reader keeps them. Each structure's fields come in order from its first bit, each complete once the
//! bytes that hold it are, a marker bit with the field after it and an extension's identifier with its first field;
//! the sequence extension follows a whole sequence header, and the display and scalable extensions, in either order, a
//! whole sequence extension, a cut leaving at most one structure part read.

use super::MpegVideoValues;
use super::constants::{
  BIT_RATE_EXTENSION_BITS, BIT_RATE_VALUE_BITS, BUFFER_SIZE_EXTENSION_BITS, BUFFER_SIZE_VALUE_BITS, CODE_BITS,
  CODE_POINT_BITS, DISPLAY_SIZE_BITS, FRAME_RATE_DENOMINATOR_BITS, IDENTIFIER_BITS, LAYER_BITS, MATRIX_BITS, PAIR_BITS,
  PROFILE_AND_LEVEL_BITS, SIZE_VALUE_BITS, VIDEO_FORMAT_BITS,
};
use crate::details::Shape;

/// The shape of a sequence header's fields with its extensions'.
pub(super) fn shape(values: &MpegVideoValues) -> Shape {
  if !widths_fit(values) {
    return Shape::Invalid;
  }
  let structures = [header(values), extension(values), display(values), scalable(values)];
  let [header, extension, display, scalable] = structures;
  let after_extension = display != Shape::Empty || scalable != Shape::Empty;
  if structures.contains(&Shape::Invalid)
    || (header != Shape::Complete && (extension != Shape::Empty || after_extension))
    || (extension != Shape::Complete && after_extension)
    || (display == Shape::Prefix && scalable == Shape::Prefix)
  {
    return Shape::Invalid;
  }
  if structures.contains(&Shape::Prefix) {
    Shape::Prefix
  } else {
    header
  }
}

/// Whether each field fits its width.
fn widths_fit(values: &MpegVideoValues) -> bool {
  Shape::fits_width(values.horizontal_size_value, SIZE_VALUE_BITS)
    && Shape::fits_width(values.vertical_size_value, SIZE_VALUE_BITS)
    && Shape::fits_width(values.aspect_ratio_information, CODE_BITS)
    && Shape::fits_width(values.frame_rate_code, CODE_BITS)
    && Shape::fits_width(values.bit_rate_value, BIT_RATE_VALUE_BITS)
    && Shape::fits_width(
      values.video_buffering_verifier_buffer_size_value,
      BUFFER_SIZE_VALUE_BITS,
    )
    && Shape::fits_width(values.chroma_format, PAIR_BITS)
    && Shape::fits_width(values.horizontal_size_extension, PAIR_BITS)
    && Shape::fits_width(values.vertical_size_extension, PAIR_BITS)
    && Shape::fits_width(values.bit_rate_extension, BIT_RATE_EXTENSION_BITS)
    && Shape::fits_width(values.frame_rate_extension_numerator, PAIR_BITS)
    && Shape::fits_width(values.frame_rate_extension_denominator, FRAME_RATE_DENOMINATOR_BITS)
    && Shape::fits_width(values.video_format, VIDEO_FORMAT_BITS)
    && Shape::fits_width(values.display_horizontal_size, DISPLAY_SIZE_BITS)
    && Shape::fits_width(values.display_vertical_size, DISPLAY_SIZE_BITS)
    && Shape::fits_width(values.scalable_mode, PAIR_BITS)
    && Shape::fits_width(values.layer_identifier, LAYER_BITS)
}

/// The sequence header's fields, the intra matrix with the flag after it (section 6.2.2.1).
fn header(values: &MpegVideoValues) -> Shape {
  let matrix = if values.load_intra_quantizer_matrix == Some(true) {
    MATRIX_BITS
  } else {
    0
  };
  Shape::bit_sequence(
    0,
    &[
      (SIZE_VALUE_BITS, values.horizontal_size_value.is_some()),
      (SIZE_VALUE_BITS, values.vertical_size_value.is_some()),
      (CODE_BITS, values.aspect_ratio_information.is_some()),
      (CODE_BITS, values.frame_rate_code.is_some()),
      (BIT_RATE_VALUE_BITS, values.bit_rate_value.is_some()),
      (
        BUFFER_SIZE_VALUE_BITS.saturating_add(1),
        values.video_buffering_verifier_buffer_size_value.is_some(),
      ),
      (1, values.constrained_parameters_flag.is_some()),
      (1, values.load_intra_quantizer_matrix.is_some()),
      (
        matrix.saturating_add(1),
        values.load_non_intra_quantizer_matrix.is_some(),
      ),
    ],
  )
}

/// The sequence extension's fields, its identifier with the first (section 6.2.2.3).
fn extension(values: &MpegVideoValues) -> Shape {
  Shape::bit_sequence(
    0,
    &[
      (
        IDENTIFIER_BITS.saturating_add(PROFILE_AND_LEVEL_BITS),
        values.profile_and_level_indication.is_some(),
      ),
      (1, values.progressive_sequence.is_some()),
      (PAIR_BITS, values.chroma_format.is_some()),
      (PAIR_BITS, values.horizontal_size_extension.is_some()),
      (PAIR_BITS, values.vertical_size_extension.is_some()),
      (BIT_RATE_EXTENSION_BITS, values.bit_rate_extension.is_some()),
      (
        BUFFER_SIZE_EXTENSION_BITS.saturating_add(1),
        values.video_buffering_verifier_buffer_size_extension.is_some(),
      ),
      (1, values.low_delay.is_some()),
      (PAIR_BITS, values.frame_rate_extension_numerator.is_some()),
      (
        FRAME_RATE_DENOMINATOR_BITS,
        values.frame_rate_extension_denominator.is_some(),
      ),
    ],
  )
}

/// The sequence display extension's fields, the code points where `colour_description` is set (section 6.2.2.4).
fn display(values: &MpegVideoValues) -> Shape {
  let code_point = if values.color_description == Some(true) {
    CODE_POINT_BITS
  } else {
    0
  };
  Shape::bit_sequence(
    0,
    &[
      (
        IDENTIFIER_BITS.saturating_add(VIDEO_FORMAT_BITS),
        values.video_format.is_some(),
      ),
      (1, values.color_description.is_some()),
      (code_point, values.color_primaries.is_some()),
      (code_point, values.transfer_characteristics.is_some()),
      (code_point, values.matrix_coefficients.is_some()),
      (DISPLAY_SIZE_BITS, values.display_horizontal_size.is_some()),
      (
        DISPLAY_SIZE_BITS.saturating_add(1),
        values.display_vertical_size.is_some(),
      ),
    ],
  )
}

/// The sequence scalable extension's fields that the reader keeps (section 6.2.2.5).
fn scalable(values: &MpegVideoValues) -> Shape {
  Shape::bit_sequence(
    0,
    &[
      (
        IDENTIFIER_BITS.saturating_add(PAIR_BITS),
        values.scalable_mode.is_some(),
      ),
      (LAYER_BITS, values.layer_identifier.is_some()),
    ],
  )
}
