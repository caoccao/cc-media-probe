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

//! ITU-T H.264, sections 7.3.1, 7.3.2.1.1, 7.3.2.2, E.1.1 and E.1.2, and the committed description of ISO/IEC 14496-15,
//! section 2: the fields that one parameter set, one `hrd_parameters()` or one configuration record can give, as the
//! reader keeps them. Each record's fields follow the order of its syntax along the branch that its values take, each
//! that the branch leaves out absent, the fields of one byte present together, and a cut, or the field that shows the
//! record malformed, leaves those after it absent; a buffer count above 31 shows its set malformed. The rules of the
//! details as a whole are `validation`'s.

use super::constants::{
  EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR, EXTENSION_PROFILES, FOUR_FOUR_FOUR, LARGEST_BUFFER_COUNT_MINUS_ONE,
  PICTURE_LISTS, RECORD_VERSION, SEQUENCE_LISTS, SEQUENCE_LISTS_FOUR_FOUR_FOUR,
};
use super::layout::{picture_items, sequence_items};
use super::{
  H264ConfigurationRecordValues, H264HypotheticalReferenceDecoderValues, H264PictureParameterSetFields,
  H264SequenceParameterSetFields,
};
use crate::details::Shape;
use crate::details::ordered::{Field, ordered};
use crate::details::parameter_sets::order::kept_order;
use crate::details::versions::holds_only;
use crate::details::widths::fits_width;

/// Whether the count of `decoder`'s buffers was read, and its lists hold no more values than it gives buffers.
fn buffers_fit(decoder: &H264HypotheticalReferenceDecoderValues) -> bool {
  let buffers = decoder.coded_picture_buffer_count_minus_one.map_or(0, |count| {
    usize::try_from(count).unwrap_or(usize::MAX).saturating_add(1)
  });
  decoder.coded_picture_buffer_count_minus_one.is_some()
    && decoder.bit_rate_values_minus_one.as_slice().len() <= buffers
    && decoder.coded_picture_buffer_size_values_minus_one.as_slice().len() <= buffers
    && decoder.constant_bit_rate_flags.as_slice().len() <= buffers
}

/// Whether the scaling lists of a sequence parameter set are no more than its chroma format gives it, and the buffers
/// of each of its HRDs come with their count.
fn lists_fit<Origin>(fields: &H264SequenceParameterSetFields<Origin>) -> bool {
  let lists = if fields.chroma_format_indication == Some(FOUR_FOUR_FOUR) {
    SEQUENCE_LISTS_FOUR_FOUR_FOUR
  } else {
    SEQUENCE_LISTS
  };
  let decoders = [
    &fields.network_abstraction_layer_hypothetical_reference_decoder,
    &fields.video_coding_layer_hypothetical_reference_decoder,
  ];
  fits_width(fields.sequence_scaling_list_present_flags, lists) && decoders.into_iter().flatten().all(buffers_fit)
}

/// The shape of a sequence parameter set's fields: `Invalid` where they follow no branch of its syntax, and `Malformed`
/// where an HRD's buffer count beyond 31 stops the reader, the last field kept (section E.1.2).
pub(super) fn sequence_shape<Origin>(fields: &H264SequenceParameterSetFields<Origin>) -> Shape {
  if !super::form::sequence_fits(fields) || !lists_fit(fields) {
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

/// The shape of a picture parameter set's fields: `Invalid` where they follow no branch of its syntax. Its 8 by 8
/// scaling lists are at most those of a set that names a 4:4:4 sequence parameter set, whatever set of that identifier
/// stands beside it, since another, such as one of a linked parameter-set track that the probe did not read, may be the
/// one that it names (section 7.3.2.2; the review of revision 242 of plan Phase 4, task 8).
pub(super) fn picture_shape<Origin>(fields: &H264PictureParameterSetFields<Origin>) -> Shape {
  if !super::form::picture_fits(fields) {
    return Shape::Invalid;
  }
  let order = kept_order(|visit| picture_items(fields, None, visit));
  let eight = if fields.transform_8_by_8_mode_flag == Some(true) {
    EIGHT_BY_EIGHT_LISTS_FOUR_FOUR_FOUR
  } else {
    0
  };
  if fits_width(
    fields.picture_scaling_list_present_flags,
    PICTURE_LISTS.saturating_add(eight),
  ) {
    ordered(&order)
  } else {
    Shape::Invalid
  }
}

/// The shape of a configuration record's own fields: `Invalid` without its version, beside which the reader gives none
/// (the review of revision 250 of plan Phase 4, task 9), and `Future` for another version, whose fields keep their
/// widths alone, since a newer reader may have read the record whole, whatever members of it this version knows, and
/// which stopped at its version where it keeps that alone (consistency check, section 8.11; the review of revision 220
/// of plan Phase 4, task 8).
pub(super) fn configuration_shape(values: &H264ConfigurationRecordValues) -> Shape {
  // The reader gives a record once it read its version, the first field.
  let Some(version) = values.configuration_version else {
    return Shape::Invalid;
  };
  if !super::form::configuration_fits(values) {
    return Shape::Invalid;
  }
  if version != RECORD_VERSION {
    return Shape::Future {
      stopped: holds_only!(values, H264ConfigurationRecordValues, [configuration_version]),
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
