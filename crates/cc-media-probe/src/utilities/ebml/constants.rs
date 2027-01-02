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

//! The values of RFC 8794 that bound an element's header and its text, and the numbers of a block's header.

use std::ops::RangeInclusive;

/// The longest Element ID, in bytes: "The `EBMLMaxIDLength` of the EBML Header MUST be 4" (RFC 9559, section 4.3), and
/// that of an element of the EBML header (RFC 8794, section 8.1).
pub(crate) const LONGEST_ELEMENT_IDENTIFIER: usize = 4;
/// The longest Element Data Size, in bytes: "The `EBMLMaxSizeLength` of the EBML Header MUST be between 1 and 8,
/// inclusive" (RFC 9559, section 4.3), and the longest variable-size integer (RFC 8794, section 4).
pub(crate) const LONGEST_ELEMENT_SIZE: usize = 8;
/// The null octet that may end an EBML string (RFC 8794, section 7.4).
pub(crate) const NULL_OCTET: u8 = 0;
/// The numbers by which a block can name its track: not 0, which no track has (RFC 9559, section 5.1.4.1.1), and "coded
/// using up to 8 octets" as a variable-size integer (section 10), each of which holds 7 bits (RFC 8794, section 4.3).
pub(crate) const BLOCK_TRACK_NUMBERS: RangeInclusive<u64> = 1..=(1 << 56) - 1;
