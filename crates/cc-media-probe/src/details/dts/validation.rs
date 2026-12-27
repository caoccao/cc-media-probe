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

//! ETSI TS 102 114 V1.6.1, sections 5.4.2, 7.5.2 and 7.5.3, annex E section E.2.2.3: the fields that a frame or the
//! DTS specific box can give together, and the cut that each prefix allows. The core frame header, the extension
//! substream's fields up to its frame duration and the box have fixed places, so a cut must need another byte; after
//! the time stamp, whose flag the details do not keep, the fields are checked in order alone. What a record's own
//! members show is checked where the record is read, alone as here (`alone.rs`).

use super::alone;
use super::constants::{
  BOX_FRAME_DURATION_BITS, BOX_REPRESENTATION_TYPE_BITS, BOX_RESERVED_BITS, BOX_WORD_BITS, CHANNEL_ARRANGEMENT_BITS,
  CHANNEL_LAYOUT_BITS, CHECK_BYTES, COPY_HISTORY_BITS, CORE_LAYOUT_BITS, CORE_SIZE_BITS, COUNT_BITS,
  DEFICIT_SAMPLE_COUNT_BITS, DIALOG_NORMALIZATION_BITS, EXTENSION_AUDIO_DESCRIPTOR_BITS, FIELDS_AFTER_REVISION,
  FRAME_DURATION_BITS, FRAME_SIZE_FIELD, FRAME_TYPE_BITS, HEADER_CRC_BITS, HEADER_SIZE_FIELD, LATEST_REVISION,
  LOW_FREQUENCY_EFFECTS_BITS, REFERENCE_CLOCK_BITS, REVISION_BITS, SAMPLE_BLOCKS_BITS, SAMPLE_DEPTH_BITS,
  SAMPLE_FREQUENCY_BITS, SOURCE_RESOLUTION_BITS, STATIC_FLAG_FIELD, STREAM_CONSTRUCTION_BITS, SUBSTREAM_SIZE_FIELD,
  TRANSMISSION_RATE_BITS,
};
use super::least::{header_least, static_least};
use super::{DtsAssetValues, DtsPresentationValues, DtsValues};
use crate::details::Shape;
use crate::utilities::dts::constants::{
  DTS_SIZE_BITS, DTS_SMALLEST_SIZE, DTS_SUBSTREAM_INDEX_BITS, DTS_SYNCHRONIZATION_BITS, DTS_USER_BITS,
  LARGE_HEADER_BITS, LARGE_SIZE_BITS, SMALL_HEADER_BITS, SMALL_SIZE_BITS,
};

pub(super) fn shape(values: &DtsValues, presentations: &[DtsPresentationValues], assets: &[DtsAssetValues]) -> Shape {
  if !widths(values) || !presentations.iter().all(alone::presentation_widths) || !assets.iter().all(alone::asset_widths)
  {
    return Shape::Invalid;
  }
  let frame =
    core_fields(values).iter().any(|&(_, present)| present) || substream_present(values, presentations, assets);
  if configuration_fields(values).iter().any(|&(_, present)| present) {
    return if frame { Shape::Invalid } else { configuration(values) };
  }
  match (core(values), substream(values, presentations, assets)) {
    (Shape::Invalid, _) | (_, Shape::Invalid) => Shape::Invalid,
    (Shape::Future { stopped }, Shape::Empty) => Shape::Future { stopped },
    (Shape::Future { .. }, _) => Shape::Future { stopped: false },
    (core, Shape::Empty) => core,
    (Shape::Empty | Shape::Complete, substream) => substream,
    _ => Shape::Invalid,
  }
}

