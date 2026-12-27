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

//! The serialized names of `EntityKind` (`json-output.md` section 6.1).

/// The serialized name of `EntityKind::Stream`.
pub const STREAM_NAME: &str = "stream";
/// The serialized name of `EntityKind::Edition`.
pub const EDITION_NAME: &str = "edition";
/// The serialized name of `EntityKind::Chapter`.
pub const CHAPTER_NAME: &str = "chapter";
/// The serialized name of `EntityKind::Attachment`.
pub const ATTACHMENT_NAME: &str = "attachment";
/// The serialized name of `EntityKind::Program`.
pub const PROGRAM_NAME: &str = "program";

/// The message of a location whose chapter path does not fit its kind: a chapter without one, or another entity of
/// this version with one (`json-output.md` section 5.7).
#[cfg(feature = "serde")]
pub const LOCATION_MESSAGE: &str = "a location's chapter path does not fit its kind";
