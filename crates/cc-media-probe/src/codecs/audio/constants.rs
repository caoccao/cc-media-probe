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

//! Vorbis I section 4.3.9 and RFC 7845 section 5.1.1.2. The first two layouts also serve ALAC
//! without a channel layout tag (Apple Lossless Magic Cookie Description, introduction).

use crate::model::Speaker::{
  self, BackCenter, BackLeft, BackRight, FrontCenter, FrontLeft, FrontRight, LowFrequency, SideLeft, SideRight,
};

/// Speaker order for one through eight channels. Rear is back (RFC 7845 section 5.1.1.2).
pub(super) const VORBIS_ORDER: &[&[Speaker]] = &[
  &[FrontCenter],
  &[FrontLeft, FrontRight],
  &[FrontLeft, FrontCenter, FrontRight],
  &[FrontLeft, FrontRight, BackLeft, BackRight],
  &[FrontLeft, FrontCenter, FrontRight, BackLeft, BackRight],
  &[FrontLeft, FrontCenter, FrontRight, BackLeft, BackRight, LowFrequency],
  &[
    FrontLeft,
    FrontCenter,
    FrontRight,
    SideLeft,
    SideRight,
    BackCenter,
    LowFrequency,
  ],
  &[
    FrontLeft,
    FrontCenter,
    FrontRight,
    SideLeft,
    SideRight,
    BackLeft,
    BackRight,
    LowFrequency,
  ],
];
/// The channel count must be positive (RFC 7845 section 5.1, Vorbis I section 4.2.2).
pub(super) const CHANNELS: crate::codecs::CodecFinding =
  crate::codecs::CodecFinding::Warning("audio.channel_count_zero", "the channel count must be positive");
/// A sampling rate of zero supplies no clock (field guide section 2).
pub(super) const RATE: crate::codecs::CodecFinding =
  crate::codecs::CodecFinding::Warning("audio.sample_rate_zero", "the audio sample rate must be positive");
