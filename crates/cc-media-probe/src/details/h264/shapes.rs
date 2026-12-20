/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, E.1.1 and E.1.2, and the committed description of ISO/IEC 14496-15,
//! section 2: the fields that one parameter set, one `hrd_parameters()` or one configuration record can give, as the
//! reader keeps them. Each record's fields follow the order of its syntax along the branch that its values take, each
//! that the branch leaves out absent, the fields of one byte present together, and a cut, or the field that shows the
//! record malformed, leaves those after it absent; a buffer count above 31 shows its set malformed. The rules of the
//! details as a whole are `validation`'s.

use super::constants::{
  BIPREDICTION_BITS, DELAY_LENGTH_BITS, EIGHT_BY_EIGHT_LISTS, EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR, EXTENSION_PROFILES,
  FIVE_RESERVED_BITS, FOUR_FOUR_FOUR, LARGEST_BUFFER_COUNT_MINUS_ONE, PAIR_BITS, PICTURE_LISTS, RECORD_DEPTH_BITS,
  RECORD_VERSION, REFERENCE_INDICATION_BITS, RESERVED_ZERO_BITS, SCALE_BITS, SEQUENCE_LISTS,
  SEQUENCE_LISTS_FOUR_FOUR_FOUR, SET_COUNT_BITS, SIX_RESERVED_BITS, THREE_RESERVED_BITS, VIDEO_FORMAT_BITS,
};
use super::layout::{Item, Role, picture_items, sequence_items};
use super::{
  H264ConfigurationRecordValues, H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields,
  H264SequenceParameterSetFields,
};
use crate::details::Shape;
use crate::details::ordered::{Field, ordered};

/// The field of the rules that `item` gives.
fn field(item: Item) -> Field {
  match (item.taken, item.role) {
    (false, _) => Field::Absent(item.present),
    (true, Role::Optional) => Field::Optional(item.present),
    (true, _) => Field::Required(item.present),
  }
}

/// Whether no value of `numbers` is the one that an Exp-Golomb code within 31 leading zero bits never gives (section
/// 9.1): `u32::MAX` for a `ue(v)`, `i32::MIN` for an `se(v)`.
pub(super) fn codes_fit(unsigned: &[Option<u32>], signed: &[Option<i32>]) -> bool {
  !unsigned.contains(&Some(u32::MAX)) && !signed.contains(&Some(i32::MIN))
}

/// Whether each field of `decoder` fits its syntax element and the buffers' values come with their count.
fn decoder_fits(decoder: Option<&H264HypotheticalReferenceDecoderValues>) -> bool {
  decoder.is_none_or(|decoder| {
    decoder.coded_picture_buffer_count_minus_one.is_some()
      && codes_fit(&[decoder.coded_picture_buffer_count_minus_one], &[])
      && Shape::fits_width(decoder.bit_rate_scale, SCALE_BITS)
      && Shape::fits_width(decoder.coded_picture_buffer_size_scale, SCALE_BITS)
      && [
        decoder.initial_coded_picture_buffer_removal_delay_length_minus_one,
        decoder.coded_picture_buffer_removal_delay_length_minus_one,
        decoder.decoded_picture_buffer_output_delay_length_minus_one,
        decoder.time_offset_length,
      ]
      .into_iter()
      .all(|length| Shape::fits_width(length, DELAY_LENGTH_BITS))
      && [
        decoder.bit_rate_values_minus_one,
        decoder.coded_picture_buffer_size_values_minus_one,
      ]
      .iter()
      .all(|values| !values.as_slice().contains(&u32::MAX))
      && buffers_fit(decoder)
  })
}

/// Whether the lists of `decoder`'s buffers hold no more values than its count gives buffers.
fn buffers_fit(decoder: &H264HypotheticalReferenceDecoderValues) -> bool {
  let buffers = decoder.coded_picture_buffer_count_minus_one.map_or(0, |count| {
    usize::try_from(count).unwrap_or(usize::MAX).saturating_add(1)
  });
  decoder.bit_rate_values_minus_one.as_slice().len() <= buffers
    && decoder.coded_picture_buffer_size_values_minus_one.as_slice().len() <= buffers
    && decoder.constant_bit_rate_flags.as_slice().len() <= buffers
}

