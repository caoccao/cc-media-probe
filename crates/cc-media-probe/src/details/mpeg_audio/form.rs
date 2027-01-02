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

//! The values that each field of an MPEG audio frame header or layer configuration can have by itself (ISO/IEC 11172-3
//! description section 2), which is all that the reader of the form asks of it (JSON guide section 8.3).

use super::MpegAudioValues;
use crate::details::audio_specific_configuration::{AudioSpecificConfigurationValues, form};
use crate::details::widths::fits_width;
use crate::utilities::mpeg_audio::constants::{LAYER_BITS, MODE_BITS, RATE_BITS, SAMPLE_RATE_BITS, VERSION_BITS};

/// The fields of the layer configuration, which any MPEG-4 audio configuration has.
pub(super) fn configuration(values: &MpegAudioValues) -> AudioSpecificConfigurationValues {
  AudioSpecificConfigurationValues {
    audio_object_type: values.audio_object_type,
    sampling_frequency_index: values.sampling_frequency_index,
    sampling_frequency: values.sampling_frequency,
    channel_configuration: values.channel_configuration,
  }
}

pub(super) fn fits(values: &MpegAudioValues) -> bool {
  form::fits(&configuration(values))
    && fits_width(values.version, VERSION_BITS)
    && fits_width(values.layer, LAYER_BITS)
    && fits_width(values.bit_rate_index, RATE_BITS)
    && fits_width(values.sampling_rate_index, SAMPLE_RATE_BITS)
    && fits_width(values.channel_mode, MODE_BITS)
    && fits_width(values.mode_extension, MODE_BITS)
    && fits_width(values.emphasis, MODE_BITS)
}
