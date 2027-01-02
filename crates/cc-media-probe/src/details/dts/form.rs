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

//! The values that each field of a DTS frame, of the DTS specific box and of their records can have by itself (ETSI TS
//! 102 114 V1.6.1, sections 5.4.2, 7.5.2 and 7.5.3, annex E section E.2.2.3), which is all that the reader of the form
//! asks of it, in a record alone as in its details (JSON guide section 8.6).

use super::constants::{
  ASSET_INDEX_BITS, BIT_RESOLUTION_BITS, BOX_FRAME_DURATION_BITS, BOX_REPRESENTATION_TYPE_BITS, BOX_RESERVED_BITS,
  CHANNEL_ARRANGEMENT_BITS, CHANNELS_BITS, CODING_MODE_BITS, COPY_HISTORY_BITS, CORE_ASSET_INDEX_BITS,
  CORE_LAYOUT_BITS, CORE_SIZE_BITS, CORE_SUBSTREAM_INDEX_BITS, COUNT_BITS, DEFICIT_SAMPLE_COUNT_BITS,
  DESCRIPTOR_SIZE_BITS, DIALOG_NORMALIZATION_BITS, EXTENSION_AUDIO_DESCRIPTOR_BITS, EXTENSION_MASK_BITS,
  FRAME_DURATION_BITS, FRAME_TYPE_BITS, LANGUAGE_BITS, LOW_FREQUENCY_EFFECTS_BITS, MASK_SIZE_CODE_BITS,
  MAXIMUM_SAMPLE_RATE_BITS, REFERENCE_CLOCK_BITS, REPRESENTATION_TYPE_BITS, REVISION_BITS, SAMPLE_BLOCKS_BITS,
  SAMPLE_FREQUENCY_BITS, SOURCE_RESOLUTION_BITS, STREAM_CONSTRUCTION_BITS, STREAM_IDENTIFIER_BITS,
  TRANSMISSION_RATE_BITS, TYPE_DESCRIPTOR_BITS,
};
use super::{DtsAssetValues, DtsPresentationValues, DtsValues};
use crate::details::widths::fields_fit;
use crate::utilities::dts::constants::{DTS_SIZE_BITS, DTS_SUBSTREAM_INDEX_BITS, LARGE_HEADER_BITS, LARGE_SIZE_BITS};

/// Whether each field fits its syntax element.
pub(super) fn fits(values: &DtsValues) -> bool {
  fields_fit!(values, {
    frame_type: FRAME_TYPE_BITS,
    deficit_sample_count: DEFICIT_SAMPLE_COUNT_BITS,
    sample_blocks: SAMPLE_BLOCKS_BITS,
    frame_size: DTS_SIZE_BITS,
    channel_arrangement: CHANNEL_ARRANGEMENT_BITS,
    sample_frequency: SAMPLE_FREQUENCY_BITS,
    transmission_rate: TRANSMISSION_RATE_BITS,
    fixed_bit: 1,
    extension_audio_descriptor: EXTENSION_AUDIO_DESCRIPTOR_BITS,
    low_frequency_effects: LOW_FREQUENCY_EFFECTS_BITS,
    encoder_software_revision: REVISION_BITS,
    copy_history: COPY_HISTORY_BITS,
    source_pcm_resolution: SOURCE_RESOLUTION_BITS,
    dialog_normalization: DIALOG_NORMALIZATION_BITS,
    extension_substream_index: DTS_SUBSTREAM_INDEX_BITS,
    extension_header_size_minus_one: LARGE_HEADER_BITS,
    extension_substream_size_minus_one: LARGE_SIZE_BITS,
    reference_clock_code: REFERENCE_CLOCK_BITS,
    frame_duration_code: FRAME_DURATION_BITS,
    presentation_count_minus_one: COUNT_BITS,
    asset_count_minus_one: COUNT_BITS,
    frame_duration: BOX_FRAME_DURATION_BITS,
    stream_construction: STREAM_CONSTRUCTION_BITS,
    core_layout: CORE_LAYOUT_BITS,
    core_size: CORE_SIZE_BITS,
    representation_type: BOX_REPRESENTATION_TYPE_BITS,
    reserved: BOX_RESERVED_BITS,
  })
}

/// Whether each field of `presentation` fits its syntax element.
pub(super) fn presentation_fits(presentation: &DtsPresentationValues) -> bool {
  fields_fit!(presentation, {
    active_substream_mask: 1_u32.wrapping_shl(DTS_SUBSTREAM_INDEX_BITS),
    core_substream_index: CORE_SUBSTREAM_INDEX_BITS,
    core_asset_index: CORE_ASSET_INDEX_BITS,
  })
}

/// Whether each field of `asset` fits its syntax element.
pub(super) fn asset_fits(asset: &DtsAssetValues) -> bool {
  fields_fit!(asset, {
    data_size_minus_one: LARGE_SIZE_BITS,
    descriptor_size_minus_one: DESCRIPTOR_SIZE_BITS,
    index: ASSET_INDEX_BITS,
    type_descriptor: TYPE_DESCRIPTOR_BITS,
    language: LANGUAGE_BITS,
    bit_resolution_minus_one: BIT_RESOLUTION_BITS,
    maximum_sample_rate: MAXIMUM_SAMPLE_RATE_BITS,
    channel_count_minus_one: CHANNELS_BITS,
    speaker_mask_size_code: MASK_SIZE_CODE_BITS,
    representation_type: REPRESENTATION_TYPE_BITS,
    coding_mode: CODING_MODE_BITS,
    core_extension_mask: EXTENSION_MASK_BITS,
    stream_identifier: STREAM_IDENTIFIER_BITS,
  })
}
