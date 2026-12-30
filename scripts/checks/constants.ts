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

// Constants that several checks share (R33): programs, arguments and messages.

import type { StdioOptions } from 'node:child_process';

/** The Cargo executable. */
export const CARGO = 'cargo';
/** The Git executable. */
export const GIT = 'git';
/** Builds the release profile: no Cargo command of the scripts builds the debug version on a developer's machine,
 * whose incremental output grows without end (the maintainer's rule of 2026-12-16, which `CLAUDE.md` states). CI
 * leaves it out through the variable below. */
export const RELEASE = '--release';
/** Builds with optimization wherever the scripts run: the robustness sweeps, whose probes are too many for a build
 * without it (plan Phase 3, task 19). The release profile does not optimize the repository's own crates. */
export const OPTIMIZED = ['--profile', 'bench'];
/** The variable, of any value, that makes the scripts' Cargo commands build the debug version, leaving `RELEASE`
 * out: CI sets it, since its runners' disks go with each job and debug builds compile several times faster (the
 * maintainer's rule of 2026-12-16). */
export const DEBUG_BUILDS_VARIABLE = 'CC_MEDIA_PROBE_DEBUG_BUILDS';
/** The group of the steps that build little or once: the scripts, the formatting, the lints, the structure, the
 * duplicate code, the documentation and the packages. */
export const GENERAL_GROUP = 'general';
/** The group of the steps that build the crates once more with settings of their own: as their users do, for fuzzing, and
 * without a compiler of another language. */
export const SEPARATE_BUILDS_GROUP = 'separate-builds';
/** The group of the tests of every crate. */
export const TESTS_GROUP = 'tests';
/** The group of the lints and tests of the library without `zlib`, and of the robustness sweeps. */
export const WITHOUT_ZLIB_GROUP = 'without-zlib';
/** The group of the coverage run and its bar. */
export const COVERAGE_GROUP = 'coverage';
/** The groups of the check run's steps, which CI runs on runners of their own, the first two on one, so that no job
 * takes an hour (the maintainer's choice on 2026-12-16). */
export const CHECK_GROUPS = [
  GENERAL_GROUP,
  SEPARATE_BUILDS_GROUP,
  TESTS_GROUP,
  WITHOUT_ZLIB_GROUP,
  COVERAGE_GROUP,
] as const;
/** The groups that a run without an argument takes, as on a developer's machine: those whose tests share one build. The
 * other groups compile everything again, with other features or instrumented, so CI alone runs them unless a command
 * line names one (the maintainer's rule of 2026-12-30). */
export const LOCAL_GROUPS = [GENERAL_GROUP, TESTS_GROUP] as const;
/** The index of the first argument of a script's command line in `process.argv`, after Node.js and the script. */
export const FIRST_ARGUMENT = 2;
/** Runs a command of the `cc-media-probe-checks` binary. */
export const CHECKS_ARGUMENTS = ['run', '--quiet', '--locked', RELEASE, '--package', 'cc-media-probe-checks', '--'];
/** Lists tracked files and new files that are not ignored, separated by NUL characters. */
export const LIST_FILES_ARGUMENTS = ['ls-files', '--cached', '--others', '--exclude-standard', '-z'];
/** Separates the file names of `git ls-files -z`. */
export const NUL_CHARACTER = '\0';
/** The milliseconds of a second. */
export const MILLISECONDS = 1000;
/** Splits text into lines. */
export const LINE_BREAK_PATTERN = /\r?\n/u;
/** The encoding of every text file. */
export const TEXT_ENCODING = 'utf8';
/** The parent directory in a path. */
export const PARENT_DIRECTORY = '..';
/** Separates a file from its line in findings. */
export const LOCATION_SEPARATOR = ':';
/** Child process streams: no input, captured output, shown errors. */
export const CAPTURED_STREAMS: StdioOptions = ['ignore', 'pipe', 'inherit'];
/** Child process streams that are shared with this process. */
export const INHERITED_STREAMS: StdioOptions = 'inherit';
/** What `typeof` gives for a string. */
export const TEXT_TYPE = 'string';
/** What `typeof` gives for an object, arrays and `null` included. */
export const OBJECT_TYPE = 'object';
/** The suffix of the scripts' test files. */
export const TEST_FILE_SUFFIX = '.test.ts';
/** The extension of TypeScript files. */
export const TYPESCRIPT_EXTENSION = '.ts';
/** The extension of Markdown files. */
export const MARKDOWN_EXTENSION = '.md';
/** The published packages (R6). */
export const PUBLISHED_PACKAGES = ['cc-media-probe', 'cc-media-probe-cli'];
/** A Git command that failed. */
export const GIT_FAILED = 'git ls-files failed; the checks need a Git working tree';