/// Whether each field fits its width.
fn widths(values: &DtsValues) -> bool {
  Shape::fits_width(values.frame_type, FRAME_TYPE_BITS)
    && Shape::fits_width(values.deficit_sample_count, DEFICIT_SAMPLE_COUNT_BITS)
    && Shape::fits_width(values.sample_blocks, SAMPLE_BLOCKS_BITS)
    && Shape::fits_width(values.frame_size, DTS_SIZE_BITS)
    && Shape::fits_width(values.channel_arrangement, CHANNEL_ARRANGEMENT_BITS)
    && Shape::fits_width(values.sample_frequency, SAMPLE_FREQUENCY_BITS)
    && Shape::fits_width(values.transmission_rate, TRANSMISSION_RATE_BITS)
    && Shape::fits_width(values.fixed_bit, 1)
    && Shape::fits_width(values.extension_audio_descriptor, EXTENSION_AUDIO_DESCRIPTOR_BITS)
    && Shape::fits_width(values.low_frequency_effects, LOW_FREQUENCY_EFFECTS_BITS)
    && Shape::fits_width(values.encoder_software_revision, REVISION_BITS)
    && Shape::fits_width(values.copy_history, COPY_HISTORY_BITS)
    && Shape::fits_width(values.source_pcm_resolution, SOURCE_RESOLUTION_BITS)
    && Shape::fits_width(values.dialog_normalization, DIALOG_NORMALIZATION_BITS)
    && Shape::fits_width(values.extension_substream_index, DTS_SUBSTREAM_INDEX_BITS)
    && Shape::fits_width(values.extension_header_size_minus_one, LARGE_HEADER_BITS)
    && Shape::fits_width(values.extension_substream_size_minus_one, LARGE_SIZE_BITS)
    && Shape::fits_width(values.reference_clock_code, REFERENCE_CLOCK_BITS)
    && Shape::fits_width(values.frame_duration_code, FRAME_DURATION_BITS)
    && Shape::fits_width(values.presentation_count_minus_one, COUNT_BITS)
    && Shape::fits_width(values.asset_count_minus_one, COUNT_BITS)
    && Shape::fits_width(values.frame_duration, BOX_FRAME_DURATION_BITS)
    && Shape::fits_width(values.stream_construction, STREAM_CONSTRUCTION_BITS)
    && Shape::fits_width(values.core_layout, CORE_LAYOUT_BITS)
    && Shape::fits_width(values.core_size, CORE_SIZE_BITS)
    && Shape::fits_width(values.representation_type, BOX_REPRESENTATION_TYPE_BITS)
    && Shape::fits_width(values.reserved, BOX_RESERVED_BITS)
}

/// The core frame header after `SYNC` (section 5.4.2, table 5-1), each field with its width and whether it is
/// present, in stored order: `HCRC` only where `CPF` is 1.
fn core_fields(values: &DtsValues) -> Vec<(u32, bool)> {
  let crc = if values.crc_present == Some(true) {
    HEADER_CRC_BITS
  } else {
    0
  };
  vec![
    (FRAME_TYPE_BITS, values.frame_type.is_some()),
    (DEFICIT_SAMPLE_COUNT_BITS, values.deficit_sample_count.is_some()),
    (1, values.crc_present.is_some()),
    (SAMPLE_BLOCKS_BITS, values.sample_blocks.is_some()),
    (DTS_SIZE_BITS, values.frame_size.is_some()),
    (CHANNEL_ARRANGEMENT_BITS, values.channel_arrangement.is_some()),
    (SAMPLE_FREQUENCY_BITS, values.sample_frequency.is_some()),
    (TRANSMISSION_RATE_BITS, values.transmission_rate.is_some()),
    (1, values.fixed_bit.is_some()),
    (1, values.dynamic_range.is_some()),
    (1, values.time_stamp.is_some()),
    (1, values.auxiliary_data.is_some()),
    (1, values.high_definition_compatible_digital.is_some()),
    (
      EXTENSION_AUDIO_DESCRIPTOR_BITS,
      values.extension_audio_descriptor.is_some(),
    ),
    (1, values.extended_coding.is_some()),
    (1, values.audio_synchronization_word_insertion.is_some()),
    (LOW_FREQUENCY_EFFECTS_BITS, values.low_frequency_effects.is_some()),
    (1, values.predictor_history.is_some()),
    (crc, values.header_crc.is_some()),
    (1, values.multirate_interpolator.is_some()),
    (REVISION_BITS, values.encoder_software_revision.is_some()),
    (COPY_HISTORY_BITS, values.copy_history.is_some()),
    (SOURCE_RESOLUTION_BITS, values.source_pcm_resolution.is_some()),
    (1, values.front_sum_difference.is_some()),
    (1, values.surround_sum_difference.is_some()),
    (DIALOG_NORMALIZATION_BITS, values.dialog_normalization.is_some()),
  ]
}

