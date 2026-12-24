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

//! ITU-T H.265, sections 7.3.2, 7.3.3 and E.2, and the committed description of ISO/IEC 14496-15, section 3: the fields
//! that the details of an H.265 header can give together. A parameter set's fields follow the order of its syntax along
//! the branch that its values take (`layout`), and a value beyond what the reader's storage and loops hold shows its
//! set malformed. A record's fields that share bytes stand together, its arrays come after them, no more than it
//! states, and the sets that it gave are no more than the units that its arrays state of their type; a record of
//! another version is not compared so, and stands alone only beside `unsupported_version`, where its reader stopped at
//! the version: a newer reader may have read one whose fields this version does not know (the review of revision 254 of
//! plan Phase 4, task 9). Until a record is read whole, everything beside it is its own: a set, kept or omitted, a unit
//! of its arrays, and a message, one of their SEI NAL units; the bytes after it are counted only then (the review of
//! revision 247). At most one set read is cut or malformed, the last of its list, beside no set of its kind omitted,
//! which would come after it, and one that the record gave ends the record's walk: its array is the last. The record's
//! sets come before the stream's own in each list, and a set is omitted only once as many of its kind are kept as the
//! details hold (the review of revisions 248 and 249). The activation stands beside a walk of the stream's own data
//! that reached its first slice, after every set that it read whole; a walk that the details show without one, by its
//! sets, its messages or the slices that it passed over, which a byte stream alone does and which reaches its slice
//! only after a sequence parameter set, stopped before it, so that the header is not parsed, a record read whole beside
//! it or not, since the first picture's activation is header work. Beside a record, a walk shows itself in more than
//! the record's arrays can have given, too: more sets of a kind, kept and omitted, than their units, and a message
//! without a SEI NAL unit of theirs (the review of revision 260). `resolution` follows the activation's links, one of
//! which that no set answers leaves the header malformed (the review of revision 261).

#[cfg(feature = "serde")]
use super::constants::{
  ARRAY_MESSAGE, CONFIGURATION_MESSAGE, DECODER_MESSAGE, PICTURE_MESSAGE, SEQUENCE_MESSAGE, UNIT_TYPE_BITS,
  VIDEO_MESSAGE,
};
use super::constants::{
  COMPATIBILITY_BITS, CONSTRAINT_BITS, FIVE_RESERVED_BITS, FOUR_RESERVED_BITS, MOST_PICTURE_SETS, MOST_SEQUENCE_SETS,
  MOST_VIDEO_SETS, PAIR_BITS, PICTURE_PARAMETER_SET, PREFIX_SUPPLEMENTAL_ENHANCEMENT_INFORMATION, PROFILE_BITS,
  PROFILE_SPACE_BITS, RECORD_VERSION, SEGMENTATION_BITS, SEQUENCE_PARAMETER_SET, SIX_RESERVED_BITS, TRIPLE_BITS,
  VIDEO_PARAMETER_SET,
};
#[cfg(feature = "serde")]
use super::layout::{decoder_items, sub_layer_items};
use super::layout::{picture_items, sequence_items, video_items};
use super::resolution::{Links, links};
#[cfg(feature = "serde")]
use super::{H265ConfigurationArrayValues, H265SubLayerValues};
use super::{
  H265ConfigurationRecordDetails, H265ConfigurationRecordValues, H265Details, H265HypotheticalReferenceDecoderValues,
  H265ParameterSetOrigin, H265PictureParameterSetFields, H265SequenceParameterSetFields, H265Values,
  H265VideoParameterSetFields,
};
use crate::details::Shape;
use crate::details::ordered::{Field, ordered};
#[cfg(feature = "serde")]
use crate::details::parameter_sets::layout::Walk;
use crate::details::parameter_sets::layout::{Item, Role, Value};
use crate::details::parameter_sets::order::{kept_order, record_first};

