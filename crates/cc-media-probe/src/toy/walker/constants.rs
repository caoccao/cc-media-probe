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

//! The constants of the walker.

use crate::completeness::Part;
use crate::toy::constants::MAXIMUM_IDENTIFIER_LENGTH;

/// The work units that visiting one element costs (`docs/design/toy-format.md` section 2.4).
pub const ELEMENT_WORK: u64 = 1;
/// The work units that one declaration of compressed declarations costs, as the `STRM` element whose body it is
/// does (plan section 7.5; `docs/design/toy-format.md` section 2.4).
#[cfg(feature = "zlib")]
pub const DECLARATION_WORK: u64 = 1;
/// The number of stream numbers that a declaration can state, one byte's worth.
pub const STREAM_NUMBER_COUNT: usize = 256;
/// The parts that a walk finds, in the order of the parts: a walk that leaves bytes unread falls short in each.
pub const WALKED_PARTS: [Part; 3] = [Part::Discovery, Part::Tags, Part::Companions];
/// The parts that a walk records reasons of, in the order of the parts: those that it finds, and the headers of a
/// stream whose packets are compressed while the `zlib` feature is off (`docs/design/toy-format.md` section 5).
pub const RECORDED_PARTS: [Part; 4] = [Part::Discovery, Part::Headers, Part::Tags, Part::Companions];
/// The bytes of a key of the identifier set: the longest validated identifier (`docs/design/toy-format.md` section
/// 2.3).
pub const KEY_LENGTH: usize = MAXIMUM_IDENTIFIER_LENGTH;
/// The key of an empty slot, which no identifier has, since every identifier has a first byte.
pub const EMPTY_SLOT: u128 = 0;
/// The slots of the identifier set's first table, a power of two.
pub const MINIMUM_SLOTS: usize = 16;
/// The factor by which the identifier set's table grows, which keeps its size a power of two.
pub const SLOT_GROWTH: usize = 2;
/// The slots that the identifier set keeps for each key, so that it never fills beyond half.
pub const SLOTS_PER_KEY: usize = 2;
