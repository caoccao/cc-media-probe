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

//! The typed details of the toy format of repository builds and fuzzing (`docs/design/toy-format.md` section 5; plan
//! section 7.2): `ToyDetails`, and `ToyUndecodedTitle`, each title whose bytes are not UTF-8 with the offset of its
//! element, as the maintainer chose at the review of plan Phase 3, task 12. No published build has them.

#[cfg(feature = "serde")]
mod constants;
mod toy_details;
mod undecoded_title;

pub use toy_details::ToyDetails;
pub use undecoded_title::ToyUndecodedTitle;