/// The shape of a set whose walk is `items`: `Invalid` where its fields follow no branch of its syntax, where one holds
/// a value that its syntax element cannot, or where one stands after a value that stops the reader, and `Malformed`
/// where such a value is the last.
fn set_shape(items: impl Fn(&mut dyn FnMut(Item))) -> Shape {
  let (mut stopped, mut follows) = (false, true);
  items(&mut |item| {
    if item.present && item.role != Role::Run {
      follows &= !stopped && item.value != Value::Impossible;
      stopped |= item.value == Value::Stopping;
    }
  });
  let shape = ordered(&kept_order(items));
  match (follows, stopped) {
    (false, _) => Shape::Invalid,
    // A value that ends fields read alone, as a sub-layer's count of buffers, leaves none of them out.
    (true, true) if shape != Shape::Invalid => Shape::Malformed,
    (true, _) => shape,
  }
}

/// Whether the sub-layers of `decoder`, no more than `most`, each hold their first field, and stand beside its own.
fn decoder_stands(decoder: &H265HypotheticalReferenceDecoderValues, most: usize) -> bool {
  let layers = decoder.sub_layers.as_slice();
  decoder.network_abstraction_layer_parameters_present_flag.is_some()
    && layers.len() <= most
    && layers
      .iter()
      .all(|layer| layer.fixed_picture_rate_general_flag.is_some())
}

/// The shape of a video parameter set's fields.
pub(super) fn video_shape<Origin>(fields: &H265VideoParameterSetFields<Origin>) -> Shape {
  set_shape(|visit| video_items(fields, visit))
}

/// The shape of a picture parameter set's fields.
pub(super) fn picture_shape<Origin>(fields: &H265PictureParameterSetFields<Origin>) -> Shape {
  set_shape(|visit| picture_items(fields, visit))
}

/// The shape of a sequence parameter set's fields.
pub(super) fn sequence_shape<Origin>(fields: &H265SequenceParameterSetFields<Origin>) -> Shape {
  let decoder = fields.hypothetical_reference_decoder.as_ref();
  let layers = usize::from(fields.maximum_sub_layers_minus_one.unwrap_or_default()).saturating_add(1);
  if decoder.is_some_and(|decoder| !decoder_stands(decoder, layers)) {
    return Shape::Invalid;
  }
  set_shape(|visit| sequence_items(fields, visit))
}

/// The shape of a configuration record's own fields: `Invalid` without its version, beside which the reader gives none
/// (the review of revision 250 of plan Phase 4, task 9), and `Future` for another version, whose fields keep their
/// widths alone.
fn configuration_shape(values: &H265ConfigurationRecordValues) -> Shape {
  // The reader gives a record once it read its version, the first field.
  let Some(version) = values.configuration_version else {
    return Shape::Invalid;
  };
  let widths = [
    (values.profile_space, PROFILE_SPACE_BITS),
    (values.profile_indication, PROFILE_BITS),
    (values.reserved_before_minimum_spatial_segmentation, FOUR_RESERVED_BITS),
    (values.reserved_before_parallelism_type, SIX_RESERVED_BITS),
    (values.parallelism_type, PAIR_BITS),
    (values.reserved_before_chroma_format, SIX_RESERVED_BITS),
    (values.chroma_format, PAIR_BITS),
    (values.reserved_before_bit_depth_luma, FIVE_RESERVED_BITS),
    (values.bit_depth_luma_minus_eight, TRIPLE_BITS),
    (values.reserved_before_bit_depth_chroma, FIVE_RESERVED_BITS),
    (values.bit_depth_chroma_minus_eight, TRIPLE_BITS),
    (values.constant_frame_rate, PAIR_BITS),
    (values.number_of_temporal_layers, TRIPLE_BITS),
    (values.length_size_minus_one, PAIR_BITS),
  ];
  let fits = widths.iter().all(|&(value, width)| Shape::fits_width(value, width))
    && Shape::fits_width(values.minimum_spatial_segmentation_indication, SEGMENTATION_BITS)
    && Shape::fits_width(values.profile_compatibility_flags, COMPATIBILITY_BITS)
    && values
      .constraint_indicator_flags
      .is_none_or(|flags| flags.checked_shr(CONSTRAINT_BITS).unwrap_or_default() == 0);
  if !fits {
    return Shape::Invalid;
  }
  if version != RECORD_VERSION {
    let alone = H265ConfigurationRecordValues {
      configuration_version: Some(version),
      ..H265ConfigurationRecordValues::default()
    };
    return Shape::Future {
      stopped: *values == alone,
    };
  }
  record_order(values).map_or(Shape::Invalid, |order| ordered(&order))
}

