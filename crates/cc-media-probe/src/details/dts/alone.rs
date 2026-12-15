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

//! ETSI TS 102 114 V1.6.1, sections 7.5.2 and 7.5.3: the rules that a presentation or asset record's own members
//! follow, which hold alone as inside its details (`json-output.md` section 2, "Alone or nested"). The fields come in
//! the order of the syntax, and each that a branch leaves out is absent; the presence flags that the details do not
//! keep leave their fields optional.

use super::constants::{
  ACTIVE_ASSET_MASK_BITS, ASSET_INDEX_BITS, BIT_RESOLUTION_BITS, CHANNELS_BITS, CODING_MODE_BITS, COMPONENT_MODE,
  CORE_ASSET_INDEX_BITS, CORE_SUBSTREAM_INDEX_BITS, DESCRIPTOR_SIZE_BITS, EMBEDDED_SIX_CHANNELS_ABOVE,
  EMBEDDED_STEREO_ABOVE, EXTENSION_MASK_BITS, LANGUAGE_BITS, LOSSLESS_COMPONENT, LOSSLESS_MODE, MASK_SIZE_CODE_BITS,
  MAXIMUM_SAMPLE_RATE_BITS, REPRESENTATION_TYPE_BITS, STREAM_IDENTIFIER_BITS, TYPE_DESCRIPTOR_BITS,
};
use super::least::mask_width;
use super::{DtsAssetValues, DtsPresentationValues};
use crate::details::Shape;
#[cfg(feature = "serde")]
use crate::utilities::dts::constants::SMALL_SIZE_BITS;
use crate::utilities::dts::constants::{DTS_SUBSTREAM_INDEX_BITS, LARGE_SIZE_BITS};

/// A field in the order of the syntax, with whether it is present.
#[derive(Clone, Copy)]
pub(super) enum Field {
  /// A field that the syntax reads here: once one is absent, every field after it is.
  Required(bool),
  /// A field that a presence flag that the details do not keep may leave out.
  Optional(bool),
  /// A field that the branch taken leaves out.
  Absent(bool),
}

impl Field {
  /// A field that the syntax reads where `read`, and leaves out otherwise.
  pub(super) fn when(read: bool, present: bool) -> Field {
    if read {
      Field::Required(present)
    } else {
      Field::Absent(present)
    }
  }
}

/// The shape of `fields` in the order of the syntax: every required field present, the leading ones up to a cut, or
/// none; a field present after a cut, or one that the branch leaves out, is invalid.
pub(super) fn ordered(fields: &[Field]) -> Shape {
  let mut cut = false;
  let mut any = false;
  for &field in fields {
    match field {
      Field::Absent(true) => return Shape::Invalid,
      Field::Required(true) | Field::Optional(true) if cut => return Shape::Invalid,
      Field::Required(true) | Field::Optional(true) => any = true,
      Field::Required(false) => cut = true,
      Field::Optional(false) | Field::Absent(false) => {}
    }
  }
  match (any, cut) {
    (false, _) => Shape::Empty,
    (true, true) => Shape::Prefix,
    (true, false) => Shape::Complete,
  }
}

/// Whether any of `fields` after the one at `place` is present.
pub(super) fn any_after(fields: &[Field], place: usize) -> bool {
  fields
    .get(place.saturating_add(1)..)
    .unwrap_or_default()
    .iter()
    .any(|field| {
      matches!(
        field,
        Field::Required(true) | Field::Optional(true) | Field::Absent(true)
      )
    })
}

/// Whether each field of `presentation` fits its syntax element, and its asset masks name only the substreams that
/// `nuActiveExSSMask` activates.
pub(super) fn presentation_widths(presentation: &DtsPresentationValues) -> bool {
  let substreams = 1_u32.checked_shl(DTS_SUBSTREAM_INDEX_BITS).unwrap_or_default();
  let active = presentation.active_substream_mask.unwrap_or_default();
  let stray = presentation.active_asset_masks.is_some_and(|masks| {
    (0..substreams).any(|substream| {
      let byte = masks
        .checked_shr(substream.saturating_mul(ACTIVE_ASSET_MASK_BITS))
        .unwrap_or_default()
        & u32::from(u8::MAX);
      byte != 0 && active.checked_shr(substream).unwrap_or_default() & 1 == 0
    })
  });
  !stray
    && Shape::fits_width(presentation.active_substream_mask, substreams)
    && Shape::fits_width(presentation.core_substream_index, CORE_SUBSTREAM_INDEX_BITS)
    && Shape::fits_width(presentation.core_asset_index, CORE_ASSET_INDEX_BITS)
}

/// The `nuActiveExSSMask` of `presentation`, which the header reads for every presentation, where its static fields
/// are present, before any `nuActiveAssetMask`.
pub(super) fn presentation_mask(presentation: &DtsPresentationValues, statics: bool) -> Field {
  Field::when(statics, presentation.active_substream_mask.is_some())
}

