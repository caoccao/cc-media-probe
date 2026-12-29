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

// The tests that the library's package ships compile there as its users compile them (plan section 9.7): without the
// repository marker, the test kit and the repository's files. The published builds compile no test, so one that needed
// any of these stopped nothing until Phase 8's tarball job (the review of plan revision 312).

import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { runCommand } from '../command.ts';
import { CARGO } from '../constants.ts';
import { LIBRARY_PACKAGING_ARGUMENTS, OUTPUT_OPTION, PACKAGED_TESTS } from '../steps.ts';
import { unpack } from './archive.ts';
import {
  ARCHIVE_DIRECTORY,
  ARCHIVE_EXTENSION,
  ARCHIVE_NAME_SEPARATOR,
  UNPACKED_DIRECTORY,
} from './constants.ts';
import { withoutLeftovers } from './leftovers.ts';

/** Packages the library of the repository at `root` into the build directory `output`, unpacks it there and compiles
 * its tests; returns whether all of that succeeded. The archive and what was unpacked of it are removed then, and what
 * Cargo built stays for the next run (the review of plan revision 313). */
export function compilePackagedTests(root: string, output: string): boolean {
  const [archives, unpacked] = [join(output, ARCHIVE_DIRECTORY), join(output, UNPACKED_DIRECTORY)];
  return withoutLeftovers([archives, unpacked], () => compilesUnpacked(root, output, archives, unpacked));
}

/** Leaves the archive in `archives`, the directory that Cargo gives it below `output`, and its files in `unpacked`. */
function compilesUnpacked(root: string, output: string, archives: string, unpacked: string): boolean {
  if (!runCommand(CARGO, [...LIBRARY_PACKAGING_ARGUMENTS, OUTPUT_OPTION, output], root)) {
    return false;
  }
  const files = readdirSync(archives).filter((name) => name.endsWith(ARCHIVE_EXTENSION));
  const names = files.flatMap((name) => unpack(readFileSync(join(archives, name)), unpacked));
  const crates = new Set(names.flatMap((name) => name.split(ARCHIVE_NAME_SEPARATOR, 1)));
  return [...crates].every((name) =>
    PACKAGED_TESTS.every((tests) => runCommand(CARGO, [...tests, OUTPUT_OPTION, output], join(unpacked, name))),
  );
}
