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

// Runs one fuzz target with the limits of plan section 9.5, after the seed check has written the corpus:
// `node scripts/fuzz.ts <target> [minutes]`, five minutes by default, the scheduled smoke run's. The fuzz workflow
// runs it for each target, and a developer runs it the same way, with the fuzz workspace's nightly and cargo-fuzz
// installed (plan Phase 3, task 20).

import { fuzz } from './checks/fuzz/run.ts';
import { repositoryRoot } from './checks/repository-files.ts';

process.exitCode = fuzz(repositoryRoot(), process.argv.slice(1 + 1)) ? 0 : 1;
