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

// A fuzz run of one target with the limits of plan section 9.5, a target that the fuzz workspace's manifest declares,
// checked before anything runs: the seed check writes the corpus first, so that the run starts from every seed that
// passed it (`docs/design/test-kit.md` section 6.4), and cargo-fuzz then runs the target in the fuzz workspace, whose
// own `rust-toolchain.toml` names the nightly that it needs (section 6.5).

import { join } from 'node:path';

import { runCommand } from '../command.ts';
import { CARGO } from '../constants.ts';
import { fuzzRun } from './arguments.ts';
import {
  DURATION_OPTION,
  FUZZ_RUN_ARGUMENTS,
  FUZZ_WORKSPACE,
  FUZZING,
  LIBFUZZER_SEPARATOR,
  RUN_LIMITS,
  SECONDS_PER_MINUTE,
  SECONDS_UNIT,
  SEED_CHECK_ARGUMENTS,
  WRITE_CORPUS_VALUE,
  WRITE_CORPUS_VARIABLE,
  WRITING_CORPUS,
} from './constants.ts';
import { fuzzTargets } from './targets.ts';

/** Writes the corpus and runs the target that `commandArguments` name; returns whether both passed. */
export function fuzz(root: string, commandArguments: readonly string[]): boolean {
  const run = fuzzRun(commandArguments, fuzzTargets(root));
  if (run.error !== undefined) {
    console.error(run.error);
    return false;
  }
  console.log(WRITING_CORPUS);
  const environment = { ...process.env, [WRITE_CORPUS_VARIABLE]: WRITE_CORPUS_VALUE };
  if (!runCommand(CARGO, SEED_CHECK_ARGUMENTS, root, environment)) {
    return false;
  }
  const seconds = run.minutes * SECONDS_PER_MINUTE;
  console.log(`${FUZZING} ${run.target}: ${seconds} ${SECONDS_UNIT}`);
  const duration = `${DURATION_OPTION}${seconds}`;
  const fuzzArguments = [...FUZZ_RUN_ARGUMENTS, run.target, LIBFUZZER_SEPARATOR, duration, ...RUN_LIMITS];
  return runCommand(CARGO, fuzzArguments, join(root, ...FUZZ_WORKSPACE));
}
