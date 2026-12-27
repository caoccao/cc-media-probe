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

//! WAVEFORMATEX and WAVEFORMATEXTENSIBLE (Members), QuickTime Sound sample descriptions and ISO/IEC 23003-5
//! section 5.1. The assembler calls the parser with one bounded record.

pub(crate) mod constants;
mod details;
mod map;
mod parser;
mod quicktime;
mod wave;
pub(crate) use parser::Format;
pub(crate) use parser::PcmHeader;
