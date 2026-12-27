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

//! The targets' names, the layout of their input encodings and the outcomes that their entry points name
//! (`docs/design/test-kit.md` sections 6.1, 6.2 and 6.3), by group: the video codecs', those of the subtitle codecs and
//! of attached pictures, and all others.

mod subtitle;
mod targets;
mod video;

pub(crate) use subtitle::*;
pub use targets::MAXIMUM_INPUT_LENGTH;
pub(crate) use targets::*;
pub(crate) use video::*;
