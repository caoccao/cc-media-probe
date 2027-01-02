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
/// The rule of a String Element (section 7.4), as the warning of a value that breaks it says it.
pub(super) const PRINTABLE_RULE: &str = "the text must hold printable ASCII alone";
/// The rule of a UTF-8 Element (section 7.5).
pub(crate) const DECODED_RULE: &str = "the stored text is not valid UTF-8";
/// The rule of the length of an integer (sections 7.1 and 7.2).
pub(super) const INTEGER_LENGTH_RULE: &str = "an integer must have at most 8 bytes";
/// The rule of the length of a Float Element (section 7.3).
pub(super) const FLOAT_LENGTH_RULE: &str = "a floating-point number must have 0, 4 or 8 bytes";
/// The rule of the length of a Date Element (section 7.6).
pub(super) const DATE_LENGTH_RULE: &str = "a date must have 0 or 8 bytes";
/// The rule of an element whose `length` is not 0 (section 11.1.6.7).
pub(super) const NOT_EMPTY_RULE: &str = "the value must not be empty";
/// The rule of an element with another `length` (section 11.1.6.7).
pub(super) const LENGTH_RULE: &str = "the data must have the length that the specification gives the element";
/// The rule of an element whose `range` leaves out 0 alone (section 11.1.6.6).
pub(super) const NOT_ZERO_RULE: &str = "the value must not be 0";
/// The rule of a `TrackNumber`, which a block states in at most 8 octets (RFC 9559, section 10).
pub(super) const NAME_RULE: &str = "the value must be below 2^56 for a block to name it";
/// The rule of a floating-point number whose `range` is above 0 (section 11.1.6.6).
pub(super) const POSITIVE_RULE: &str = "the value must be a finite number above 0";
/// The rule of a `SegmentUUID` and of each element that names one (RFC 9559, section 5.1.2.1).
pub(super) const BIT_RULE: &str = "at least one bit must be set";
/// The rule of an element with another `range`, or with a list of values that nothing extends (sections 11.1.6.6 and
/// 11.1.11).
pub(super) const RANGE_RULE: &str = "the value must be one that the specification allows the element";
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
