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

//! Opus version and channel mapping boundaries.

/// RFC 7845 section 5.1, the first incompatible major version.
pub(crate) const FIRST_INCOMPATIBLE: u8 = 16;
/// RFC 8486 section 3.2, the family with a demixing matrix.
pub(crate) const MATRIX: u8 = 3;
/// RFC 7845 section 5.1.1.3 and RFC 8486 section 5.1, the defined family with no speaker assignment.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const UNASSIGNED: u8 = 255;
