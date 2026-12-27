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

//! Wire widths and legal prefixes of the two AAC representations. ISO/IEC 14496-3 description
//! section 2, the 2001 replacement table 80, 2009 table 1.15 and 13818-7 description section 2.
//! For raw block offsets see US 7,039,850 B2, columns 4 and 5.

use super::{
  AacValues,
  constants::{BSAC, DELAY_BITS, IDENTIFIER_BITS, STEREO_MARKER_BITS, SYNCHRONIZATION_EXTENSION},
};
use crate::Codec;
use crate::details::Shape;
use crate::details::audio_specific_configuration::{
  codec,
  constants::{CHANNEL_BITS, EXPLICIT, FREQUENCY_BITS, INDEX_BITS, REPLICATION, STEREO},
  object_width, valid_object,
};
use crate::utilities::mpeg_audio::{
  constants::{
    ADTS_BLOCK_CHECK_LENGTH, ADTS_BLOCK_POSITION_LENGTH, ADTS_BLOCKS_BITS, ADTS_CHANNEL_BITS, ADTS_FULLNESS_BITS,
    ADTS_LAYER_BITS, ADTS_LENGTH_BITS, ADTS_PROFILE_BITS, ADTS_PROTECTED_HEADER_LENGTH, ADTS_RATE_BITS,
    ADTS_RESERVED_PROFILE, ADTS_SYNCHRONIZATION_BITS, LARGEST_ADTS_RATE_INDEX, MPEG_TWO_ADTS,
    MPEG_TWO_RESERVED_RATE_INDEX,
  },
  least_adts_length,
};

impl AacValues {
  pub(crate) fn invalid_adts_layer(&self) -> bool {
    self.layer.is_some_and(|layer| layer != 0)
  }

  pub(crate) fn reserved_adts_profile(&self) -> bool {
    self.mpeg_version.map(u32::from) == Some(MPEG_TWO_ADTS)
      && self.profile_object_type.map(u32::from) == Some(ADTS_RESERVED_PROFILE)
  }

  pub(crate) fn invalid_adts_rate(&self) -> bool {
    let Some((version, index)) = self.mpeg_version.zip(self.sampling_frequency_index) else {
      return false;
    };
    u32::from(index) > LARGEST_ADTS_RATE_INDEX
      || (u32::from(version) == MPEG_TWO_ADTS && u32::from(index) == MPEG_TWO_RESERVED_RATE_INDEX)
  }

  /// Offsets start at the first raw block. Leave room for each of the remaining CRCs.
  pub(crate) fn invalid_block_positions(&self) -> usize {
    let Some((length, count)) = self.frame_length.zip(self.raw_data_blocks_minus_one) else {
      return 0;
    };
    let count = usize::from(count);
    let header = ADTS_PROTECTED_HEADER_LENGTH.saturating_add(count.saturating_mul(ADTS_BLOCK_POSITION_LENGTH));
    let payload = usize::from(length).saturating_sub(header);
    let mut invalid = 0_usize;
    let mut previous = 0_usize;
    for (index, position) in [
      self.second_block_position,
      self.third_block_position,
      self.fourth_block_position,
    ]
    .into_iter()
    .flatten()
    .enumerate()
    {
      let offset = usize::from(position);
      let remaining = count.saturating_sub(index).saturating_mul(ADTS_BLOCK_CHECK_LENGTH);
      if offset < previous.saturating_add(ADTS_BLOCK_CHECK_LENGTH) || offset.saturating_add(remaining) > payload {
        invalid = invalid.saturating_add(1);
      }
      previous = offset;
    }
    invalid
  }

  fn forbidden_adts_fields(&self) -> bool {
    self.invalid_adts_layer()
      || self.reserved_adts_profile()
      || self.invalid_adts_rate()
      || self.invalid_block_positions() != 0
  }
}

