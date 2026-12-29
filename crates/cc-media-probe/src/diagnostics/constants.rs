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

//! The serialized names of `Severity` (`json-output.md` section 6.1), and how a message is put together.

/// The serialized name of `Severity::Error`.
pub const ERROR_NAME: &str = "error";
/// The serialized name of `Severity::Warning`.
pub const WARNING_NAME: &str = "warning";
/// The serialized name of `Severity::Information`.
pub const INFORMATION_NAME: &str = "information";

/// What parts the subject of a message from the rest of it.
pub(super) const BEHIND_SUBJECT: &str = ": ";
