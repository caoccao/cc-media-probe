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

//! ISO/IEC 11172-3 description section 5 and 13818-3 description section 2.

/// MPEG-1, Layer I, samples per channel (section 5).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) const LAYER_ONE_SAMPLES: u16 = 384;
/// MPEG-1, Layers II and III, samples per channel (section 5).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) const FULL_SAMPLES: u16 = 1152;
/// MPEG-2 low sampling frequency Layer III, samples per channel (section 2).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(super) const LOW_SAMPLES: u16 = 576;