/// The core frame header. An `FSIZE` below 95 is malformed (section 5.4.2), so it is the last field kept, before any
/// `VERNUM`; a `VERNUM` above 7 names a revision that this version does not read (table 5-16), kept with the fields
/// before it.
fn core(values: &DtsValues) -> Shape {
  let fields = core_fields(values);
  if values
    .frame_size
    .is_some_and(|size| u32::from(size) < DTS_SMALLEST_SIZE)
  {
    return malformed_at(DTS_SYNCHRONIZATION_BITS, &fields, FRAME_SIZE_FIELD, false);
  }
  if values
    .encoder_software_revision
    .is_some_and(|revision| revision > LATEST_REVISION)
  {
    let (through, after) = fields.split_at(fields.len().saturating_sub(FIELDS_AFTER_REVISION));
    if Shape::bit_sequence(DTS_SYNCHRONIZATION_BITS, through) != Shape::Complete {
      return Shape::Invalid;
    }
    return Shape::Future {
      stopped: after.iter().all(|&(_, present)| !present),
    };
  }
  Shape::bit_sequence(DTS_SYNCHRONIZATION_BITS, &fields)
}

/// The shape of fixed fields from `start` whose field at `last` proves the syntax malformed: every field through it,
/// and none after it, whether among `fields` or `after`, since the header stops there whatever byte the next field
/// would share.
fn malformed_at(start: u32, fields: &[(u32, bool)], last: usize, after: bool) -> Shape {
  let (through, rest) = fields.split_at(last.saturating_add(1).min(fields.len()));
  if Shape::bit_sequence(start, through) == Shape::Complete && !after && rest.iter().all(|&(_, present)| !present) {
    Shape::Malformed
  } else {
    Shape::Invalid
  }
}

/// Whether any field of an extension substream is present.
fn substream_present(values: &DtsValues, presentations: &[DtsPresentationValues], assets: &[DtsAssetValues]) -> bool {
  !presentations.is_empty()
    || !assets.is_empty()
    || substream_head(values).iter().any(|&(_, present)| present)
    || values.presentation_count_minus_one.is_some()
    || values.asset_count_minus_one.is_some()
    || values.mixing_metadata_enabled.is_some()
}

/// The widths of `nuExtSSHeaderSize` and `nuExtSSFsize` by `bHeaderSizeType` (section 7.5.2, table 7-2).
pub(super) fn size_widths(values: &DtsValues) -> (u32, u32) {
  if values.long_header_size == Some(true) {
    (LARGE_HEADER_BITS, LARGE_SIZE_BITS)
  } else {
    (SMALL_HEADER_BITS, SMALL_SIZE_BITS)
  }
}

/// The extension substream's fields with fixed places after `SYNCEXTSSH` (table 7-2): `nExtSSIndex` after
/// `UserDefinedBits`, `bHeaderSizeType`, `nuExtSSHeaderSize`, `nuExtSSFsize` and `bStaticFieldsPresent`, then where
/// the static fields are present the reference clock and the frame duration.
fn substream_head(values: &DtsValues) -> Vec<(u32, bool)> {
  let (header, size) = size_widths(values);
  let statics = |width: u32| {
    if values.static_fields_present == Some(true) {
      width
    } else {
      0
    }
  };
  vec![
    (
      DTS_USER_BITS.saturating_add(DTS_SUBSTREAM_INDEX_BITS),
      values.extension_substream_index.is_some(),
    ),
    (1, values.long_header_size.is_some()),
    (header, values.extension_header_size_minus_one.is_some()),
    (size, values.extension_substream_size_minus_one.is_some()),
    (1, values.static_fields_present.is_some()),
    (statics(REFERENCE_CLOCK_BITS), values.reference_clock_code.is_some()),
    (statics(FRAME_DURATION_BITS), values.frame_duration_code.is_some()),
  ]
}