/// The `nuActiveAssetMask` of each substream that `presentation` activates, read after every presentation's
/// `nuActiveExSSMask`.
pub(super) fn presentation_assets(presentation: &DtsPresentationValues, statics: bool) -> Field {
  Field::when(statics, presentation.active_asset_masks.is_some())
}

/// The flag of `presentation`'s backward-compatible core, which the header reads after the asset descriptors.
pub(super) fn presentation_flag(presentation: &DtsPresentationValues) -> Field {
  Field::Required(presentation.backward_compatible_core.is_some())
}

/// The indices of `presentation`'s backward-compatible core, read after every presentation's flag where it is set.
pub(super) fn presentation_indices(presentation: &DtsPresentationValues) -> Vec<Field> {
  let core = presentation.backward_compatible_core == Some(true);
  vec![
    Field::when(core, presentation.core_substream_index.is_some()),
    Field::when(core, presentation.core_asset_index.is_some()),
  ]
}

/// Whether `presentation` follows the rules of its own members: its widths, and its fields in order, the masks
/// present where the header's static fields are, which the presence of its first mask shows alone.
#[cfg(feature = "serde")]
pub(super) fn presentation_holds(presentation: &DtsPresentationValues) -> bool {
  let statics = presentation.active_substream_mask.is_some();
  let mut fields = vec![
    presentation_mask(presentation, statics),
    presentation_assets(presentation, statics),
    presentation_flag(presentation),
  ];
  fields.extend(presentation_indices(presentation));
  presentation_widths(presentation) && ordered(&fields) != Shape::Invalid
}

/// Whether each field of `asset` fits its syntax element.
pub(super) fn asset_widths(asset: &DtsAssetValues) -> bool {
  let mask = asset.speaker_mask_size_code.map_or(0, mask_width);
  Shape::fits_width(asset.data_size_minus_one, LARGE_SIZE_BITS)
    && Shape::fits_width(asset.descriptor_size_minus_one, DESCRIPTOR_SIZE_BITS)
    && Shape::fits_width(asset.index, ASSET_INDEX_BITS)
    && Shape::fits_width(asset.type_descriptor, TYPE_DESCRIPTOR_BITS)
    && Shape::fits_width(asset.language, LANGUAGE_BITS)
    && Shape::fits_width(asset.bit_resolution_minus_one, BIT_RESOLUTION_BITS)
    && Shape::fits_width(asset.maximum_sample_rate, MAXIMUM_SAMPLE_RATE_BITS)
    && Shape::fits_width(asset.channel_count_minus_one, CHANNELS_BITS)
    && Shape::fits_width(asset.speaker_mask_size_code, MASK_SIZE_CODE_BITS)
    && Shape::fits_width(asset.speaker_activity_mask, mask)
    && Shape::fits_width(asset.representation_type, REPRESENTATION_TYPE_BITS)
    && Shape::fits_width(asset.coding_mode, CODING_MODE_BITS)
    && Shape::fits_width(asset.core_extension_mask, EXTENSION_MASK_BITS)
    && Shape::fits_width(asset.stream_identifier, STREAM_IDENTIFIER_BITS)
}

/// The size of `asset`'s data, which the header reads before every descriptor.
pub(super) fn asset_size(asset: &DtsAssetValues) -> Field {
  Field::Required(asset.data_size_minus_one.is_some())
}

