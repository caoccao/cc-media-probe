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

// Refuses a duration that the fuzz workflow cannot finish, before any of its jobs sets up:
// `node scripts/fuzz-workflow-minutes.ts <minutes>`, a whole number from 1 to 240, which leaves 120 of a job's 360
// minutes for its other steps, as the maintainer chose at the review of plan Phase 3, task 20. The workflow's first
// job runs it.

import { checkWorkflowMinutes } from './checks/fuzz/arguments.ts';

process.exitCode = checkWorkflowMinutes(process.argv.slice(1 + 1)) ? 0 : 1;
