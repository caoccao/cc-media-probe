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
//! Natural numbers of any width, for the parts of exact values (`json-output.md` section 8): the strict reader checks
//! with them that an exact value read back is reduced, and the exact fractions of plan Phase 3, task 10, compute with
//! them in repository builds and fuzzing, as the maintainer chose at that task's review, with their limbs charged to
//! the probe's budget.

#[cfg(any(fuzzing, cc_media_probe_repository))]
mod arithmetic;
mod constants;
#[cfg(any(fuzzing, cc_media_probe_repository))]
mod decimal;
mod digits;
mod number;
mod reduction;

#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use constants::EXACT_DIGITS_BOUND_BITS;
#[cfg(any(fuzzing, cc_media_probe_repository))]
pub(crate) use number::LimbSource;
pub(crate) use number::Natural;
#[cfg(any(feature = "serde", test))]
pub(crate) use number::Uncounted;

#[cfg(test)]
mod tests;
