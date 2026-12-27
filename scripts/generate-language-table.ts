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

// Writes the language tables of `crates/cc-media-probe/src/model/language/iso639/` and `.../language/regions/` from the
// stored ISO 639-2 code list and IANA Language Subtag Registry that `docs/specs/manifest.tsv` names, after checking
// their checksums: `node scripts/generate-language-table.ts`. Fetch them first with `node scripts/fetch-specs.ts` (plan
// Phase 3, task 10, and its reviews). A run holds the lock `target/language-table-lock/` from start to end.

import { repositoryRoot } from './checks/repository-files.ts';
import { generateLanguageTable } from './checks/specifications/language-table/generate.ts';

process.exitCode = generateLanguageTable(repositoryRoot());
