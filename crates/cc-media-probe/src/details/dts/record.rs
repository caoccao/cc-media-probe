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

//! ETSI TS 102 114 V1.6.1, sections 7.5.2 and 7.5.3: the fields that the parser of this version gives a presentation or
//! an asset together (consistency check, section 8). The fields come in the order of the syntax, and each that a branch
//! leaves out is absent; the presence flags that the details do not keep leave their fields optional.

use super::constants::{
  ACTIVE_ASSET_MASK_BITS, COMPONENT_MODE, EMBEDDED_SIX_CHANNELS_ABOVE, EMBEDDED_STEREO_ABOVE, LOSSLESS_COMPONENT,
  LOSSLESS_MODE,
};
use super::least::mask_width;
use super::{DtsAssetValues, DtsPresentationValues};
use crate::details::ordered::Field;
use crate::details::widths::fits_width;
use crate::utilities::dts::constants::DTS_SUBSTREAM_INDEX_BITS;

/// Whether each field of `presentation` fits its syntax element, and its asset masks name only the substreams that
/// `nuActiveExSSMask` activates.
pub(super) fn presentation_fits(presentation: &DtsPresentationValues) -> bool {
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
  !stray && super::form::presentation_fits(presentation)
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

/// Whether each field of `asset` fits its syntax element, the speaker mask the bits that its size code gives it.
pub(super) fn asset_fits(asset: &DtsAssetValues) -> bool {
  let mask = asset.speaker_mask_size_code.map_or(0, mask_width);
  super::form::asset_fits(asset) && fits_width(asset.speaker_activity_mask, mask)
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
