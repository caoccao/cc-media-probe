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
//! The two-letter region subtags of the IANA Language Subtag Registry, which `node scripts/generate-language-table.ts`
//! writes from the registry that the manifest records, and their lookup: a legacy Matroska country is one of them (RFC
//! 9559 section 13), as the maintainer chose at the review of plan Phase 3, task 10.

mod lookup;
mod region_subtags;

pub(super) use lookup::is_region_subtag;
