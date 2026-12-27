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

//! ISO/IEC 14496-3 description section 2. The outer object type selects the details
//! even when the object-specific syntax is outside the parser's scope.

use super::AacHeader;
use crate::codecs::reading::BuildDetails;
use crate::details::{
  AacDetails, AudioSpecificConfigurationDetails, CodecDetails, MpegAudioDetails,
  audio_specific_configuration::AudioSpecificConfigurationValues, mpeg_audio::MpegAudioValues,
};
use crate::input::Budget;
use crate::{Codec, Limit};

impl BuildDetails for AacHeader {
  fn details(&self, _: &[u8], _: &mut Budget, _: usize) -> Result<CodecDetails, Limit> {
    let values = self.values;
    let common = AudioSpecificConfigurationValues {
      audio_object_type: values.audio_object_type,
      sampling_frequency_index: values.sampling_frequency_index,
      sampling_frequency: values.sampling_frequency,
      channel_configuration: values.channel_configuration,
    };
    Ok(match self.identity() {
      Codec::MpegAudio => CodecDetails::MpegAudio(MpegAudioDetails::new(
        MpegAudioValues {
          audio_object_type: common.audio_object_type,
          sampling_frequency_index: common.sampling_frequency_index,
          sampling_frequency: common.sampling_frequency,
          channel_configuration: common.channel_configuration,
          ..MpegAudioValues::default()
        },
        Vec::new(),
      )),
      Codec::Unknown => {
        CodecDetails::AudioSpecificConfiguration(AudioSpecificConfigurationDetails::new(common, Vec::new()))
      }
      _ => CodecDetails::Aac(AacDetails::new(values, Vec::new())),
    })
  }
}
