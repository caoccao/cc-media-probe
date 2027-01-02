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

//! The values that each field of an H.266 parameter set and of the activation can have by itself (ITU-T H.266, sections
//! 7.3.2.3 to 7.3.2.5, 7.3.3 and 7.3.5; ITU-T H.274, section 7.2), which is all that the reader of the form asks of it,
//! in a record alone as in its details (JSON guide section 8.13). The mask of the sublayers takes every value of its
//! type here, since another field states how many sublayers there are.

#[cfg(feature = "serde")]
use super::H266ActivationDetails;
#[cfg(feature = "serde")]
use super::constants::{ACTIVATION_MESSAGE, PICTURE_MESSAGE, SEQUENCE_MESSAGE, VIDEO_MESSAGE};
use super::constants::{
  EXTENSION_RESERVED_BITS, LAYER_COUNT_BITS, PAIR_BITS, PICTURE_IDENTIFIER_BITS, PROFILE_BITS, SET_IDENTIFIER_BITS,
};
use super::{H266PictureParameterSetFields, H266SequenceParameterSetFields, H266VideoParameterSetFields};
use crate::details::parameter_sets::constants::SUBLAYER_COUNT_BITS;
use crate::details::widths::{codes_fit, fits_width};

/// Whether each field of a video parameter set fits its syntax element.
pub(super) fn video_fits(fields: &H266VideoParameterSetFields) -> bool {
  let identifier = fields.video_parameter_set_identifier.map(|identifier| identifier.0);
  fits_width(identifier, SET_IDENTIFIER_BITS)
    && fits_width(fields.maximum_layers_minus_one, LAYER_COUNT_BITS)
    && fits_width(fields.maximum_sublayers_minus_one, SUBLAYER_COUNT_BITS)
}

/// Whether each field of a sequence parameter set fits its syntax element.
pub(super) fn sequence_fits(fields: &H266SequenceParameterSetFields) -> bool {
  let identifiers = [
    fields.sequence_parameter_set_identifier,
    fields.video_parameter_set_identifier,
  ];
  let codes = [
    fields.maximum_picture_width_in_luma_samples,
    fields.maximum_picture_height_in_luma_samples,
    fields.conformance_window_left_offset,
    fields.conformance_window_right_offset,
    fields.conformance_window_top_offset,
    fields.conformance_window_bottom_offset,
    fields.number_of_subpictures_minus_one,
    fields.bit_depth_minus_eight,
    fields.elemental_duration_in_ticks_minus_one,
    fields.video_usability_information_payload_size_minus_one,
    fields.chroma_sample_location_type_frame,
    fields.chroma_sample_location_type_top_field,
    fields.chroma_sample_location_type_bottom_field,
  ];
  identifiers
    .into_iter()
    .flatten()
    .all(|identifier| fits_width(Some(identifier.0), SET_IDENTIFIER_BITS))
    && codes_fit(&codes, &[])
    && fits_width(fields.maximum_sublayers_minus_one, SUBLAYER_COUNT_BITS)
    && fits_width(fields.chroma_format_indication, PAIR_BITS)
    && fits_width(fields.log2_coding_tree_unit_size_minus_five, PAIR_BITS)
    && fits_width(fields.profile_indication, PROFILE_BITS)
    && fits_width(fields.extension_reserved_bits, EXTENSION_RESERVED_BITS)
}

/// Whether each field of a picture parameter set fits its syntax element.
pub(super) fn picture_fits(fields: &H266PictureParameterSetFields) -> bool {
  let picture = fields.picture_parameter_set_identifier.map(|identifier| identifier.0);
  let sequence = fields.sequence_parameter_set_identifier.map(|identifier| identifier.0);
  let sizes = [
    fields.picture_width_in_luma_samples,
    fields.picture_height_in_luma_samples,
  ];
  fits_width(picture, PICTURE_IDENTIFIER_BITS) && fits_width(sequence, SET_IDENTIFIER_BITS) && codes_fit(&sizes, &[])
}

/// The rule of a video parameter set's own fields, alone as inside the details (`api.md` section 3.3).
#[cfg(feature = "serde")]
pub(super) fn check_video(fields: &H266VideoParameterSetFields) -> Result<(), &'static str> {
  video_fits(fields).then_some(()).ok_or(VIDEO_MESSAGE)
}

/// The rule of a sequence parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_sequence(fields: &H266SequenceParameterSetFields) -> Result<(), &'static str> {
  sequence_fits(fields).then_some(()).ok_or(SEQUENCE_MESSAGE)
}

/// The rule of a picture parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_picture(fields: &H266PictureParameterSetFields) -> Result<(), &'static str> {
  picture_fits(fields).then_some(()).ok_or(PICTURE_MESSAGE)
}

/// The rule of the activation: an identifier that an Exp-Golomb code within 31 leading zero bits gives.
#[cfg(feature = "serde")]
pub(super) fn check_activation(activation: &H266ActivationDetails) -> Result<(), &'static str> {
  let identifier = Some(activation.picture_parameter_set_identifier());
  codes_fit(&[identifier], &[]).then_some(()).ok_or(ACTIVATION_MESSAGE)
}
