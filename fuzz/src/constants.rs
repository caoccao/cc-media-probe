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

//! The messages of the check.

/// The message of an input that ran in a build other than a fuzz build.
pub const NOT_A_FUZZ_BUILD: &str = "a fuzz build has cfg(fuzzing) and no repository marker";
/// The message of an input on which a target's code and its model disagreed.
pub const MISMATCH_FOUND: &str = "the target's code and its model disagree";
