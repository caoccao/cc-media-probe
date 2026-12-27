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

// Programs, arguments, limits and messages of a fuzz run (plan section 9.5, `docs/design/test-kit.md` sections 6.4
// and 6.5).

import { RELEASE } from '../constants.ts';

/** The fuzz workspace, relative to the repository root, by component. */
export const FUZZ_WORKSPACE = ['fuzz'];
/** The fuzz workspace's manifest, relative to the repository root, by component (plan section 9.5). */
export const FUZZ_MANIFEST = [...FUZZ_WORKSPACE, 'Cargo.toml'];
/** The header of a binary's table in a Cargo manifest, one table for each fuzz target. */
export const BINARY_TABLE = '[[bin]]';
/** Starts a table's header in a Cargo manifest. */
export const TABLE_START = '[';
/** A table's `name` key with its string, which the first group holds. */
export const NAME_KEY_PATTERN = /^name\s*=\s*"([^"]*)"$/u;
/** Runs the golden tests' target, whose seed check writes the corpus when the variable below is set. The target
 * requires every feature of the library, so a run with fewer would skip it without a word. The whole target runs,
 * the golden pass before the seed check, so that no renamed test can leave the corpus unwritten unseen. */
export const SEED_CHECK_ARGUMENTS = [
  'test',
  '--quiet',
  '--locked',
  RELEASE,
  '--package',
  'cc-media-probe',
  '--all-features',
  '--test',
  'golden',
];
/** The variable that makes the seed check write the corpus. */
export const WRITE_CORPUS_VARIABLE = 'CC_MEDIA_PROBE_WRITE_CORPUS';
/** Its value; any value asks for the corpus. */
export const WRITE_CORPUS_VALUE = '1';
/** Runs a fuzz target with cargo-fuzz; the target's name follows. */
export const FUZZ_RUN_ARGUMENTS = ['fuzz', 'run'];
/** Has cargo-fuzz compile in 16 code generation units on a developer's machine: in its default of one, the compiler
 * alone passed 3 GB on the library of plan Phase 4, task 10, too much for the 4 GB that testing takes there, and in 16
 * it stays under 1.5 GB. */
export const SMALL_BUILD_ARGUMENTS = ['--codegen-units', '16'];
/** The variable that GitHub sets in every job of a workflow, whose runner has the memory for one unit, which
 * cargo-fuzz says runs somewhat faster. */
export const WORKFLOW_VARIABLE = 'GITHUB_ACTIONS';
/** The value that GitHub gives it. */
export const WORKFLOW_VALUE = 'true';
/** Separates cargo-fuzz's arguments from libFuzzer's. */
export const LIBFUZZER_SEPARATOR = '--';
/** libFuzzer's limits of every run: a 5-second timeout per input, a 1 GiB memory limit and a 1 MiB input length. */
export const RUN_LIMITS = ['-timeout=5', '-rss_limit_mb=1024', '-max_len=1048576'];
/** libFuzzer's option of a run's whole duration in seconds; the seconds follow. */
export const DURATION_OPTION = '-max_total_time=';
/** The duration of the scheduled smoke run, in minutes. */
export const DEFAULT_MINUTES = 5;
/** The longest run that the fuzz workflow accepts, in minutes: Phase 8's 4 hours, which leaves 120 of a job's 360
 * minutes for the checkout, the toolchains, cargo-fuzz, both builds, the seed check, the corpus's cache and the
 * upload of the inputs that failed, as the maintainer chose at the review of plan Phase 3, task 20. */
export const LONGEST_WORKFLOW_MINUTES = 240;
/** Seconds in a minute. */
export const SECONDS_PER_MINUTE = 60;
/** The most seconds that libFuzzer's duration takes: it keeps an integer flag in 32 bits, so a larger value wraps,
 * 2^32 + 1 seconds to a run of 1 and 15 times 2^32 to 0, a run without an end, as the second review of plan Phase 3,
 * task 20, found; 2^31 - 1 holds whether those bits are signed or not. */
export const LONGEST_LIBFUZZER_SECONDS = 2_147_483_647;
/** The longest run that a fuzz run takes, in whole minutes, whose seconds libFuzzer's duration holds. */
export const LONGEST_RUN_MINUTES = Math.floor(LONGEST_LIBFUZZER_SECONDS / SECONDS_PER_MINUTE);
/** A target's name: lowercase letters, digits and underscores, as the library names its targets. */
export const TARGET_NAME_PATTERN = /^[a-z][a-z0-9_]*$/u;
/** A whole number of minutes, from 1. */
export const MINUTES_PATTERN = /^[1-9][0-9]*$/u;
/** How the script is run. */
export const USAGE = 'usage: node scripts/fuzz.ts <target> [minutes]';
/** How the workflow's check of its duration is run. */
export const WORKFLOW_USAGE = 'usage: node scripts/fuzz-workflow-minutes.ts <minutes>';
/** A name that is no target's. */
export const BAD_TARGET = 'not a target name';
/** A name that the fuzz workspace's manifest does not declare; its targets follow. */
export const UNKNOWN_TARGET = 'not a target of fuzz/Cargo.toml, whose targets are';
/** Separates the targets in a message. */
export const TARGET_SEPARATOR = ', ';
/** A duration that is no whole number of minutes. */
export const BAD_MINUTES = 'not a whole number of minutes from 1';
/** A duration whose seconds libFuzzer's duration does not hold. */
export const TOO_LONG_FOR_LIBFUZZER = 'more minutes than libFuzzer\'s duration holds, at most';
/** A duration that the fuzz workflow's job cannot finish beside its other steps. */
export const TOO_LONG_FOR_WORKFLOW = 'more minutes than the fuzz workflow runs, at most';
/** Announces the seed check. */
export const WRITING_CORPUS = '==> the seed check, which writes the corpus';
/** Announces the run of a target. */
export const FUZZING = '==> fuzzing';
/** The unit of the announced duration. */
export const SECONDS_UNIT = 'seconds';
