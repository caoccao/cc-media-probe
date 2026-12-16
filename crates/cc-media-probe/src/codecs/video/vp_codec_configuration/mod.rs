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

//! The VP codec configuration box `vpcC` that the ISO sample entries `vp08` and `vp09` hold (VP Codec ISO Media File
//! Format Binding v1.0): its reader, the rules of its values for each codec and profile, its normalized fields and its
//! codecs string, which VP8 and VP9 share (R29).

mod constants;
mod map;
mod reader;
mod rules;
mod string;
#[cfg(test)]
mod tests;

pub(crate) use constants::{EIGHT_BITS, FIRST_HIGH_DEPTH_PROFILE};
pub(crate) use map::normalized;
pub(crate) use reader::VpConfiguration;
pub(crate) use rules::VpCodec;
pub(crate) use string::codec_string;
