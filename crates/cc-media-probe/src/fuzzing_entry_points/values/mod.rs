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

//! The values' target (`docs/design/test-kit.md` sections 6.2 and 6.3): its entry point, which runs one of the
//! conversions of plan Phase 3, task 10, over the input's bytes and checks what it gives against the rules that the
//! conversion follows, written apart from it: languages of each code system, declared media types, times in ticks and
//! the arithmetic of exact fractions, instants from each epoch, channel masks, ITU-T H.273 code points, GUIDs,
//! four-character codes, since plan Phase 3, task 12, the decoding of text, and since plan Phase 4, task 2, a codec
//! code's reading by the codec registry, whose caller it is too. Until a format of the published
//! build uses them, it is the caller of every conversion in repository builds and fuzzing, as the maintainer chose on
//! 2026-11-30.

mod channels;
mod checked;
mod codec_codes;
mod colors;
mod constants;
mod entry;
mod fractions;
mod identifiers;
mod languages;
mod media_types;
mod routes;
mod tag_model;
mod texts;
mod times;

pub(crate) use constants::VALUE_REPRESENTATIONS;
pub use entry::values;
pub(crate) use routes::{fixed_length, holds_value, takes_parameters};

#[cfg(test)]
mod tests;
