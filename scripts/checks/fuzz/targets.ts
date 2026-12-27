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

// The fuzz workspace's targets: the binaries that its manifest, fuzz/Cargo.toml, declares, a `[[bin]]` table for each,
// named as its target (`docs/design/test-kit.md` section 6.5), so that a run names one of them before the seed check
// rewrites the corpus.

import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { LINE_BREAK_PATTERN, TEXT_ENCODING } from '../constants.ts';
import { BINARY_TABLE, FUZZ_MANIFEST, NAME_KEY_PATTERN, TABLE_START } from './constants.ts';

/** The names of the binaries that `manifest`, the text of a Cargo manifest, declares: the first `name` of each
 * `[[bin]]` table, in their order. */
export function binaryNames(manifest: string): string[] {
  const names: string[] = [];
  let inBinary = false;
  for (const line of manifest.split(LINE_BREAK_PATTERN)) {
    const trimmed = line.trim();
    if (trimmed.startsWith(TABLE_START)) {
      inBinary = trimmed === BINARY_TABLE;
      continue;
    }
    const name = inBinary ? NAME_KEY_PATTERN.exec(trimmed)?.[1] : undefined;
    if (name !== undefined) {
      names.push(name);
      inBinary = false;
    }
  }
  return names;
}

/** The fuzz workspace's targets, which its manifest under `root` declares. */
export function fuzzTargets(root: string): string[] {
  return binaryNames(readFileSync(join(root, ...FUZZ_MANIFEST), TEXT_ENCODING));
}
