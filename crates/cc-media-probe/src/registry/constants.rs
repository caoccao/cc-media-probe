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

//! The values that the codec registry's spelling of a code and its reading of a `SubFormat` GUID use (R33).

use std::ops::RangeInclusive;

/// The null octet, which ends the value of an EBML string element: "any Null octet itself and any following data
/// within that Element SHOULD be ignored" (RFC 8794 section 13).
pub(crate) const NULL_OCTET: u8 = 0;

/// The printable ASCII characters, the only ones of a string element (RFC 8794 section 7.4), from the space to the
/// tilde.
pub(crate) const PRINTABLE: RangeInclusive<u8> = 0x20..=0x7e;

/// The bytes that the longest `CodecID` of the Matroska table can have.
pub(crate) const LONGEST_MATROSKA_CODE: usize = 32;

/// The bytes of a GUID as stored.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const GUID_BYTES: usize = 16;

/// The bytes of a GUID as stored that follow the first field, `Data1`, in the template of `rfc2361` section 4,
/// `{XXXXXXXX-0000-0010-8000-00AA00389B71}`: `Data2` and `Data3`, little-endian, then the eight bytes of `Data4`.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const TEMPLATE_TAIL: [u8; 12] = [0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71];
