/*
* Copyright (c) 2026. caoccao.com Sam Cao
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

//! The flags of the budget's record of exhausted counters, a fixed-size value (plan section 7.5).

use crate::Limit;

/// Each counter that the budget keeps with its flag, in the order of `Limit`, which the record keeps.
pub const COUNTER_FLAGS: [(Limit, u8); 4] = [
  (Limit::WorkUnits, 0b0000_0001),
  (Limit::NestingDepth, 0b0000_0010),
  (Limit::Streams, 0b0000_0100),
  (Limit::Diagnostics, 0b0000_1000),
];
