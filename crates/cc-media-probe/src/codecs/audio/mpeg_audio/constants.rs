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

//! MPEG audio descriptions of ISO/IEC 11172-3 sections 2 to 5 and 13818-3 section 2. RFC 6381 section 3.3.

use crate::codecs::CodecFinding;

/// Frame header fields in the fixed continuation (plan section 7.4).
pub(super) const CHARGE: usize = 96;
/// ISO/IEC 11172-3 description section 2, dual channel.
pub(super) const DUAL_CHANNEL: u8 = 2;
/// ISO/IEC 11172-3 description section 2, channels in a two-channel mode.
pub(super) const PAIR: u8 = 2;
/// RFC 6381 section 3.3, the prefix of an MPEG-4 audio object type.
pub(super) const MPEG4_AUDIO: &str = "mp4a.40.";
/// MP4 registration authority, Object Types. MPEG-4 audio, MPEG-2 AAC and the two MPEG audio indications.
pub(crate) const CONFIGURATION: u8 = 0x40;
/// MP4 registration authority, Object Types. ISO/IEC 13818-7, 13818-3 and 11172-3.
pub(super) const INDICATIONS: &[(u8, &str)] = &[
  (0x66, "mp4a.66"),
  (0x67, "mp4a.67"),
  (0x68, "mp4a.68"),
  (0x69, "mp4a.69"),
  (0x6B, "mp4a.6B"),
];
pub(super) const VERSION: CodecFinding =
  CodecFinding::Warning("mpeg_audio.version", "the MPEG audio version is reserved");
pub(super) const LAYER: CodecFinding = CodecFinding::Warning("mpeg_audio.layer", "the MPEG audio layer is reserved");
pub(super) const RATE: CodecFinding =
  CodecFinding::Warning("mpeg_audio.sampling_rate_index", "the sampling rate index is reserved");
pub(super) const BIT_RATE: CodecFinding =
  CodecFinding::Warning("mpeg_audio.bit_rate_index", "the bit rate index is forbidden");
pub(super) const MODE: CodecFinding = CodecFinding::Warning(
  "mpeg_audio.channel_mode",
  "the Layer II bit rate and channel mode are incompatible",
);
pub(super) const EMPHASIS: CodecFinding = CodecFinding::Warning("mpeg_audio.emphasis", "the emphasis is reserved");
