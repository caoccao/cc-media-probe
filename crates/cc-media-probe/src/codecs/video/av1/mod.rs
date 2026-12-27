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

//! AV1 (plan Phase 4, task 6, part 6b): the reader of the low-overhead OBUs of a temporal unit, in a packet or a stream
//! of them, to its first sequence header, and of the AV1 codec configuration record with the sequence header of its
//! `configOBUs` (AV1 Bitstream & Decoding Process Specification, version 1.0.0 with Errata 1; AV1 Codec ISO Media File
//! Format Binding v1.3.0); the normalized fields of both, their details and the `av01` codecs string.

mod configuration;
mod constants;
mod details;
mod map;
mod parser;
mod sequence;
mod stated;
mod string;
#[cfg(test)]
mod tests;
mod unit;
mod walk;

pub(crate) use parser::{Av1Header, Format};
pub(crate) use string::codec_string;
