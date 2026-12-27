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
//! The encodings of text and the text that a probe could not decode (`api.md` sections 4.3, 6.7 and 11.3; plan
//! D22): the option of the legacy text encoding, a subtitle stream's encoding and the typed details of every format
//! use them, so they live here rather than in one of their users (R29).

mod constants;
mod text_encoding;
mod undecoded_text;

pub use text_encoding::{EncodingName, TextEncoding};
pub use undecoded_text::UndecodedText;
