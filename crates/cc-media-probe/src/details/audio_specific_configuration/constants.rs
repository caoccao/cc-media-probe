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

//! ISO/IEC 14496-3 description sections 2 and 3 and the MPEG-4 Audio object type table.

/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const MAIN: u8 = 1;
/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LOW_COMPLEXITY: u8 = 2;
/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const SCALABLE_SAMPLE_RATE: u8 = 3;
/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LONG_TERM_PREDICTION: u8 = 4;
/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const REPLICATION: u8 = 5;
/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const STEREO: u8 = 29;
/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const OTHER_AAC: [u8; 6] = [6, 17, 19, 20, 23, 39];
/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const FIRST_LAYER: u8 = 32;
/// MPEG-4 Audio, Audio Object Types.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const LAST_LAYER: u8 = 34;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const OBJECT_BITS: u32 = 5;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
pub(crate) const ESCAPE: u8 = 31;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EXTRA_BITS: u32 = 6;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EXTRA_BASE: u8 = 32;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
pub(crate) const MAXIMUM_OBJECT: u8 = 95;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
pub(crate) const INDEX_BITS: u32 = 4;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) const EXPLICIT: u8 = 15;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
pub(crate) const FREQUENCY_BITS: u32 = 24;
/// ISO/IEC 14496-3 description section 2, `AudioSpecificConfig`.
pub(crate) const CHANNEL_BITS: u32 = 4;
