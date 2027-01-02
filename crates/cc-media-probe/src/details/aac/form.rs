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

//! The values that each field of an AAC configuration or ADTS header can have by itself (ISO/IEC 14496-3 description
//! section 2 and 13818-7 description section 2), which is all that the reader of the form asks of it (JSON guide
//! section 8.3). The two forms share the channel configuration, whose width is that of the wider one.

use super::AacValues;
use super::constants::{DELAY_BITS, IDENTIFIER_BITS};
use crate::details::audio_specific_configuration::{
  AudioSpecificConfigurationValues,
  constants::{CHANNEL_BITS, FREQUENCY_BITS, INDEX_BITS},
  form,
};
use crate::details::widths::fits_width;
use crate::utilities::mpeg_audio::constants::{
  ADTS_BLOCKS_BITS, ADTS_FULLNESS_BITS, ADTS_LAYER_BITS, ADTS_LENGTH_BITS, ADTS_PROFILE_BITS,
};

pub(super) fn fits(fields: &AacValues) -> bool {
  let common = AudioSpecificConfigurationValues {
    audio_object_type: fields.audio_object_type,
    sampling_frequency_index: fields.sampling_frequency_index,
    sampling_frequency: fields.sampling_frequency,
    channel_configuration: fields.channel_configuration,
  };
  form::fits(&common)
    && fields.core_audio_object_type.is_none_or(form::valid_object)
    && fields.extension_audio_object_type.is_none_or(form::valid_object)
    && fits_width(fields.extension_channel_configuration, CHANNEL_BITS)
    && fits_width(fields.extension_sampling_frequency_index, INDEX_BITS)
    && fits_width(fields.extension_sampling_frequency, FREQUENCY_BITS)
    && fits_width(fields.core_coder_delay, DELAY_BITS)
    && fits_width(fields.extension_identifier, IDENTIFIER_BITS)
    && fits_width(fields.mpeg_version, 1)
    && fits_width(fields.layer, ADTS_LAYER_BITS)
    && fits_width(fields.profile_object_type, ADTS_PROFILE_BITS)
    && fits_width(fields.frame_length, ADTS_LENGTH_BITS)
    && fits_width(fields.buffer_fullness, ADTS_FULLNESS_BITS)
    && fits_width(fields.raw_data_blocks_minus_one, ADTS_BLOCKS_BITS)
}
