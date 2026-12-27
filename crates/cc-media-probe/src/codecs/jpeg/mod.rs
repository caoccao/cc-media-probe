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

//! The JPEG image header (ITU-T T.81, Annex B; ITU-T T.871 section 6.3; OpenDML AVI File Format Extensions 1.02,
//! section 7.0): the walk over an image's markers to its frame header, which Motion JPEG's frames and the attached
//! pictures of `codecs/image/` share (R29). It moved here from `codecs/video/motion_jpeg/` with plan Phase 4, task 10.

mod constants;
mod header;
mod reader;

pub(crate) use constants::COMPONENT_LENGTH;
pub(crate) use header::{Components, Format, JpegHeader};
