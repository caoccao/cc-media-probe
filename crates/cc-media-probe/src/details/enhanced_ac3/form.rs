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

//! The values that each field of an E-AC-3 syncframe's header or of the E-AC-3 specific box can have by itself (ETSI TS
//! 102 366 annex E section E.1.2.2 and annex F section F.6.1), which is all that the reader of the form asks of it, in
//! a record alone as in its details (JSON guide section 8.4).

use super::constants::{
  BLOCK_COUNT_CODE_BITS, CHANNEL_LOCATIONS_BITS, CHANNEL_MAP_BITS, DATA_RATE_BITS, DEPENDENT_RESERVED_BITS,
  DEPENDENT_SUBSTREAMS_BITS, ENTRY_RESERVED_BITS, INDEPENDENT_SUBSTREAMS_BITS,
};
use super::{EnhancedAc3SubstreamValues, EnhancedAc3Values};
use crate::details::ac3::constants::{AUDIO_CODING_MODE_BITS, BIT_STREAM_MODE_BITS, DIALOGUE_NORMALIZATION_BITS};
use crate::details::widths::fields_fit;
use crate::utilities::ac3::constants::{
  AC3_BSID_BITS, AC3_CODE_BITS, AC3_RATE_BITS, ENHANCED_SIZE_BITS, STREAM_TYPE_BITS, SUBSTREAM_BITS,
};

/// Whether each field of the box's header fits its syntax element.
pub(super) fn fits(values: EnhancedAc3Values) -> bool {
  fields_fit!(values, {
    data_rate: DATA_RATE_BITS,
    independent_substreams: INDEPENDENT_SUBSTREAMS_BITS,
  })
}

/// Whether each field of `substream` fits its syntax element.
pub(super) fn substream_fits(substream: &EnhancedAc3SubstreamValues) -> bool {
  fields_fit!(substream, {
    stream_type: STREAM_TYPE_BITS,
    substream_identifier: SUBSTREAM_BITS,
    frame_size: ENHANCED_SIZE_BITS,
    frame_size_code: AC3_CODE_BITS,
    sample_rate_code: AC3_RATE_BITS,
    block_count_code: BLOCK_COUNT_CODE_BITS,
    audio_coding_mode: AUDIO_CODING_MODE_BITS,
    bit_stream_identification: AC3_BSID_BITS,
    dialogue_normalization: DIALOGUE_NORMALIZATION_BITS,
    second_dialogue_normalization: DIALOGUE_NORMALIZATION_BITS,
    channel_map: CHANNEL_MAP_BITS,
    bit_stream_mode: BIT_STREAM_MODE_BITS,
    dependent_substreams: DEPENDENT_SUBSTREAMS_BITS,
    channel_locations: CHANNEL_LOCATIONS_BITS,
    first_reserved: ENTRY_RESERVED_BITS,
    second_reserved: DEPENDENT_RESERVED_BITS,
  })
}
