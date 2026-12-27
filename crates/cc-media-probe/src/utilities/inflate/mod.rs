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

//! Inflating zlib streams (RFC 1950) of DEFLATE data (RFC 1951) with the approved inflater of the `zlib` feature,
//! `miniz_oxide` (D5; `docs/design/dependency-dossier.md` section 1.1), under the probe's budget (plan section 7.5):
//! the decompressor's state and a window of the size that the stream's header states are buffers that the caller
//! requires, charged to the working memory before they are reserved, and every byte of output is counted against the
//! decompressed output, which an inflate never passes by a byte. The output streams through the window, which the
//! caller reads as it comes and copies what it keeps, as the maintainer chose at plan Phase 3, task 14, on
//! 2026-12-01, rather than the whole output in one buffer. Compiled with the `zlib` feature in repository builds and
//! fuzzing, whose caller is the toy walker until a format of the published build inflates.

mod constants;
mod inflater;

pub(crate) use constants::HEADER_LENGTH as ZLIB_HEADER_LENGTH;
pub(crate) use inflater::{Inflater, Inflation};
