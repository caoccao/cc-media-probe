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

//! The skip over a leading ID3v2 tag: the header of each version by its pattern, the bytes that can begin one, the
//! reads of a header, which stop at the byte that decides, the skip over every internal source, with the tags that
//! plan Phase 3 names, one larger than the remaining input and one larger than the read limit, and where the input
//! ended past a tag (`id3-v2-2`, `id3-v2-3` and `id3-v2-4-structure` section 3.1).

mod endings;
mod header;
mod reads;
mod skips;
mod support;
