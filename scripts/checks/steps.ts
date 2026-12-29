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

// The commands of the check runner's steps.

import { ALWAYS_RELEASE, RELEASE } from './constants.ts';

/** Runs the scripts' own tests with the built-in test runner; the test files follow. */
export const SCRIPT_TESTS_ARGUMENTS = ['--test'];
/** Checks the formatting of every crate. */
export const FORMATTING_ARGUMENTS = ['fmt', '--all', '--check'];
/** Lints every target of every crate with every feature. */
export const LINTS_ARGUMENTS = ['clippy', '--quiet', '--locked', RELEASE, '--workspace', '--all-targets', '--all-features'];
/** Names the manifest of a workspace other than the root's; its path follows. */
export const MANIFEST_PATH_OPTION = '--manifest-path';
/** Checks the formatting of the fuzz workspace, which `--all` leaves out, since the root workspace excludes it; the
 * manifest follows. */
export const FUZZ_FORMATTING_ARGUMENTS = ['fmt', '--check'];
/** Lints every target of the fuzz workspace with the root's pinned stable release, which needs none of the `-Z`
 * flags that cargo-fuzz passes; the manifest follows. The scheduled fuzz workflow builds and runs the targets with
 * the workspace's nightly (the maintainer's choice on 2026-12-08, plan Phase 3, task 20). */
export const FUZZ_LINTS_ARGUMENTS = ['clippy', '--quiet', '--locked', RELEASE, '--all-targets'];
/** The library's test target of the truncation and mutation sweeps, which Cargo builds, tests and lints only where a
 * command names it, since it is `test = false` and `--all-targets` passes over such a target (plan Phase 3, task 19). */
const ROBUSTNESS_TEST = ['--test', 'robustness'];
/** The sweeps' target in its package. */
const ROBUSTNESS_TARGET = ['--package', 'cc-media-probe', ...ROBUSTNESS_TEST];
/** Lints the sweeps' target with every feature. */
export const ROBUSTNESS_LINTS_ARGUMENTS = ['clippy', '--quiet', '--locked', RELEASE, '--all-features', ...ROBUSTNESS_TARGET];
/** Runs the sweeps with every feature, once, optimized even where CI builds the debug version. */
export const ROBUSTNESS_ARGUMENTS = ['test', '--quiet', '--locked', ...ALWAYS_RELEASE, '--all-features', ...ROBUSTNESS_TARGET];
/** The arguments that check the code of a published build within the repository, whose marker every other step has:
 * Cargo takes the flags of a matching `target` table in place of those of `build`, where the marker is, and only one of
 * at least one flag, so the one given changes nothing, as the release profile has no debug information either. The
 * output has a directory of its own, since the flags of the other steps differ. */
const PUBLISHED_BUILD = [
  'check',
  '--quiet',
  '--locked',
  RELEASE,
  '--config',
  'target."cfg(all())".rustflags=["-Cdebuginfo=0"]',
];
/** The published crates with every feature. */
const PUBLISHED_CRATES = ['--package', 'cc-media-probe', '--package', 'cc-media-probe-cli', '--all-features'];
/** The library alone without its default features, and then with `serde` alone, whose code needs no other feature. */
const PUBLISHED_LIBRARY = ['--package', 'cc-media-probe', '--no-default-features'];
/** The checks of the published builds, each followed by the output's option and its directory: a name that only a
 * repository build has stops them (the maintainer's review of revision 275 of plan Phase 4, task 10). */
export const PUBLISHED_BUILDS: readonly (readonly string[])[] = [
  [...PUBLISHED_BUILD, ...PUBLISHED_CRATES],
  [...PUBLISHED_BUILD, ...PUBLISHED_LIBRARY],
  [...PUBLISHED_BUILD, ...PUBLISHED_LIBRARY, '--features', 'serde'],
];
/** The checks of the tests in the unpacked package of the library, with the features of its published builds, each
 * followed by the output's option and its directory (the maintainer's choice at the review of plan revision 312). The
 * package lies below the repository, whose marker Cargo would find there too. */
export const PACKAGED_TESTS: readonly (readonly string[])[] = [
  [...PUBLISHED_BUILD, '--tests', '--all-features'],
  [...PUBLISHED_BUILD, '--tests', '--no-default-features'],
  [...PUBLISHED_BUILD, '--tests', '--no-default-features', '--features', 'serde'],
];
/** The option of Cargo that names the directory of the output. */
export const OUTPUT_OPTION = '--target-dir';
/** The directory of the published builds' output, relative to the repository root, by component. */
export const PUBLISHED_OUTPUT = ['target', 'published'];
/** Runs every test of every crate. */
export const TESTS_ARGUMENTS = ['test', '--quiet', '--locked', RELEASE, '--workspace', '--all-features'];
/** The library alone, without its default feature `zlib` and with every other feature, which a selected package
 * that depends on the library with its default features would turn back on (`docs/design/test-kit.md` section 4.3). */