pub(super) fn shape(fields: &AacValues) -> Shape {
  if fields.core_channel_count != fields.channels()
    || fields
      .implicit_extension_possible
      .is_some_and(|implicit| implicit != fields.implicit())
  {
    return Shape::Invalid;
  }
  let shape = if fields.mpeg_version.is_some() {
    adts(fields)
  } else {
    configuration(fields)
  };
  // Table 80 places extensionFlag3 after a deferred program configuration.
  // A writer that finishes must include the flag even without a trailing marker.
  let deferred =
    fields.channel_configuration == Some(0) && fields.extension_flag == Some(true) && fields.extension_flag_3.is_none();
  match (shape, fields.implicit_extension_possible) {
    (Shape::Complete, Some(_)) if fields.mpeg_version.is_some() => Shape::Frame {
      partial: fields.partial(),
      forbidden: fields.forbidden_adts_fields(),
    },
    (Shape::Complete, Some(_)) if deferred => Shape::Deferred,
    (Shape::Complete, Some(_)) if fields.partial() => Shape::Partial,
    (Shape::Complete, Some(_)) => Shape::Complete,
    (Shape::Complete, None) if may_wait_for_extension(fields) => Shape::Prefix,
    (Shape::Complete, None) | (_, Some(_)) => Shape::Invalid,
    _ => shape,
  }
}

/// The derived flag follows the last field immediately, except when the reader
/// still needs an end signal or another byte for an optional extension.
fn may_wait_for_extension(fields: &AacValues) -> bool {
  if fields.audio_object_type.is_none() || !fields.general() {
    return false;
  }
  // A newer reader may still be inside the program configuration.
  if fields.channel_configuration == Some(0)
    && fields.extension_identifier.is_none()
    && fields.extension_flag_3.is_none()
  {
    return true;
  }
  !fields.hierarchical()
    && fields.extension_flag_3 != Some(true)
    && matches!(fields.extension_audio_object_type, None | Some(REPLICATION))
    && fields.parametric_stereo.is_none()
}