/// The fields of a record of version 1 in their order, those of the same bytes as one; none where such fields do not
/// stand together.
fn record_order(values: &H265ConfigurationRecordValues) -> Option<Vec<Field>> {
  let together = |fields: &[bool]| {
    let first = fields.first().copied().unwrap_or_default();
    fields.iter().all(|field| *field == first).then_some(first)
  };
  let order = vec![
    Field::Required(true),
    Field::Required(together(&[
      values.profile_space.is_some(),
      values.tier_flag.is_some(),
      values.profile_indication.is_some(),
    ])?),
    Field::Required(values.profile_compatibility_flags.is_some()),
    Field::Required(values.constraint_indicator_flags.is_some()),
    Field::Required(values.level_indication.is_some()),
    Field::Required(together(&[
      values.reserved_before_minimum_spatial_segmentation.is_some(),
      values.minimum_spatial_segmentation_indication.is_some(),
    ])?),
    Field::Required(together(&[
      values.reserved_before_parallelism_type.is_some(),
      values.parallelism_type.is_some(),
    ])?),
    Field::Required(together(&[
      values.reserved_before_chroma_format.is_some(),
      values.chroma_format.is_some(),
    ])?),
    Field::Required(together(&[
      values.reserved_before_bit_depth_luma.is_some(),
      values.bit_depth_luma_minus_eight.is_some(),
    ])?),
    Field::Required(together(&[
      values.reserved_before_bit_depth_chroma.is_some(),
      values.bit_depth_chroma_minus_eight.is_some(),
    ])?),
    Field::Required(values.average_frame_rate.is_some()),
    Field::Required(together(&[
      values.constant_frame_rate.is_some(),
      values.number_of_temporal_layers.is_some(),
      values.temporal_identifier_nested.is_some(),
      values.length_size_minus_one.is_some(),
    ])?),
    Field::Required(values.number_of_arrays.is_some()),
  ];
  Some(order)
}

/// One kind of parameter set of the details: the `nal_unit_type` of its arrays, the sets that the record gave, whether
/// they come before the stream's own, and whether each of them is whole, the shape of each set kept, the sets omitted,
/// and the most that the details keep.
struct Sets {
  unit_type: u8,
  recorded: usize,
  record_first: bool,
  recorded_whole: bool,
  shapes: Vec<Shape>,
  omitted: Option<u32>,
  most: usize,
}

impl Sets {
  /// The sets of `unit_type` whose origins and shapes are `sets`.
  fn of<'set>(
    (unit_type, most): (u8, usize),
    sets: impl Iterator<Item = (&'set H265ParameterSetOrigin, Shape)>,
    omitted: Option<u32>,
  ) -> Self {
    let (origins, shapes): (Vec<bool>, Vec<Shape>) = sets
      .map(|(origin, shape)| (*origin == H265ParameterSetOrigin::ConfigurationRecord, shape))
      .unzip();
    let recorded_whole = origins
      .iter()
      .zip(&shapes)
      .all(|(&recorded, &shape)| !recorded || shape == Shape::Complete);
    Self {
      unit_type,
      recorded: origins.iter().filter(|&&recorded| recorded).count(),
      record_first: record_first(origins.into_iter()),
      recorded_whole,
      shapes,
      omitted,
      most,
    }
  }

  /// Whether the sets stand: the record's first, as many as the details keep, one omitted, counted only where one was,
  /// beside as many, all of them whole, since it was read after them, and each whole but the last, which can be cut,
  /// malformed, or, where its first bytes already break the syntax of a NAL unit, without any field.
  fn stand(&self) -> bool {
    let whole = |shape: &Shape| *shape == Shape::Complete;
    let last = self.shapes.last().is_none_or(|shape| *shape != Shape::Invalid);
    let full = self.shapes.len() == self.most && self.shapes.last().is_none_or(whole);
    self.record_first
      && self.shapes.len() <= self.most
      && self.omitted.is_none_or(|omitted| omitted > 0 && full)
      && self.shapes.iter().rev().skip(1).all(whole)
      && last
  }
}

