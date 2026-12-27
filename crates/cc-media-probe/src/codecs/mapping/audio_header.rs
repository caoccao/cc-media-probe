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

//! `AudioHeader`, the normalized audio fields that a codec header states (field guide sections 3.2 and 3.5): each
//! absent where the header does not state it or where a rule withheld it, and with the provenance given by the codec mapping.

use crate::Rational;
use crate::model::{ChannelLayout, ImmersiveAudio};

/// The normalized audio fields that a codec header states, with the provenance of the codec or its container.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AudioHeader {
  /// The codec established by an MPEG audio header, including the resolution of object type 0x40.
  pub(crate) codec: Option<crate::Codec>,
  /// The coded profile and, where specified, its name.
  pub(crate) profile: Option<crate::model::Profile>,
  /// Output rate of an explicit extension, separate from the core rate.
  pub(crate) output_sample_rate: Option<Rational>,
  /// The sample rate, in hertz.
  pub(crate) sample_rate: Option<Rational>,
  /// The number of channels that the decoder outputs.
  pub(crate) channel_count: Option<u64>,
  /// The position of each of those channels.
  pub(crate) channel_layout: Option<ChannelLayout>,
  /// The immersive signaling that the header states, such as a TrueHD 16-channel presentation's objects.
  pub(crate) immersive: Option<ImmersiveAudio>,
  /// The bits per sample.
  pub(crate) bit_depth: Option<u64>,
  /// The declared encoding, sign and byte order of PCM samples.
  pub(crate) sample_format: Option<crate::model::SampleFormat>,
  /// The signaled leading discard in samples per channel.
  pub(crate) encoder_delay: Option<u64>,
  /// The declared whole-stream average, in bits per second.
  pub(crate) bit_rate: Option<u64>,
  /// The samples per channel of the whole stream, where the header states it exactly.
  pub(crate) sample_count: Option<u64>,
}
