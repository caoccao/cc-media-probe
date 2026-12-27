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

//! `iec-61834-2.md` and SMPTE ST 314: a DV frame's header block and auxiliary packs, with their mapping and details. A
//! frame takes 120,000 bytes at least, so the fixtures' checks run at the places that the sweeps visit, every byte that
//! a fixture writes and the edges of its repeats, rather than at every byte.

mod fields;
mod support;
mod walk;
