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

//! MPEG audio layers I to III. ISO/IEC 11172-3 sections 2 to 5 and 13818-3 section 2 of the project descriptions.

mod constants;
mod details;
mod map;
mod parser;
mod string;
#[cfg(test)]
mod tests;

pub(crate) use constants::CONFIGURATION;
pub(crate) use parser::MpegAudioHeader;
pub(crate) use string::{codec_string, resolve};
