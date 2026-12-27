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

//! The ID3v2 skip's target (`docs/design/test-kit.md` sections 6.2 and 6.3): its entry point, which skips a leading
//! ID3v2 tag at the start of the input's bytes in memory with the skip of `utilities`, and asks where the input ended
//! where nothing follows the tag. Until detection skips a tag in plan Phase 3, task 18, it is the skip's caller in
//! repository builds and fuzzing, as the maintainer chose at task 15 on 2026-12-01.
//!
//! What the skip gives is checked against a model of the tag's header, written apart from it to the same
//! specifications (`id3-v2-2`, `id3-v2-3` and `id3-v2-4-structure` section 3.1): the model holds a rule for each byte
//! of the pattern and weighs each byte of the size by its place, where the skip compares the identifier whole and
//! shifts the size in. A tag's end, its version, whether the input cut it short or the bytes that the check of the
//! header read, on which the two disagree, is a `mismatch`, as the readers' target's are, and so is a read that stops
//! as bytes in memory under the default limits never make one stop.

mod constants;
mod entry;
mod model;

pub use entry::id3v2_skip;

#[cfg(test)]
mod tests;
