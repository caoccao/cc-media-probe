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

//! The skip over a leading ID3v2 tag (plan Phase 3, task 15; plan section 7.2): the recognition of a tag's header by
//! the pattern of section 3.1 of each version of the specification (`id3-v2-2`, `id3-v2-3` and
//! `id3-v2-4-structure`), and a bounded skip over the tag from its header alone, which reads none of its frames.
//! Reading the tag is plan Phase 11's. Detection reads a leading tag's header where a format allows one from plan
//! Phase 3, task 18, so the header's reader is compiled in every build; the skip, which reads through the input
//! layer, waits for FLAC in plan Phase 9, and until then it is compiled in repository builds and fuzzing alone, its
//! caller the ID3v2 skip's fuzzing entry point, as the maintainer chose at task 15 on 2026-12-01.
//!
//! As the maintainer chose then, every header that the pattern matches is a tag, whatever its major version, whose
//! size bounds it, and the footer of version 4 alone adds its 10 bytes; one tag is skipped, the one at the position
//! given, and the bytes after it belong to the format; and the skip reads the header alone, a caller that finds
//! nothing at the tag's end asking where the input ended. As the maintainer chose at the review of plan revision 115,
//! the header's bytes are read one at a time, and the first that breaks the pattern ends the reads.

mod constants;
mod header;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod skip;

pub(crate) use constants::HEADER_LENGTH as ID3V2_HEADER_LENGTH;
pub(crate) use header::Id3v2Header;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use skip::{Id3v2Ending, LeadingId3v2, id3v2_ending, leading_id3v2};

#[cfg(any(fuzzing, cc_media_probe_repository))]
#[cfg(test)]
mod tests;