/// The extension substream's header (section 7.5.2): its fixed fields, then the presentations and assets in the
/// order that the header reads them. A header size that cannot hold the least of the header's fields after it and the
/// check, a substream no larger than its header, which holds at least one asset of at least one byte, and a set
/// `bStaticFieldsPresent` whose least fields the header cannot hold are malformed, so each is the last field kept.
fn substream(values: &DtsValues, presentations: &[DtsPresentationValues], assets: &[DtsAssetValues]) -> Shape {
  if !substream_present(values, presentations, assets) {
    return Shape::Empty;
  }
  let (header_bits, size_bits) = size_widths(values);
  if !Shape::fits_width(values.extension_header_size_minus_one, header_bits)
    || !Shape::fits_width(values.extension_substream_size_minus_one, size_bits)
  {
    return Shape::Invalid;
  }
  let head_fields = substream_head(values);
  let head = Shape::bit_sequence(DTS_SYNCHRONIZATION_BITS, &head_fields);
  let header = values
    .extension_header_size_minus_one
    .map(|size| u32::from(size).saturating_add(1));
  // The least ends of the header's fields after nuExtSSHeaderSize and after bStaticFieldsPresent, from SYNCEXTSSH.
  let through_header: u32 = head_fields
    .iter()
    .take(HEADER_SIZE_FIELD.saturating_add(1))
    .map(|&(width, _)| width)
    .sum::<u32>()
    .saturating_add(DTS_SYNCHRONIZATION_BITS);
  let after_header = through_header.saturating_add(header_least(size_bits));
  let statics = values.static_fields_present == Some(true);
  let index = values.extension_substream_index.unwrap_or_default();
  let after_flag = after_header.saturating_add(if statics { static_least(index) } else { 0 });
  let limit = header.map(|header| header.saturating_sub(CHECK_BYTES).saturating_mul(u8::BITS));
  let size = values
    .extension_substream_size_minus_one
    .map(|size| size.saturating_add(1));
  let rest = super::extension::rest(values, presentations, assets, after_flag);
  let after = rest != Shape::Empty;
  if limit.is_some_and(|limit| after_header > limit) {
    return malformed_at(DTS_SYNCHRONIZATION_BITS, &head_fields, HEADER_SIZE_FIELD, after);
  }
  if header.zip(size).is_some_and(|(header, size)| size <= header) {
    return malformed_at(DTS_SYNCHRONIZATION_BITS, &head_fields, SUBSTREAM_SIZE_FIELD, after);
  }
  if statics && limit.is_some_and(|limit| after_flag > limit) {
    return malformed_at(DTS_SYNCHRONIZATION_BITS, &head_fields, STATIC_FLAG_FIELD, after);
  }
  match (head, rest) {
    (Shape::Invalid, _) | (_, Shape::Invalid) => Shape::Invalid,
    (Shape::Complete, Shape::Empty) => Shape::Prefix,
    (head, Shape::Empty) => head,
    (Shape::Complete, rest) => rest,
    _ => Shape::Invalid,
  }
}

/// The DTS specific box after its header (annex E section E.2.2.3.1), each field with its width and whether it is
/// present, in stored order.
fn configuration_fields(values: &DtsValues) -> Vec<(u32, bool)> {
  vec![
    (BOX_WORD_BITS, values.sampling_frequency.is_some()),
    (BOX_WORD_BITS, values.maximum_bit_rate.is_some()),
    (BOX_WORD_BITS, values.average_bit_rate.is_some()),
    (SAMPLE_DEPTH_BITS, values.pcm_sample_depth.is_some()),
    (BOX_FRAME_DURATION_BITS, values.frame_duration.is_some()),
    (STREAM_CONSTRUCTION_BITS, values.stream_construction.is_some()),
    (1, values.core_low_frequency_effects.is_some()),
    (CORE_LAYOUT_BITS, values.core_layout.is_some()),
    (CORE_SIZE_BITS, values.core_size.is_some()),
    (1, values.stereo_downmix.is_some()),
    (BOX_REPRESENTATION_TYPE_BITS, values.representation_type.is_some()),
    (CHANNEL_LAYOUT_BITS, values.channel_layout.is_some()),
    (1, values.multiple_assets.is_some()),
    (1, values.low_bit_rate_duration_modifier.is_some()),
    (1, values.reserved_box_present.is_some()),
    (BOX_RESERVED_BITS, values.reserved.is_some()),
  ]
}

/// The DTS specific box, whose fields have fixed places.
fn configuration(values: &DtsValues) -> Shape {
  Shape::bit_sequence(0, &configuration_fields(values))
}
