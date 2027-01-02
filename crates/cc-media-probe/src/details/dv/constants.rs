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

//! The widths and values of a DV frame's header block and auxiliary packs (`iec-61834-2.md` sections 3 to 7; SMPTE ST
//! 314 tables 6, 13, 14 and 16) that the details' rules and the reader check.

/// The bits of each application identifier, `APT`, `AP1`, `AP2` and `AP3`.
pub(crate) const APPLICATION_BITS: u32 = 3;
/// The `APT` of consumer DV (SMPTE ST 314 annex A, table A.1).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const CONSUMER: u8 = 0;
/// The `APT` of the SMPTE formats, from a digital VCR (SMPTE ST 314 section 4.3.2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SMPTE: u8 = 1;
/// The bits of a video or an audio source pack's `STYPE`.
pub(crate) const SIGNAL_TYPE_BITS: u32 = 5;
/// The video `STYPE` of 4:1:1 compression, the 25 Mb/s format (SMPTE ST 314 table 13).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FOUR_ONE_ONE: u8 = 0b00000;
/// The video `STYPE` of 4:2:2 compression, the 50 Mb/s format (SMPTE ST 314 table 13).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FOUR_TWO_TWO: u8 = 0b00100;
/// The bits of `DISP`, of the audio mode's channels (`CHN` or the consumer channel mode), of `SMP` and of `QU`.
pub(crate) const THREE_BITS: u32 = 3;
/// The bits of `AF SIZE`.
pub(crate) const FRAME_SIZE_BITS: u32 = 6;
/// The bits of `AUDIO MODE`.
pub(crate) const AUDIO_MODE_BITS: u32 = 4;
