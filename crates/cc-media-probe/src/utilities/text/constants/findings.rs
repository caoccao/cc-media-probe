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

//! The codes of the diagnostics that every format gives for a text that it guessed or could not decode, and UTF-8,
//! the encoding that a guess tries first (G3.4; plan Phase 3, task 12).

#[cfg(any(fuzzing, cc_media_probe_repository))]
use crate::model::TextEncoding;

/// The code of the diagnostic of a text that declares no encoding, decoded with the encoding that the probe assumed:
/// UTF-8 where the format tries it and the bytes are UTF-8, or else the caller's legacy text encoding (G3.4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const ENCODING_ASSUMED_CODE: &str = "text.encoding_assumed";
/// The code of the diagnostic of a text whose encoding, declared or chosen, no in-house decoder reads, whose bytes
/// the details keep (G3.4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub const ENCODING_UNSUPPORTED_CODE: &str = "text.encoding_unsupported";
/// The code of the diagnostic of a text whose bytes do not decode in its encoding, declared or chosen, whose bytes
/// the details keep (G3.4).
pub const NOT_DECODED_CODE: &str = "text.not_decoded";

/// UTF-8, the encoding that a guess tries first where its format allows it (G3.4).
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub static UTF8: TextEncoding = TextEncoding::Utf8;
