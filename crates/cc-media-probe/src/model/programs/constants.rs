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

//! The serialized names of `MapState` (`json-output.md` section 6.1).

/// The serialized name of `MapState::Complete`.
pub const COMPLETE_NAME: &str = "complete";
/// The serialized name of `MapState::Incomplete`.
pub const INCOMPLETE_NAME: &str = "incomplete";
/// The serialized name of `MapState::NotFound`.
pub const NOT_FOUND_NAME: &str = "not_found";

/// The message of a program whose map was not found beside what only its map gives (`json-output.md` section 7.10).
#[cfg(feature = "serde")]
pub const NOT_FOUND_MESSAGE: &str = "a program whose map was not found holds streams, a clock reference or a duration";
