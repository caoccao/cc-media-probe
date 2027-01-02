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

//! What detection and Matroska's walker share of EBML (RFC 8794), the format under Matroska and WebM: the form of its
//! variable-size integers and the values that bound them. The library's detection reads an EBML header over the bytes
//! that it holds, a byte at a time, and the walker whole headers, so each has a reader of its own over these.

mod constants;
mod integer;

pub(crate) use constants::{BLOCK_TRACK_NUMBERS, LONGEST_ELEMENT_IDENTIFIER, LONGEST_ELEMENT_SIZE, NULL_OCTET};
pub(crate) use integer::{integer_length, value_bits};
