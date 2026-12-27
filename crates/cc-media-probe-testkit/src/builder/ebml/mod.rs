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

//! The builder of EBML elements, for Matroska and WebM (RFC 8794; plan Phase 5): a tree of elements, whose sizes and
//! checksums `build()` computes, with an override for each that writes a wrong or an unusual one.

mod checksum;
mod constants;
mod element;

pub use checksum::crc32;
pub use element::EbmlElement;