fn adts(fields: &AacValues) -> Shape {
  if fields.core_audio_object_type.is_some()
    || fields.extension_sampling_frequency_index.is_some()
    || fields.extension_sampling_frequency.is_some()
    || fields.extension_channel_configuration.is_some()
    || fields.frame_length_flag.is_some()
    || fields.depends_on_core_coder.is_some()
    || fields.core_coder_delay.is_some()
    || fields.extension_flag.is_some()
    || fields.extension_flag_3.is_some()
    || fields.extension_identifier.is_some()
    || fields.extension_audio_object_type.is_some()
    || fields.spectral_band_replication.is_some()
    || fields.parametric_stereo.is_some()
    || fields.audio_object_type.is_some()
    || fields.sampling_frequency.is_some()
    || !Shape::fits_width(fields.mpeg_version, 1)
    || !Shape::fits_width(fields.layer, ADTS_LAYER_BITS)
    || !Shape::fits_width(fields.profile_object_type, ADTS_PROFILE_BITS)
    || !Shape::fits_width(fields.sampling_frequency_index, ADTS_RATE_BITS)
    || !Shape::fits_width(fields.channel_configuration, ADTS_CHANNEL_BITS)
    || !Shape::fits_width(fields.frame_length, ADTS_LENGTH_BITS)
    || !Shape::fits_width(fields.buffer_fullness, ADTS_FULLNESS_BITS)
    || !Shape::fits_width(fields.raw_data_blocks_minus_one, ADTS_BLOCKS_BITS)
  {
    return Shape::Invalid;
  }
  let base = Shape::bit_sequence(
    ADTS_SYNCHRONIZATION_BITS,
    &[
      (1, fields.mpeg_version.is_some()),
      (ADTS_LAYER_BITS, fields.layer.is_some()),
      (1, fields.protection_absent.is_some()),
      (ADTS_PROFILE_BITS, fields.profile_object_type.is_some()),
      (ADTS_RATE_BITS, fields.sampling_frequency_index.is_some()),
      (1, fields.private_bit.is_some()),
      (ADTS_CHANNEL_BITS, fields.channel_configuration.is_some()),
      (1, fields.original_copy.is_some()),
      (1, fields.home.is_some()),
      (1, fields.copyright_identification_bit.is_some()),
      (1, fields.copyright_identification_start.is_some()),
      (ADTS_LENGTH_BITS, fields.frame_length.is_some()),
      (ADTS_FULLNESS_BITS, fields.buffer_fullness.is_some()),
      (ADTS_BLOCKS_BITS, fields.raw_data_blocks_minus_one.is_some()),
    ],
  );
  let positions = [
    fields.second_block_position,
    fields.third_block_position,
    fields.fourth_block_position,
  ];
  let following = positions.iter().any(Option::is_some) || fields.crc_check.is_some();
  if base == Shape::Invalid {
    return base;
  }
  let unprotected = fields.protection_absent == Some(true);
  let length = fields.frame_length.map(usize::from);
  let blocks = fields.raw_data_blocks_minus_one.unwrap_or_default();
  if length.is_some_and(|size| size < least_adts_length(u32::from(unprotected), 0)) {
    return base.at_bad_size(fields.buffer_fullness.is_some() || following);
  }
  if base != Shape::Complete || unprotected {
    return if following { Shape::Invalid } else { base };
  }
  if length.is_some_and(|size| size < least_adts_length(0, u32::from(blocks))) {
    return if following { Shape::Invalid } else { Shape::Malformed };
  }
  let mut complete = true;
  for (index, word) in positions.into_iter().enumerate() {
    if word.is_some() && (!complete || index >= usize::from(blocks)) {
      return Shape::Invalid;
    }
    complete &= index >= usize::from(blocks) || word.is_some();
  }
  match (complete, fields.crc_check) {
    (_, None) => Shape::Prefix,
    (true, Some(_)) => Shape::Complete,
    _ => Shape::Invalid,
  }
}

fn configuration(fields: &AacValues) -> Shape {
  if fields.layer.is_some()
    || fields.protection_absent.is_some()
    || fields.profile_object_type.is_some()
    || fields.private_bit.is_some()
    || fields.original_copy.is_some()
    || fields.home.is_some()
    || fields.copyright_identification_bit.is_some()
    || fields.copyright_identification_start.is_some()
    || fields.frame_length.is_some()
    || fields.buffer_fullness.is_some()
    || fields.raw_data_blocks_minus_one.is_some()
    || fields.second_block_position.is_some()
    || fields.third_block_position.is_some()
    || fields.fourth_block_position.is_some()
    || fields.crc_check.is_some()
    || fields
      .audio_object_type
      .is_some_and(|object| codec(object) != Codec::Aac)
    || fields.core_audio_object_type.is_some_and(|value| !valid_object(value))
    || fields
      .extension_audio_object_type
      .is_some_and(|value| !valid_object(value))
    || !Shape::fits_width(fields.channel_configuration, CHANNEL_BITS)
    || !Shape::fits_width(fields.extension_channel_configuration, CHANNEL_BITS)
    || !Shape::fits_width(fields.sampling_frequency_index, INDEX_BITS)
    || !Shape::fits_width(fields.extension_sampling_frequency_index, INDEX_BITS)
    || !Shape::fits_width(fields.sampling_frequency, FREQUENCY_BITS)
    || !Shape::fits_width(fields.extension_sampling_frequency, FREQUENCY_BITS)
    || !Shape::fits_width(fields.core_coder_delay, DELAY_BITS)
    || fields
      .extension_identifier
      .is_some_and(|identifier| identifier != SYNCHRONIZATION_EXTENSION)
  {
    return Shape::Invalid;
  }
  configuration_order(fields)
}

