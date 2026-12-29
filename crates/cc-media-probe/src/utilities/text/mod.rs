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
//! Text decoding (plan D22, Phase 3, task 12): the in-house decoders of UTF-8, UTF-16, UTF-32, ISO 8859-1,
//! Windows-1252 and Mac OS Roman, the byte-order mark that a format looks for where its rules allow one, the guess for
//! a text that declares no encoding, and what a format reports of a text that it guessed or could not decode, as G3.4
//! decided on 2026-11-30: a text that its encoding, declared or chosen, cannot decode has no value, never a guess,
//! and its bytes are kept.
//!
//! The decoders, their tables and the byte-order marks are compiled with the `serde` feature too, where the strict
//! reader checks that an undecoded text read back does not decode, as the review of plan Phase 3, task 12, asked; the
//! rest is compiled in repository builds and fuzzing, whose callers are the toy format's walker and the values' fuzzing
//! entry point until a format of the published build decodes text. The byte-order marks of UTF-8 and UTF-16 and the
//! width of a UTF-16 code unit are compiled in every build, since detection's text rules read them from plan Phase 3,
//! task 18.

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod byte_order_mark;
mod constants;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod decoder;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod decoding;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod finding;
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
mod tables;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod undeclared;

#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use byte_order_mark::byte_order_mark;
pub(crate) use constants::{
  NOT_DECODED_CODE, UTF8_BYTE_ORDER_MARK, UTF16_BIG_ENDIAN_BYTE_ORDER_MARK, UTF16_LITTLE_ENDIAN_BYTE_ORDER_MARK,
  UTF16_UNIT_LENGTH,
};
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) use decoder::decodes;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use decoding::{Decoding, decode_text};
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use finding::TextFinding;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use undeclared::decode_undeclared;

#[cfg(test)]
mod tests;
