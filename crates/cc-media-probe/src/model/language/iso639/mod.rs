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

//! The ISO 639-2 code list as a table of each code's primary language subtag of BCP 47 (field guide section 2,
//! "Language"; RFC 5646 section 2.2.1), which `node scripts/generate-language-table.ts` writes from the code list that
//! the manifest records, as the maintainer chose at plan Phase 3, task 10: two data tables, split at `m` to keep each
//! file within the line limit (R31), and their lookup; and, since the review of that task, the terminology codes that
//! differ from their bibliographic codes, which a legacy Matroska language refuses.

mod codes_from_m;
mod codes_through_l;
mod lookup;
mod terminology_codes;

pub(super) use lookup::{is_terminology_code, primary_subtag};
