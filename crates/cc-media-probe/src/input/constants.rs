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

//! The constants of the input layer: the flags of the budget's record of exhausted counters, a fixed-size value
//! (plan section 7.5), and the internal sizes of the block cache and the forward-only window, which are no limits of
//! `Limits`. The sizes are the I/O spike's, which G3.1 took as the starting points of plan Phase 3, tasks 5 to 7, on
//! 2026-11-27 (plan Phase 3, task 2).

use crate::Limit;

/// Each counter that the budget keeps with its flag, in the order of `Limit`, which the record keeps.
pub const COUNTER_FLAGS: [(Limit, u8); 4] = [
  (Limit::WorkUnits, 0b0000_0001),
  (Limit::NestingDepth, 0b0000_0010),
  (Limit::Streams, 0b0000_0100),
  (Limit::Diagnostics, 0b0000_1000),
];

/// The bytes of one block of the block cache, 64 KiB, each block aligned to this size.
pub const BLOCK_SIZE: usize = 65_536;
/// The most blocks that the block cache holds at once.
pub const CACHED_BLOCKS: usize = 8;
/// The bytes that the forward-only window keeps behind its read position, 1 MiB.
pub const WINDOW_SIZE: usize = 1_048_576;
/// The most bytes that detection may read from a forward-only input, 64 KiB, all of which stay pinned for the walk.
pub const PREFIX_CAPACITY: usize = 65_536;
/// The bytes of one read of a forward-only input once detection is over, 64 KiB.
pub const CHUNK_SIZE: usize = 65_536;