/// The fields of `asset`'s descriptor in order (tables 7-5 and 7-7), its static fields read where `statics`: the type
/// and the language optional, by flags that the details do not keep; the embedded downmix flags by the channels of an
/// asset of one-to-one channels, the speaker mask optional beside them, and the representation type otherwise; then
/// the coding mode, the components of mode 0 and the stream identifier of a lossless component.
pub(super) fn asset_descriptor(asset: &DtsAssetValues, statics: bool) -> Vec<Field> {
  let channels = asset.channel_count_minus_one.map(|count| count.saturating_add(1));
  let one_to_one = asset.one_to_one;
  let mapped = one_to_one == Some(true);
  let above = |least: u8| mapped && channels.is_none_or(|channels| channels > least);
  let mode = asset.coding_mode;
  let components = asset.core_extension_mask;
  let lossless = mode == Some(LOSSLESS_MODE)
    || (mode == Some(COMPONENT_MODE) && components.is_none_or(|mask| mask & LOSSLESS_COMPONENT != 0));
  let speaker = |present: bool| {
    if statics && one_to_one != Some(false) {
      Field::Optional(present)
    } else {
      Field::Absent(present)
    }
  };
  vec![
    Field::Required(asset.descriptor_size_minus_one.is_some()),
    Field::Required(asset.index.is_some()),
    if statics {
      Field::Optional(asset.type_descriptor.is_some())
    } else {
      Field::Absent(asset.type_descriptor.is_some())
    },
    if statics {
      Field::Optional(asset.language.is_some())
    } else {
      Field::Absent(asset.language.is_some())
    },
    Field::when(statics, asset.bit_resolution_minus_one.is_some()),
    Field::when(statics, asset.maximum_sample_rate.is_some()),
    Field::when(statics, asset.channel_count_minus_one.is_some()),
    Field::when(statics, one_to_one.is_some()),
    Field::when(statics && above(EMBEDDED_STEREO_ABOVE), asset.embedded_stereo.is_some()),
    Field::when(
      statics && above(EMBEDDED_SIX_CHANNELS_ABOVE),
      asset.embedded_six_channels.is_some(),
    ),
    speaker(asset.speaker_mask_size_code.is_some()),
    Field::when(
      statics && asset.speaker_mask_size_code.is_some(),
      asset.speaker_activity_mask.is_some(),
    ),
    Field::when(statics && one_to_one != Some(true), asset.representation_type.is_some()),
    Field::Required(mode.is_some()),
    Field::when(mode.is_none_or(|mode| mode == COMPONENT_MODE), components.is_some()),
    Field::when(lossless, asset.stream_identifier.is_some()),
  ]
}

/// The ending of a record's check, its message where it does not hold (`json-output.md` section 8.6).
#[cfg(feature = "serde")]
pub(super) fn form(holds: bool) -> Result<(), &'static str> {
  holds.then_some(()).ok_or(super::constants::RECORD_MESSAGE)
}

/// Whether `asset` follows the rules of its own members: its widths, its fields in order, its static fields read
/// where any is present, which shows alone that the header states them, and no field kept after the one where the
/// reader stops its descriptor, for the fewest bits that a header can give them: its sizes take 16 bits where a header
/// of 16-bit sizes can hold it, and 20 otherwise, which shows alone that the header's do (the fourth and fifth reviews
/// of plan Phase 4, task 5, part 5c).
#[cfg(feature = "serde")]
pub(super) fn asset_holds(asset: &DtsAssetValues) -> bool {
  let statics = asset.type_descriptor.is_some() || asset.language.is_some() || asset.bit_resolution_minus_one.is_some();
  let mut fields = vec![asset_size(asset)];
  fields.extend(asset_descriptor(asset, statics));
  let size_bits = if small_holds(asset, statics) {
    SMALL_SIZE_BITS
  } else {
    LARGE_SIZE_BITS
  };
  let stop = super::least::descriptor_stop(asset, statics, false, size_bits);
  asset_widths(asset)
    && ordered(&fields) != Shape::Invalid
    && stop.is_none_or(|place| !any_after(&fields, place.saturating_add(1)))
}

/// Whether a header of 16-bit sizes, `nuBits4ExSSFsize` of 16 with an 8-bit `nuExtSSHeaderSize`, can hold `asset`: one
/// that holds the asset's descriptor, of the bytes that it declares, with the fewest of the header's other fields,
/// those of a substream of index 0 that holds the asset alone, with the static fields where `statics`, and the check,
/// within its 8-bit size, in a substream that holds the header and the asset's data within its 16-bit size (section
/// 7.5.2, table 7-2; the fifth review of plan Phase 4, task 5, part 5c).
#[cfg(feature = "serde")]
fn small_holds(asset: &DtsAssetValues, statics: bool) -> bool {
  use super::constants::CHECK_BYTES;
  use super::least::{descriptor_bytes, header_least, static_least};
  use crate::utilities::dts::constants::{DTS_SYNCHRONIZATION_BITS, DTS_USER_BITS, SMALL_HEADER_BITS};

  let beyond = asset.descriptor_size_minus_one.map_or(0, |size| {
    u32::from(size)
      .saturating_add(1)
      .saturating_mul(u8::BITS)
      .saturating_sub(descriptor_bytes(statics, false))
  });
  let bits = DTS_SYNCHRONIZATION_BITS
    .saturating_add(DTS_USER_BITS)
    .saturating_add(DTS_SUBSTREAM_INDEX_BITS)
    .saturating_add(1)
    .saturating_add(SMALL_HEADER_BITS)
    .saturating_add(header_least(SMALL_SIZE_BITS))
    .saturating_add(if statics { static_least(0) } else { 0 })
    .saturating_add(beyond);
  let header = bits.div_ceil(u8::BITS).saturating_add(CHECK_BYTES);
  let data = asset.data_size_minus_one.unwrap_or_default();
  Shape::fits_width(Some(header.saturating_sub(1)), SMALL_HEADER_BITS)
    && Shape::fits_width(Some(header.saturating_add(data)), SMALL_SIZE_BITS)
}
