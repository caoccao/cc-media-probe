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

//! The tests of the toy walker (`docs/design/toy-format.md` section 2.4), on files that the test kit's `ToyFile`
//! builds: the walks, the walker's memory, the texts of its reasons among it, and, with the `zlib` feature, its
//! compressed declarations. What they share is `support`, which
//! the tests of the walker's modules read too.

#[cfg(feature = "zlib")]
mod compressed;
mod memory;
mod support;
mod walks;

pub(super) use support::{
  damaged, expected, file, findings, firsts, reasons, streams, titles, truncated, walked, walked_under,
};
