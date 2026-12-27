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

//! What a codec header gives the report beside its details (plan section 7.3, "Normalize"), which every codec's
//! mapping shares and a container's walk takes over: the normalized fields that the header states, with the
//! provenance in the field guide, which the container sets beside its own declarations by the field guide's precedence, and
//! the findings that the header gave (plan Phase 4, task 1), audio's first, video's from task 6 and subtitles' from
//! task 10.

mod audio_header;
mod constants;
mod declared;
mod finding;
mod subtitle_header;
mod video_header;

pub(crate) use audio_header::AudioHeader;
pub(crate) use declared::{Declared, DeclaredField};
pub(crate) use finding::CodecFinding;
pub(crate) use subtitle_header::SubtitleHeader;
pub(crate) use video_header::VideoHeader;