/// Whether each field of a sequence parameter set fits its syntax element.
fn sequence_widths<Origin>(fields: &H264SequenceParameterSetFields<Origin>) -> bool {
  let lists = if fields.chroma_format_indication == Some(FOUR_FOUR_FOUR) {
    SEQUENCE_LISTS_FOUR_FOUR_FOUR
  } else {
    SEQUENCE_LISTS
  };
  let unsigned = [
    fields.sequence_parameter_set_identifier.map(|identifier| identifier.0),
    fields.chroma_format_indication,
    fields.bit_depth_luma_minus_eight,
    fields.bit_depth_chroma_minus_eight,
    fields.log2_maximum_frame_number_minus_four,
    fields.picture_order_count_type,
    fields.log2_maximum_picture_order_count_least_significant_bits_minus_four,
    fields.number_of_reference_frames_in_picture_order_count_cycle,
    fields.maximum_number_of_reference_frames,
    fields.picture_width_in_macroblocks_minus_one,
    fields.picture_height_in_map_units_minus_one,
    fields.frame_crop_left_offset,
    fields.frame_crop_right_offset,
    fields.frame_crop_top_offset,
    fields.frame_crop_bottom_offset,
    fields.chroma_sample_location_type_top_field,
    fields.chroma_sample_location_type_bottom_field,
    fields.maximum_bytes_per_picture_denominator,
    fields.maximum_bits_per_macroblock_denominator,
    fields.log2_maximum_motion_vector_length_horizontal,
    fields.log2_maximum_motion_vector_length_vertical,
    fields.maximum_number_of_reorder_frames,
    fields.maximum_decoded_frame_buffering,
  ];
  let signed = [
    fields.offset_for_non_reference_picture,
    fields.offset_for_top_to_bottom_field,
  ];
  // The six constraint set flags stand in the high bits, above `reserved_zero_2bits`.
  let flags_fit = fields
    .constraint_set_flags
    .is_none_or(|flags| flags.trailing_zeros() >= RESERVED_ZERO_BITS);
  codes_fit(&unsigned, &signed)
    && flags_fit
    && Shape::fits_width(
      fields.network_abstraction_layer_reference_indication,
      REFERENCE_INDICATION_BITS,
    )
    && Shape::fits_width(fields.reserved_zero_bits, RESERVED_ZERO_BITS)
    && Shape::fits_width(fields.sequence_scaling_list_present_flags, lists)
    && Shape::fits_width(fields.video_format, VIDEO_FORMAT_BITS)
    && decoder_fits(fields.network_abstraction_layer_hypothetical_reference_decoder.as_ref())
    && decoder_fits(fields.video_coding_layer_hypothetical_reference_decoder.as_ref())
}

/// The shape of a sequence parameter set's fields: `Invalid` where they follow no branch of its syntax, and `Malformed`
/// where an HRD's buffer count beyond 31 stops the reader, the last field kept (section E.1.2).
pub(super) fn sequence_shape<Origin>(fields: &H264SequenceParameterSetFields<Origin>) -> Shape {
  if !sequence_widths(fields) {
    return Shape::Invalid;
  }
  let shape = ordered(&kept_order(|visit| sequence_items(fields, visit)));
  let beyond = [
    fields.network_abstraction_layer_hypothetical_reference_decoder,
    fields.video_coding_layer_hypothetical_reference_decoder,
  ]
  .iter()
  .flatten()
  .filter_map(|decoder| decoder.coded_picture_buffer_count_minus_one)
  .any(|count| count > LARGEST_BUFFER_COUNT_MINUS_ONE);
  if beyond { shape.at_bad_size(false) } else { shape }
}

/// The fields that the details keep of a walk, in the order of the syntax.
fn kept_order(walk: impl FnOnce(&mut dyn FnMut(Item))) -> Vec<Field> {
  let mut order = Vec::new();
  walk(&mut |item: Item| {
    if item.role != Role::Run {
      order.push(field(item));
    }
  });
  order
}

/// The shape of a picture parameter set's fields: `Invalid` where they follow no branch of its syntax. Its 8 by 8
/// scaling lists are those that `four_four_four` gives, whether the sequence parameter set that it names is 4:4:4 where
/// the reader knew it, and may be either number where not known here.
pub(super) fn picture_shape<Origin>(
  fields: &H264PictureParameterSetFields<Origin>,
  four_four_four: Option<bool>,
) -> Shape {
  let unsigned = [
    fields.picture_parameter_set_identifier.map(|identifier| identifier.0),
    fields.sequence_parameter_set_identifier.map(|identifier| identifier.0),
    fields.number_of_slice_groups_minus_one,
    fields.slice_group_map_type,
    fields.slice_group_change_rate_minus_one,
    fields.picture_size_in_map_units_minus_one,
    fields.number_of_reference_indices_in_list_0_default_active_minus_one,
    fields.number_of_reference_indices_in_list_1_default_active_minus_one,
  ];
  let signed = [
    fields.picture_initial_quantization_parameter_minus_26,
    fields.picture_initial_switching_quantization_parameter_minus_26,
    fields.chroma_quantization_parameter_index_offset,
    fields.second_chroma_quantization_parameter_index_offset,
  ];
  if !codes_fit(&unsigned, &signed)
    || !Shape::fits_width(
      fields.network_abstraction_layer_reference_indication,
      REFERENCE_INDICATION_BITS,
    )
    || !Shape::fits_width(fields.weighted_biprediction_indication, BIPREDICTION_BITS)
  {
    return Shape::Invalid;
  }
  let order = kept_order(|visit| picture_items(fields, four_four_four, visit));
  let eight = match (fields.transform_8_by_8_mode_flag, four_four_four) {
    (Some(true), Some(false)) => EIGHT_BY_EIGHT_LISTS,
    (Some(true), _) => EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR,
    _ => 0,
  };
  if Shape::fits_width(
    fields.picture_scaling_list_present_flags,
    PICTURE_LISTS.saturating_add(eight),
  ) {
    ordered(&order)
  } else {
    Shape::Invalid
  }
}

