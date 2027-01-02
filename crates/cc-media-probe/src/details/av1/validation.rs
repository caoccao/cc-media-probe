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

//! AV1 Bitstream & Decoding Process Specification, sections 5.3 and 5.5, and the AV1 ISO binding, section 2.3: the
//! fields that a sequence header OBU and the configuration record before it can give together. The OBU header and its
//! `obu_size` are kept whole or not at all, since the reader keeps them only once it has read them all; the sequence
//! header's fields follow their order from the byte after them, each that the header's branch leaves out absent, and a
//! cut falls where the next field needs a byte that the header does not hold, except after a `uvlc()` whose width is
//! not certain. A header is malformed with its fields cut only where a bound, its `obu_size` or else the end of the
//! packet that it fills, at any byte, stops the reader there: at the last field read, the first that leaves too few
//! bits for the rest of the header at its fewest, or within the `uvlc()` after it; a prefix that no bound stops the
//! reader at is one that a cut alone leaves, and fields whole or cut that leave `obu_size` too few bits are malformed
//! alone. A reserved `seq_profile` keeps the fields before it alone, after the whole OBU header. The record's fields follow their order from its first bit, and one of another version keeps
//! its marker and version alone; a sequence header after a record of version 1 states its size, as every OBU of the
//! record's `configOBUs` does (binding 2.3.4).

use super::constants::{
  LAST_PROFILE, LEVEL_INDEX_BITS, OBU_LEADING_BITS, OBU_SIZE_BITS, PRESENTATION_DELAY_BITS, PROFILE_BITS,
  RECORD_RESERVED_BITS, RECORD_VERSION, RECORD_VERSION_BITS, SAMPLE_POSITION_BITS, SPATIAL_IDENTIFIER_BITS,
  TEMPORAL_IDENTIFIER_BITS,
};
use super::form;
use super::layout::{extent, operating_point_count, sequence_fields};
use super::{Av1CodecConfigurationDetails, Av1CodecConfigurationValues, Av1OperatingPointValues, Av1Values};
use crate::details::Shape;
use crate::details::versions::holds_only;
use crate::details::widths::fits_width;
use crate::utilities::av1::constants::OBU_EXTENSION_RESERVED_BITS;

/// The shape of an AV1 header's fields: those of its configuration record, where one was read, before those of its
/// sequence header.
pub(super) fn shape(
  values: &Av1Values,
  points: &[Av1OperatingPointValues],
  configuration: Option<&Av1CodecConfigurationDetails>,
) -> Shape {
  let record = Av1CodecConfigurationDetails::values_of(configuration);
  // The record's `configOBUs` give every OBU its size (the review of revision 203 of plan Phase 4, task 6, part 6b).
  if record.is_some_and(|record| record.version == Some(RECORD_VERSION)) && values.obu_has_size_field == Some(false) {
    return Shape::Invalid;
  }
  record
    .map_or(Shape::Empty, configuration_shape)
    .followed_by(sequence(values, points))
}

/// Whether the sizes of the frame and the delays of the operating points fit the widths that the sequence header states
/// for them.
fn stated_widths_fit(values: &Av1Values, points: &[Av1OperatingPointValues]) -> bool {
  let stated = |length: Option<u8>| length.map_or(u32::BITS, |length| u32::from(length).saturating_add(1));
  let delays = stated(values.buffer_delay_length_minus_one);
  fits_width(
    values.maximum_frame_width_minus_one,
    stated(values.frame_width_bits_minus_one),
  ) && fits_width(
    values.maximum_frame_height_minus_one,
    stated(values.frame_height_bits_minus_one),
  ) && points
    .iter()
    .all(|point| fits_width(point.decoder_buffer_delay, delays) && fits_width(point.encoder_buffer_delay, delays))
}

/// The OBU header's fields with its `obu_size`, each of width 0 where its flag leaves it out, from the bit after
/// `obu_type`.
fn header_fields(values: &Av1Values) -> Vec<(u32, bool)> {
  let extension = values.obu_extension_flag == Some(true);
  let sized = values.obu_has_size_field == Some(true);
  let width = |taken: bool, bits: u32| if taken { bits } else { 0 };
  vec![
    (1, values.obu_extension_flag.is_some()),
    (1, values.obu_has_size_field.is_some()),
    (1, values.obu_reserved_bit.is_some()),
    (
      width(extension, TEMPORAL_IDENTIFIER_BITS),
      values.temporal_identifier.is_some(),
    ),
    (
      width(extension, SPATIAL_IDENTIFIER_BITS),
      values.spatial_identifier.is_some(),
    ),
    (
      width(extension, OBU_EXTENSION_RESERVED_BITS),
      values.extension_header_reserved_bits.is_some(),
    ),
    (width(sized, OBU_SIZE_BITS), values.obu_size.is_some()),
  ]
}

