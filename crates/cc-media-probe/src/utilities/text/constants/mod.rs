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

//! The constants of text decoding (plan D22 and G3.4), by group: the widths that the decoders read by, which the strict
//! reader's check of an undecoded text needs too, as it does the byte-order marks, and the codes of the findings, which
//! only the formats that decode text use. The marks of UTF-8 and UTF-16 and the width of a UTF-16 code unit are
//! compiled in every build, since detection's text rules read them (plan Phase 3, task 18).

#[cfg(any(fuzzing, cc_media_probe_repository))]
mod findings;
mod marks;
mod units;

#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use findings::{ENCODING_ASSUMED_CODE, ENCODING_UNSUPPORTED_CODE, NOT_DECODED_CODE, UTF8};
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use marks::BYTE_ORDER_MARKS;
pub(crate) use marks::{UTF8_BYTE_ORDER_MARK, UTF16_BIG_ENDIAN_BYTE_ORDER_MARK, UTF16_LITTLE_ENDIAN_BYTE_ORDER_MARK};
pub(crate) use units::UTF16_UNIT_LENGTH;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use units::{UPPER_HALF_LENGTH, UPPER_HALF_START, UTF32_UNIT_LENGTH};
