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

//! The outcome of a conversion of the values' target, from whether it gave a value and whether its checks held.

use super::constants::{CONVERTED, REFUSED};
use crate::fuzzing_entry_points::constants::MISMATCH;

/// `converted` or `refused` by whether the conversion gave a value, and `mismatch` where a check did not hold.
pub(super) fn outcome(converted: bool, held: bool) -> &'static str {
  match (held, converted) {
    (false, _) => MISMATCH,
    (true, true) => CONVERTED,
    (true, false) => REFUSED,
  }
}