/// The shape of a sequence header's fields with its operating points.
fn sequence(values: &Av1Values, points: &[Av1OperatingPointValues]) -> Shape {
  let header = header_fields(values);
  // The reader keeps the OBU header and `obu_size` once it has read them all.
  let whole = header.iter().all(|&(width, read)| read == (width > 0));
  let none = header.iter().all(|&(_, read)| !read);
  if !form::fits(values)
    || !points.iter().all(form::operating_point_fits)
    || !stated_widths_fit(values, points)
    || !(whole || none)
    || points.len() > operating_point_count(values)
    || points.contains(&Av1OperatingPointValues::default())
  {
    return Shape::Invalid;
  }
  if values.sequence_profile.is_some_and(|profile| profile > LAST_PROFILE) {
    // The reader reads a profile after the whole OBU header, within an `obu_size` above 0 (the review of revision 202
    // of plan Phase 4, task 6, part 6b).
    if !whole || values.obu_size == Some(0) {
      return Shape::Invalid;
    }
    return Shape::Future {
      stopped: points.is_empty()
        && holds_only!(
          values,
          Av1Values,
          [
            obu_extension_flag,
            obu_has_size_field,
            obu_reserved_bit,
            temporal_identifier,
            spatial_identifier,
            extension_header_reserved_bits,
            obu_size,
            sequence_profile
          ]
        ),
    };
  }
  let leading = header.len();
  let mut fields = header;
  let mut gap = None;
  sequence_fields(values, points, &mut |field| {
    if !field.certain && gap.is_none() {
      gap = Some(fields.len());
    }
    fields.push((field.width, field.read));
  });
  // The fields after a `uvlc()` of uncertain width have no known place, so a cut there is not held to a byte.
  let (known, after) = fields.split_at(gap.unwrap_or(fields.len()));
  let reads = fields
    .get(leading..)
    .unwrap_or_default()
    .iter()
    .filter(|&&(_, read)| read)
    .count();
  // The fields read, at their fewest, leave `obu_size` too few bits: the reader stopped at the last of them at the
  // latest (the review of revision 202 of plan Phase 4, task 6, part 6b).
  let over = values
    .obu_size
    .is_some_and(|size| needed(values, points, reads) > bits(size));
  let stops = stops(values, points, reads);
  match Shape::bit_sequence_with_suffix(OBU_LEADING_BITS, known, after, gap.is_some()) {
    Shape::Complete | Shape::Prefix if over => {
      if stops {
        Shape::Malformed
      } else {
        Shape::Invalid
      }
    }
    // A prefix where no bound stops the reader is one that a cut alone leaves, and one whose next field would start
    // inside a byte read is one that a bound stopped (plan section 7.4, "Malformed"; the review of revision 204 of plan
    // Phase 4, task 6, part 6b).
    Shape::Prefix if !stops => Shape::Cut,
    Shape::Invalid if in_order(&fields) && stops => Shape::Malformed,
    shape => shape,
  }
}

/// Whether the fields read are those of their branch, in order, each before the next one read.
fn in_order(fields: &[(u32, bool)]) -> bool {
  fields.iter().all(|&(width, read)| width > 0 || !read)
    && Shape::sequence(
      &fields
        .iter()
        .filter(|&&(width, _)| width > 0)
        .map(|&(_, read)| read)
        .collect::<Vec<_>>(),
    ) != Shape::Invalid
}

/// The bits of `size` bytes.
fn bits(size: u32) -> u64 {
  u64::from(size).saturating_mul(u64::from(u8::BITS))
}

/// The bits from the payload's first that the reader needs its bound to leave once it has read the first `reads`
/// fields of the sequence header, as it checks after each field from `seq_profile` on: those of the fields read, the
/// fewest of the fields after them and the trailing one bit; before any, those of `seq_profile`, which a bound before
/// its end keeps it from. A width that is not certain counts its fewest bits.
fn needed(values: &Av1Values, points: &[Av1OperatingPointValues], reads: usize) -> u64 {
  if reads == 0 {
    return u64::from(PROFILE_BITS);
  }
  let extent = extent(values, points, reads);
  extent.read.saturating_add(extent.fewest).saturating_add(1)
}

