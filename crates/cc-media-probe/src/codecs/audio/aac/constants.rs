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

//! ISO/IEC 14496-3 description sections 2 to 4, ISO/IEC 13818-7 description section 2 and
//! RFC 6416 sections 7.4.1.5 to 7.4.1.7.

use crate::codecs::CodecFinding;
use crate::details::audio_specific_configuration::constants::{
  LONG_TERM_PREDICTION, LOW_COMPLEXITY, MAIN, REPLICATION, SCALABLE_SAMPLE_RATE, STEREO,
};
use crate::model::Speaker::{
  self, BackCenter, BackLeft, BackRight, FrontCenter, FrontLeft, FrontRight, LowFrequency, SideLeft, SideRight,
};

/// ISO/IEC 13818-7 description section 2. The first two bits of `frame_length` end byte four.
pub(super) const LENGTH_HEAD_BITS: u32 = 2;
/// ISO/IEC 13818-7 description section 2. The last three bits of `frame_length` start byte six.
pub(super) const LENGTH_TAIL_BITS: u32 = 3;
/// Fixed size for both representations including protected position words (plan section 7.4).
pub(super) const CHARGE: usize = 160;
/// MPEG-4 Audio, Audio Object Types, and the 14496-3 description section 2.
pub(super) const PROFILES: &[(u8, &str)] = &[
  (MAIN, "AAC Main"),
  (LOW_COMPLEXITY, "AAC LC"),
  (SCALABLE_SAMPLE_RATE, "AAC SSR"),
  (LONG_TERM_PREDICTION, "AAC LTP"),
  (REPLICATION, "SBR"),
  (STEREO, "PS"),
];
/// MPEG-4 Audio, Channel Configurations, in the order of the stored components.
pub(super) const ORDERS: &[&[Speaker]] = &[
  &[FrontCenter],
  &[FrontLeft, FrontRight],
  &[FrontCenter, FrontLeft, FrontRight],
  &[FrontCenter, FrontLeft, FrontRight, BackCenter],
  &[FrontCenter, FrontLeft, FrontRight, BackLeft, BackRight],
  &[FrontCenter, FrontLeft, FrontRight, BackLeft, BackRight, LowFrequency],
  &[
    FrontCenter,
    FrontLeft,
    FrontRight,
    SideLeft,
    SideRight,
    BackLeft,
    BackRight,
    LowFrequency,
  ],
];
/// RFC 6416 section 7.4.1.7, output configuration of parametric stereo.
pub(super) const STEREO_OUTPUT: u8 = 2;
pub(super) const LAYER: CodecFinding = CodecFinding::Warning("aac.layer", "the ADTS layer must be zero");
pub(super) const PROFILE: CodecFinding =
  CodecFinding::Warning("aac.profile_object_type", "the MPEG-2 AAC profile is reserved");
pub(super) const RATE: CodecFinding = CodecFinding::Warning(
  "aac.sampling_frequency_index",
  "the sampling frequency index is reserved or forbidden",
);
pub(super) const EXTENSION_INDEX: CodecFinding = CodecFinding::Warning(
  "aac.extension_sampling_frequency_index",
  "the extension sampling frequency index is reserved",
);
pub(super) const EXTENSION_FREQUENCY: CodecFinding = CodecFinding::Warning(
  "aac.extension_sampling_frequency",
  "the explicit extension sampling frequency must be positive",
);
pub(super) const CHANNELS: CodecFinding = CodecFinding::Warning(
  "aac.channel_configuration",
  "the channel configuration has no supported mapping",
);
pub(super) const STEREO_CONFLICT: CodecFinding = CodecFinding::Warning(
  "aac.parametric_stereo",
  "parametric stereo requires spectral band replication and a mono core",
);
pub(super) const POSITION: CodecFinding = CodecFinding::Warning(
  "aac.block_position",
  "the raw data block position lies outside the available frame or overlaps a CRC",
);