/// The shape of the details: the record's beside its arrays and its sets, then the stream's own sets. A record of
/// another version whose fields this version does not know, beside anything else that the details hold, is one that a
/// newer reader read on in, as for every other codec (`json-output.md` section 9; the review of revision 254 of plan
/// Phase 4, task 9).
pub(super) fn shape(details: &H265Details, values: &H265Values) -> Shape {
  let kinds = [
    Sets::of(
      (VIDEO_PARAMETER_SET, MOST_VIDEO_SETS),
      details
        .video_parameter_sets()
        .iter()
        .map(|set| (set.origin(), video_shape(set.fields()))),
      values.omitted_video_parameter_sets,
    ),
    Sets::of(
      (SEQUENCE_PARAMETER_SET, MOST_SEQUENCE_SETS),
      details
        .sequence_parameter_sets()
        .iter()
        .map(|set| (set.origin(), sequence_shape(set.fields()))),
      values.omitted_sequence_parameter_sets,
    ),
    Sets::of(
      (PICTURE_PARAMETER_SET, MOST_PICTURE_SETS),
      details
        .picture_parameter_sets()
        .iter()
        .map(|set| (set.origin(), picture_shape(set.fields()))),
      values.omitted_picture_parameter_sets,
    ),
  ];
  let record = H265ConfigurationRecordDetails::fields_of(details.configuration_record());
  let shapes = || kinds.iter().flat_map(|sets| &sets.shapes);
  let arrays = details.configuration_arrays().len();
  let read = shapes().next().is_some() || messages(details);
  let activated = details.activation().is_some();
  let alone = !read && !activated && arrays == 0 && *values == H265Values::default();
  let record_shape = match record.map_or(Shape::Empty, configuration_shape) {
    Shape::Future { stopped } => Shape::Future {
      stopped: stopped && alone,
    },
    shape => shape,
  };
  let cut = shapes().filter(|shape| **shape != Shape::Complete).count();
  let stated = record.and_then(|record| record.number_of_arrays).map_or(0, usize::from);
  let whole = kinds.iter().all(|sets| sets.recorded_whole)
    && match record_shape {
      Shape::Complete => arrays == stated,
      Shape::Future { .. } => true,
      _ => false,
    };
  let links = links(details, record, whole, cut);
  // The bytes after the record come after its last unit, which a record read whole gave, and are counted where any was.
  let unread = values.unread_bytes.is_some_and(|count| count == 0 || !whole);
  if record_shape == Shape::Invalid
    || cut > 1
    || unread
    || !kinds.iter().all(Sets::stand)
    || !beside_arrays(details, record, &kinds, whole)
    || links == Links::Contradictory
  {
    return Shape::Invalid;
  }
  // The walk of the stream's own data, where the details show one, stopped before its first slice without an
  // activation.
  let walked =
    beyond_record(details, record, &kinds) || values.slices_passed_over.is_some() || (record.is_none() && read);
  let stopped = walked && !activated;
  if links == Links::Damaged || shapes().any(|shape| *shape == Shape::Malformed) {
    Shape::Malformed
  } else if cut > 0 || stopped || (record_shape == Shape::Complete && arrays < stated) {
    Shape::Prefix
  } else if record_shape == Shape::Empty && (read || activated) {
    Shape::Complete
  } else {
    record_shape
  }
}

/// Whether the details hold either of the two messages.
fn messages(details: &H265Details) -> bool {
  details.mastering_display().is_some() || details.content_light_level().is_some()
}

/// The units that the record's arrays state of `unit_type`.
fn units(details: &H265Details, unit_type: u8) -> usize {
  let arrays = details.configuration_arrays().iter();
  arrays
    .filter(|array| array.network_abstraction_layer_unit_type() == unit_type)
    .map(|array| usize::from(array.number_of_units()))
    .fold(0, usize::saturating_add)
}

/// Whether the details, whose sets are `kinds`, show data of the stream's own beside `record`: a set of its origin, or
/// what the arrays of a record of version 1 cannot have given, more sets of a kind, those omitted among them, than the
/// units that they state of its type, or a message where they state no SEI NAL unit.
fn beyond_record(details: &H265Details, record: Option<&H265ConfigurationRecordValues>, kinds: &[Sets]) -> bool {
  let compared = record.is_some_and(|record| record.configuration_version == Some(RECORD_VERSION));
  let more = |sets: &Sets| {
    let omitted = usize::try_from(sets.omitted.unwrap_or_default()).unwrap_or(usize::MAX);
    sets.recorded.saturating_add(omitted) > units(details, sets.unit_type)
  };
  kinds
    .iter()
    .any(|sets| sets.recorded < sets.shapes.len() || (compared && more(sets)))
    || (compared && messages(details) && units(details, PREFIX_SUPPLEMENTAL_ENHANCEMENT_INFORMATION) == 0)
}