/// Whether a bound of the sequence header, its `obu_size` or, where it states none, the end of the packet that it
/// fills, at any byte (binding 2.4), stops the reader with its first `reads` fields read (plan section 7.4,
/// "Malformed"): at the last of them, whose check needs more bits than the bound leaves where the check before it did
/// not, or within the `uvlc()` after them, whose leading zeros need more bits at each, without end. A `uvlc()` read is
/// never the last, since its last check within it, at its last leading zero or once its one bit gives its width, needs
/// the bits that the check after it needs (the review of revision 204 of plan Phase 4, task 6, part 6b). One read as
/// `(1 << 32) - 1` may have had more than 32 leading zeros, which move the bits needed from it on by as many, so after
/// it any field that needs more bits than the one before it can be the last. A header whose OBU header alone was read
/// is stopped by what it states, such as a payload past its packet's end.
fn stops(values: &Av1Values, points: &[Av1OperatingPointValues], reads: usize) -> bool {
  let Some(earlier) = reads.checked_sub(1) else {
    return true;
  };
  let end = values.obu_size.map(bits);
  let last = extent(values, points, reads);
  let need = needed(values, points, reads);
  if last.next_variable && end.is_none_or(|end| need <= end) {
    return true;
  }
  if last.last_variable {
    return false;
  }
  let before = needed(values, points, earlier);
  match end {
    Some(end) if last.certain => before <= end && end < need,
    Some(end) => before <= end && before < need,
    None if last.certain => before.next_multiple_of(u64::from(u8::BITS)) < need,
    None => before < need,
  }
}

/// The shape of a configuration record's fields: a record is kept once its marker is read, which the reader keeps set
/// alone, since a record whose marker is 0 is malformed at its first bit.
pub(super) fn configuration_shape(values: &Av1CodecConfigurationValues) -> Shape {
  if values.marker != Some(true) || !form::configuration_fits(values) {
    return Shape::Invalid;
  }
  if values.version.is_some_and(|version| version != RECORD_VERSION) {
    return Shape::Future {
      stopped: holds_only!(values, Av1CodecConfigurationValues, [marker, version]),
    };
  }
  let delay = values.initial_presentation_delay_present;
  let width = |taken: bool| if taken { PRESENTATION_DELAY_BITS } else { 0 };
  let fields = Shape::bit_sequence(
    0,
    &[
      (1, values.marker.is_some()),
      (RECORD_VERSION_BITS, values.version.is_some()),
      (PROFILE_BITS, values.sequence_profile.is_some()),
      (LEVEL_INDEX_BITS, values.sequence_level_index.is_some()),
      (1, values.sequence_tier.is_some()),
      (1, values.high_bit_depth.is_some()),
      (1, values.twelve_bit.is_some()),
      (1, values.monochrome.is_some()),
      (1, values.chroma_subsampling_x.is_some()),
      (1, values.chroma_subsampling_y.is_some()),
      (SAMPLE_POSITION_BITS, values.chroma_sample_position.is_some()),
      (RECORD_RESERVED_BITS, values.reserved.is_some()),
      (1, delay.is_some()),
      (
        width(delay == Some(true)),
        values.initial_presentation_delay_minus_one.is_some(),
      ),
      (
        width(delay == Some(false)),
        values.presentation_delay_reserved.is_some(),
      ),
    ],
  );
  // A reserved `seq_profile` stops the reader once the record's fixed fields are read, before its sequence header.
  if fields == Shape::Complete && values.sequence_profile.is_some_and(|profile| profile > LAST_PROFILE) {
    Shape::Future { stopped: true }
  } else {
    fields
  }
}

/// Whether the exact values of the details hold the frame rate exactly where it lies beyond the exact range, and only
/// there: one value of the field `frame_rate` of the stream, the rate in lowest terms, whose inputs are the three
/// fields of the timing information that give it, in their order (R24; `json-output.md` section 8.9).
#[cfg(feature = "serde")]
pub(super) fn exact_frame_rate(values: &Av1Values, exact: &[crate::details::ExactValue]) -> bool {
  use super::constants::{FRAME_RATE_FIELD, FRAME_RATE_INPUTS};
  use super::rate::{Timing, timing};
  use crate::form::canonical;

  let mut rates = exact.iter().filter(|value| value.field() == FRAME_RATE_FIELD);
  let beyond = match timing(values) {
    Timing::Rate { numerator, denominator } => i64::try_from(numerator)
      .ok()
      .and_then(|numerator| crate::Rational::new(numerator, denominator))
      .is_none()
      .then_some((numerator, denominator)),
    Timing::Unstated | Timing::Forbidden => None,
  };
  let Some((numerator, denominator)) = beyond else {
    return rates.next().is_none();
  };
  let (Some(rate), None) = (rates.next(), rates.next()) else {
    return false;
  };
  let stated = [
    values.number_of_units_in_display_tick,
    values.time_scale,
    values.number_of_ticks_per_picture_minus_one,
  ];
  rate.stream().is_some()
    && canonical::<u64>(rate.numerator()) == Some(numerator)
    && rate.denominator().and_then(canonical::<u64>) == Some(denominator)
    && rate.inputs().len() == FRAME_RATE_INPUTS.len()
    && rate
      .inputs()
      .iter()
      .zip(FRAME_RATE_INPUTS)
      .zip(stated)
      .all(|((input, name), value)| input.name() == *name && canonical::<u64>(input.value()) == value.map(u64::from))
}