/// The shape of a configuration record's own fields: `Future` for another version, whose fields keep their widths alone,
/// since a newer reader may have read the record whole, whatever members of it this version knows, and which stopped at
/// its version where it keeps that alone (`json-output.md` section 9; the review of revision 220 of plan Phase 4, task
/// 8).
pub(super) fn configuration_shape(values: &H264ConfigurationRecordValues) -> Shape {
  let Some(version) = values.configuration_version else {
    return if *values == H264ConfigurationRecordValues::default() {
      Shape::Empty
    } else {
      Shape::Invalid
    };
  };
  let widths = Shape::fits_width(values.reserved_before_length_size, SIX_RESERVED_BITS)
    && Shape::fits_width(values.length_size_minus_one, PAIR_BITS)
    && Shape::fits_width(values.reserved_before_sequence_parameter_set_count, THREE_RESERVED_BITS)
    && Shape::fits_width(values.number_of_sequence_parameter_sets, SET_COUNT_BITS)
    && Shape::fits_width(values.reserved_before_chroma_format, SIX_RESERVED_BITS)
    && Shape::fits_width(values.chroma_format, PAIR_BITS)
    && Shape::fits_width(values.reserved_before_bit_depth_luma, FIVE_RESERVED_BITS)
    && Shape::fits_width(values.bit_depth_luma_minus_eight, RECORD_DEPTH_BITS)
    && Shape::fits_width(values.reserved_before_bit_depth_chroma, FIVE_RESERVED_BITS)
    && Shape::fits_width(values.bit_depth_chroma_minus_eight, RECORD_DEPTH_BITS);
  if !widths {
    return Shape::Invalid;
  }
  if version != RECORD_VERSION {
    let alone = H264ConfigurationRecordValues {
      configuration_version: Some(version),
      ..H264ConfigurationRecordValues::default()
    };
    return Shape::Future {
      stopped: *values == alone,
    };
  }
  // The reserved bits and the field that share a byte are read together.
  let bytes = [
    (
      values.reserved_before_length_size.is_some(),
      values.length_size_minus_one.is_some(),
    ),
    (
      values.reserved_before_sequence_parameter_set_count.is_some(),
      values.number_of_sequence_parameter_sets.is_some(),
    ),
    (
      values.reserved_before_chroma_format.is_some(),
      values.chroma_format.is_some(),
    ),
    (
      values.reserved_before_bit_depth_luma.is_some(),
      values.bit_depth_luma_minus_eight.is_some(),
    ),
    (
      values.reserved_before_bit_depth_chroma.is_some(),
      values.bit_depth_chroma_minus_eight.is_some(),
    ),
  ];
  if bytes.iter().any(|(reserved, field)| reserved != field) {
    return Shape::Invalid;
  }
  let [(sizes, _), (counts, _), (extended, _), (luma, _), (depth, _)] = bytes;
  let extension = values
    .profile_indication
    .is_some_and(|profile| EXTENSION_PROFILES.contains(&profile));
  let unread = values.unread_bytes.is_some();
  if extension && unread && !extended {
    // A record of a profile with the extension reads it before any bytes after its picture parameter sets.
    return Shape::Invalid;
  }
  let mut order = vec![
    Field::Required(true),
    Field::Required(values.profile_indication.is_some()),
    Field::Required(values.profile_compatibility.is_some()),
    Field::Required(values.level_indication.is_some()),
    Field::Required(sizes),
    Field::Required(counts),
    Field::Required(values.number_of_picture_parameter_sets.is_some()),
  ];
  // The extension follows only where bytes remain after the picture parameter sets, and then whole fields alone.
  order.push(if extension {
    Field::Optional(extended)
  } else {
    Field::Absent(extended)
  });
  let tail = [
    luma,
    depth,
    values.number_of_sequence_parameter_set_extensions.is_some(),
  ];
  order.extend(tail.map(|present| Field::when(extension && extended, present)));
  order.push(Field::Optional(unread));
  ordered(&order)
}

/// Whether one `hrd_parameters()` record follows its syntax, alone as inside a sequence parameter set.
#[cfg(feature = "serde")]
pub(super) fn decoder_follows(decoder: &H264HypotheticalReferenceDecoderValues) -> bool {
  let order = kept_order(|visit| super::layout::decoder_items(decoder, visit));
  decoder_fits(Some(decoder)) && ordered(&order) != Shape::Invalid
}
