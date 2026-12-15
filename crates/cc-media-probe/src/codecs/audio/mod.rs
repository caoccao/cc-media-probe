/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The audio codecs' header parsers (plan section 7.2), one directory each.

pub(crate) mod aac;
pub(crate) mod ac3;
pub(crate) mod ac4;
pub(crate) mod alac;
mod bits;
mod constants;
pub(crate) mod dts;
mod due;
pub(crate) mod flac;
mod immersive;
mod layout;
pub(crate) mod mpeg_audio;
pub(crate) mod opus;
pub(crate) mod pcm;
pub(crate) mod record;
mod span;
#[cfg(test)]
mod tests;
pub(crate) mod truehd;
pub(crate) mod vorbis;
#[cfg(test)]
mod writer;
