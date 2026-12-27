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

//! The VP8 codec header (RFC 6386 section 9.1; VP Codec ISO Media File Format Binding v1.0): its key frame's
//! uncompressed data chunk, which the VP family's header reads beside a `vpcC` box, and the frame's normalized fields.

mod constants;
mod frame;
mod map;
mod parser;
#[cfg(test)]
mod tests;

pub(crate) use frame::Vp8Frame;
pub(crate) use parser::{frame_tag, size_codes, start_code};
