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

//! ISO/IEC 14496-3 description sections 2 to 4, Amd 1:2009 table 1.15 and the replacement
//! table 80 of the 2001 corrigendum.

/// Replacement table 80, core coder delay.
pub(crate) const DELAY_BITS: u32 = 14;
/// ISO/IEC 14496-3 Amd 1:2009 table 1.15, extension signaling.
pub(crate) const IDENTIFIER_BITS: u32 = 11;
/// ISO/IEC 14496-3 Amd 1:2009 table 1.15, the PS identifier and its presence bit.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STEREO_MARKER_BITS: u32 = IDENTIFIER_BITS + 1;
/// ISO/IEC 14496-3 Amd 1:2009 table 1.15, extension signaling.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SYNCHRONIZATION_EXTENSION: u16 = 0x2b7;
/// ISO/IEC 14496-3 Amd 1:2009 table 1.15, extension signaling.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STEREO_EXTENSION: u16 = 0x548;
/// ISO/IEC 14496-3 Amd 1:2009 table 1.15, extension signaling.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const BSAC: u8 = 22;
/// Channel configuration code 7 describes eight channels (description section 4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CHANNELS: [u8; 7] = [1, 2, 3, 4, 5, 6, 8];
/// Description section 3, hertz in order of sampling frequency index.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FREQUENCIES: [u32; 13] = [
  96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350,
];
