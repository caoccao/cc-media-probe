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

//! The constants of the walker.

use crate::completeness::Part;

/// The work units that visiting one element costs (`docs/design/toy-format.md` section 2.4).
pub const ELEMENT_WORK: u64 = 1;
/// The number of stream numbers that a declaration can state, one byte's worth.
pub const STREAM_NUMBER_COUNT: usize = 256;
/// The parts that a walk finds, in the order of the parts: a walk that leaves bytes unread falls short in each.
pub const WALKED_PARTS: [Part; 3] = [Part::Discovery, Part::Tags, Part::Companions];
