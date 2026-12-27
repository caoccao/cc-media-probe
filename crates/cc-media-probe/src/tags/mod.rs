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

//! The tag families that several formats read (plan section 7.2): `vorbis_comment/`, the comment structure of the
//! Vorbis specification that FLAC's Vorbis comment metadata block holds too (RFC 9639 section 8.6). Plan Phase 4,
//! task 1, added the reading of its fields for FLAC's channel mask; the tags themselves come with the phase that
//! reports them. It is compiled where its callers are, in repository builds and fuzzing, until a format of the
//! published build reads a codec header.

mod vorbis_comment;

pub(crate) use vorbis_comment::comment_fields;
