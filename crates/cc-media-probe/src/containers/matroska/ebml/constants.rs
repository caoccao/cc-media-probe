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

//! The values of RFC 8794 that the reading of an element needs.

use std::ops::RangeInclusive;

use crate::containers::matroska::schema::constants::{EBML_HEADER, SEGMENT};
use crate::utilities::ebml::{LONGEST_ELEMENT_IDENTIFIER, LONGEST_ELEMENT_SIZE};

/// The longest header of an element: its ID and its size.
pub(crate) const LONGEST_HEADER: usize = LONGEST_ELEMENT_IDENTIFIER + LONGEST_ELEMENT_SIZE;
/// The longest integer (sections 7.1 and 7.2), and the length of a date (section 7.6) and of a floating-point number of
/// double precision (section 7.3).
pub(crate) const LONGEST_NUMBER: usize = 8;
/// The length of a floating-point number of single precision (section 7.3).
pub(crate) const SINGLE_PRECISION_LENGTH: usize = 4;
/// The characters of a String Element, "printable ASCII characters \[RFC0020\] in the range of 0x20 to 0x7E" (section
/// 7.4).
pub(crate) const PRINTABLE: RangeInclusive<u8> = 0x20..=0x7E;
/// The length of a `SegmentUUID` and of each element that names one (RFC 9559, section 5.1.2.1).
pub(crate) const SEGMENT_IDENTIFIER_LENGTH: usize = 16;
/// The Element ID of `DocTypeVersion` (section 11.2.7).
pub(crate) const DOCUMENT_TYPE_VERSION: u32 = 0x4287;
/// The Element ID of `DocTypeReadVersion` (section 11.2.8).
pub(crate) const DOCUMENT_TYPE_READ_VERSION: u32 = 0x4285;
/// The Element ID of `DocTypeExtensionName` (section 11.2.10).
pub(crate) const DOCUMENT_TYPE_EXTENSION_NAME: u32 = 0x4283;
/// The Element ID of `EBMLMaxSizeLength` (section 11.2.5).
pub(crate) const MAXIMUM_SIZE_LENGTH: u32 = 0x42F3;
/// The Element ID of `CRC-32` (section 11.3.1).
pub(crate) const CHECKSUM: u32 = 0xBF;
/// The length of a `CRC-32` (section 11.3.1).
pub(crate) const CHECKSUM_LENGTH: usize = 4;
/// The Element ID of `Void` (section 11.3.2).
pub(crate) const VOID: u32 = 0xEC;
/// The Element IDs that can stand at the root of a document: its header, its Root Element and padding (sections 8, 11.1
/// and 11.3.2; RFC 9559, section 5.1).
pub(super) const ROOT_ELEMENTS: [u32; 3] = [EBML_HEADER, SEGMENT, VOID];
