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

//! The values that each field of an Apple Lossless magic cookie can have by itself (Apple Lossless Magic Cookie
//! Description, Compatibility), which is all that the reader of the form asks of it (JSON guide section 8.2).

use super::AlacValues;
use super::constants::MAXIMUM_FLAGS;

/// Whether the flags of the compatibility wrapper fit their 24 bits.
pub(super) fn fits(values: &AlacValues) -> bool {
  values.wrapper_flags.is_none_or(|flags| flags <= MAXIMUM_FLAGS)
}
