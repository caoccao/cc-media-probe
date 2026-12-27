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

//! The OBU syntax of AV1 that detection and the codec header share (AV1 Bitstream & Decoding Process Specification,
//! sections 4.10.5, 5.3 and 6.2.2): the types of the OBU header, the widths of its fields, and `leb128()`, read a byte
//! at a time.

pub(crate) mod constants;
mod size;

pub(crate) use size::{SizeStep, size_step};