/// Whether the arrays, and the sets that the record gave, `kinds`, stand beside the fields of `record`: none without a
/// record or before its last field, no more arrays than it states, and no more sets of a kind than the units that the
/// arrays state of their type; the array of a set that is not whole the last, since the reader stopped at that set, one
/// of its units; and, unless the record was read `whole`, nothing of the stream's own data, which is read after it. A
/// record of another version is not compared.
fn beside_arrays(
  details: &H265Details,
  record: Option<&H265ConfigurationRecordValues>,
  kinds: &[Sets],
  whole: bool,
) -> bool {
  let arrays = details.configuration_arrays();
  let Some(record) = record else {
    return arrays.is_empty() && kinds.iter().all(|sets| sets.recorded == 0);
  };
  if record.configuration_version != Some(RECORD_VERSION) {
    return true;
  }
  let last = |sets: &Sets| {
    arrays
      .last()
      .is_some_and(|array| array.network_abstraction_layer_unit_type() == sets.unit_type && array.number_of_units() > 0)
  };
  arrays.len() <= record.number_of_arrays.map_or(0, usize::from)
    && kinds
      .iter()
      .all(|sets| sets.recorded <= units(details, sets.unit_type) && (sets.recorded_whole || last(sets)))
    && (whole || !beyond_record(details, Some(record), kinds))
}

/// The rule of a video parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_video<Origin>(fields: &H265VideoParameterSetFields<Origin>) -> Result<(), &'static str> {
  video_shape(fields).alone(VIDEO_MESSAGE)
}

/// The rule of a sequence parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_sequence<Origin>(fields: &H265SequenceParameterSetFields<Origin>) -> Result<(), &'static str> {
  sequence_shape(fields).alone(SEQUENCE_MESSAGE)
}

/// The rule of a picture parameter set's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_picture<Origin>(fields: &H265PictureParameterSetFields<Origin>) -> Result<(), &'static str> {
  picture_shape(fields).alone(PICTURE_MESSAGE)
}

/// The rule of one `hrd_parameters()`, whose set states at least the sub-layers read.
#[cfg(feature = "serde")]
pub(super) fn check_decoder(fields: &H265HypotheticalReferenceDecoderValues) -> Result<(), &'static str> {
  let read = fields.sub_layers.as_slice().len();
  let sub_layers = u32::try_from(read.saturating_sub(1)).unwrap_or_default();
  let walk = |visit: &mut dyn FnMut(Item)| decoder_items(&mut Walk { visit }, fields, true, sub_layers);
  if decoder_stands(fields, read) {
    set_shape(walk).alone(DECODER_MESSAGE)
  } else {
    Err(DECODER_MESSAGE)
  }
}

/// The rule of one sub-layer of an `hrd_parameters()`, whose first field was read.
#[cfg(feature = "serde")]
pub(super) fn check_sub_layer(fields: &H265SubLayerValues) -> Result<(), &'static str> {
  let walk = |visit: &mut dyn FnMut(Item)| sub_layer_items(&mut Walk { visit }, fields, true, 0);
  if fields.fixed_picture_rate_general_flag.is_some() {
    set_shape(walk).alone(DECODER_MESSAGE)
  } else {
    Err(DECODER_MESSAGE)
  }
}

/// The rule of a configuration record's own fields.
#[cfg(feature = "serde")]
pub(super) fn check_configuration(fields: &H265ConfigurationRecordValues) -> Result<(), &'static str> {
  configuration_shape(fields).alone(CONFIGURATION_MESSAGE)
}

/// The rule of an array's header.
#[cfg(feature = "serde")]
pub(super) fn check_array(fields: &H265ConfigurationArrayValues) -> Result<(), &'static str> {
  if Shape::fits_width(Some(fields.network_abstraction_layer_unit_type), UNIT_TYPE_BITS) {
    Ok(())
  } else {
    Err(ARRAY_MESSAGE)
  }
}