fn configuration_order(fields: &AacValues) -> Shape {
  let hierarchical = fields.hierarchical();
  let general = fields.general();
  let program = fields.channel_configuration == Some(0);
  let trailing = fields.extension_identifier.is_some();
  let extension = fields.extension_audio_object_type;
  let replication = fields.spectral_band_replication;
  let stereo = fields.parametric_stereo;
  let frequency = hierarchical || replication == Some(true);
  // Replacement table 80 places the program configuration before extensionFlag3.
  // This writer stops there. A writer that continues must follow the same flag.
  let continued = trailing || fields.extension_flag_3.is_some();
  let core_extension = fields.extension_flag == Some(true) && (!program || continued);
  if (hierarchical
    && (replication != Some(true) || stereo != (fields.audio_object_type == Some(STEREO)).then_some(true)))
    || (trailing && (hierarchical || !general || fields.extension_flag_3 == Some(true)))
    || (!hierarchical && stereo.is_some() && extension != Some(REPLICATION))
  {
    return Shape::Invalid;
  }
  // A byte-aligned configuration ending immediately after the identifier normally has
  // at least five bits left for the extension type. Only extensionFlag3 without a core
  // delay leaves four (16 + 1 + 11 bits, plus an optional 24-bit frequency).
  // A deferred program configuration leaves the exact offset unknown here.
  let type_optional = program || (core_extension && fields.depends_on_core_coder == Some(false));
  let width = |required: bool, bits| if required { bits } else { 0 };
  let explicit = fields.extension_sampling_frequency_index == Some(EXPLICIT);
  // Hierarchical and trailing signaling use the same frequency fields at different positions.
  Shape::bit_sequence_with_suffix(
    0,
    &[
      (
        object_width(fields.audio_object_type),
        fields.audio_object_type.is_some(),
      ),
      (INDEX_BITS, fields.sampling_frequency_index.is_some()),
      (
        width(fields.sampling_frequency_index == Some(EXPLICIT), FREQUENCY_BITS),
        fields.sampling_frequency.is_some(),
      ),
      (CHANNEL_BITS, fields.channel_configuration.is_some()),
      (
        width(hierarchical, INDEX_BITS),
        hierarchical && fields.extension_sampling_frequency_index.is_some(),
      ),
      (
        width(hierarchical && explicit, FREQUENCY_BITS),
        hierarchical && fields.extension_sampling_frequency.is_some(),
      ),
      (
        width(hierarchical, object_width(fields.core_audio_object_type)),
        fields.core_audio_object_type.is_some(),
      ),
      (width(general, 1), fields.frame_length_flag.is_some()),
      (width(general, 1), fields.depends_on_core_coder.is_some()),
      (
        width(fields.depends_on_core_coder == Some(true), DELAY_BITS),
        fields.core_coder_delay.is_some(),
      ),
      (width(general, 1), fields.extension_flag.is_some()),
    ],
    &[
      (width(core_extension, 1), fields.extension_flag_3.is_some()),
      (width(trailing, IDENTIFIER_BITS), trailing),
      (
        width(
          trailing && (!type_optional || extension.is_some()),
          object_width(extension),
        ),
        extension.is_some(),
      ),
      (
        width(matches!(extension, Some(REPLICATION | BSAC)), 1),
        !hierarchical && replication.is_some(),
      ),
      (
        width(!hierarchical && frequency, INDEX_BITS),
        !hierarchical && fields.extension_sampling_frequency_index.is_some(),
      ),
      (
        width(!hierarchical && frequency && explicit, FREQUENCY_BITS),
        !hierarchical && fields.extension_sampling_frequency.is_some(),
      ),
      (
        width(
          fields.core_audio_object_type == Some(BSAC) || extension == Some(BSAC),
          CHANNEL_BITS,
        ),
        fields.extension_channel_configuration.is_some(),
      ),
      (
        width(!hierarchical && stereo.is_some(), STEREO_MARKER_BITS),
        !hierarchical && stereo.is_some(),
      ),
    ],
    program,
  )
}