const LIBRARY_WITHOUT_ZLIB = [
  '--locked',
  RELEASE,
  '--package',
  'cc-media-probe',
  '--no-default-features',
  '--features',
  'serde,tokio,futures-io',
];
/** Lints every target of the library without `zlib`, whose code only that build compiles (plan Phase 3, task 14). */
export const LINTS_WITHOUT_ZLIB_ARGUMENTS = ['clippy', '--quiet', ...LIBRARY_WITHOUT_ZLIB, '--all-targets'];
/** Lints the sweeps' target without `zlib`, which `--all-targets` passes over (plan Phase 3, task 19). */
export const ROBUSTNESS_LINTS_WITHOUT_ZLIB_ARGUMENTS = ['clippy', '--quiet', ...LIBRARY_WITHOUT_ZLIB, ...ROBUSTNESS_TEST];
/** Runs every test of the library without `zlib`, the tests of the disabled behavior among them; Cargo skips the
 * golden tests, which require the feature (plan Phase 3, task 14). */
export const TESTS_WITHOUT_ZLIB_ARGUMENTS = ['test', '--quiet', ...LIBRARY_WITHOUT_ZLIB];
/** Removes the documentation that earlier runs built. rustdoc merges what it writes into the search index that it finds,
 * which grows with every run and is read whole at the next: one of a month took more than 3.4 GB of memory to read,
 * where the documentation of the whole workspace takes 1.1 GB without it (plan revision 249). */
export const CLEAN_DOCUMENTATION_ARGUMENTS = ['clean', '--quiet', '--locked', '--doc'];
/** Builds the documentation of every crate. */
export const DOCUMENTATION_ARGUMENTS = ['doc', '--quiet', '--locked', RELEASE, '--workspace', '--no-deps', '--all-features'];
/** Packages the library without the build that verifies the package, since `cargo package` builds it in the debug
 * version alone (the maintainer's choice on 2026-12-16). Uncommitted changes are allowed, so that the check runs before
 * a commit. */
export const LIBRARY_PACKAGING_ARGUMENTS = [
  'package',
  '--quiet',
  '--locked',
  '--no-verify',
  '--allow-dirty',
  '--package',
  'cc-media-probe',
];
/** Packages both published crates in one command (Appendix C.2.1, step 3). The support crates are never selected. */
export const JOINT_PACKAGING_ARGUMENTS = [...LIBRARY_PACKAGING_ARGUMENTS, '--package', 'cc-media-probe-cli'];
/** The Rust structure check. */
export const STRUCTURE_COMMAND = 'structure';
/**
 * The duplicate-code check of R36 over the repository's Rust code, with the thresholds of `dupes.toml`. The path is
 * the repository root, given as `.` so that the exclusions of `dupes.toml` match relative paths.
 */
export const DUPLICATES_ARGUMENTS = ['dupes', '--path', '.', 'check'];
/** The target-ownership check. */
export const TARGETS_COMMAND = 'targets';
/** The type checker's entry point, relative to the repository root, by component; `npm ci` in `scripts` installs it. */
export const TYPE_CHECKER = ['scripts', 'node_modules', 'typescript', 'bin', 'tsc'];
/** The option of the type checker that names its configuration; the configuration's path follows. */
export const TYPE_CHECK_OPTION = '--project';
/** The type checker's configuration, which emits nothing, relative to the repository root, by component. */
export const TYPE_CHECK_CONFIGURATION = ['scripts', 'tsconfig.json'];
/** The duplicate-code check of the scripts, by component; `npm ci` in `scripts` installs it (R36). */
export const SCRIPT_DUPLICATES_TOOL = ['scripts', 'node_modules', 'jscpd', 'run-jscpd.js'];
/** The option of the duplicate-code check that names its configuration; the configuration's path follows. */
export const SCRIPT_DUPLICATES_CONFIGURATION_OPTION = '--config';
/** The thresholds of the duplicate-code check of the scripts, relative to the repository root, by component. */
export const SCRIPT_DUPLICATES_CONFIGURATION = ['scripts', 'jscpd.json'];
/** Leaves out the tips that the duplicate-code check prints after its result. */
export const SCRIPT_DUPLICATES_OPTIONS = ['--no-tips'];
/** The directory of the scripts, relative to the repository root, by component. */
export const SCRIPTS_DIRECTORY = ['scripts'];
/** Measures line coverage over every test of every crate and writes an LCOV report; the report's path follows. */
export const COVERAGE_ARGUMENTS = [
  'llvm-cov',
  '--quiet',
  '--locked',
  RELEASE,
  '--workspace',
  '--all-features',
  '--lcov',
  '--output-path',
];
/** The LCOV report, relative to the repository root, by component. */
export const COVERAGE_REPORT = ['target', 'coverage', 'lcov.info'];
/** The coverage check of the checks crate; the report's path follows. */
export const COVERAGE_COMMAND = 'coverage';
