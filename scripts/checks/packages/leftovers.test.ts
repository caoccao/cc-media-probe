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

// Tests of the removal of what a check leaves behind.

import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { withoutLeftovers } from './leftovers.ts';

/** Runs `check` with two directories, of which the first holds what an earlier run left, and a file beside them. */
function among(check: (directories: readonly string[], fill: () => void) => void): void {
  const root = mkdtempSync(join(tmpdir(), 'leftovers-'));
  const [first, second, other] = [join(root, 'first'), join(root, 'second'), join(root, 'other')];
  const fill = (): void =>
    [first, second].forEach((directory) => {
      mkdirSync(join(directory, 'inner'), { recursive: true });
      writeFileSync(join(directory, 'inner', 'file'), 'text');
    });
  try {
    writeFileSync(other, 'text');
    mkdirSync(first);
    writeFileSync(join(first, 'old'), 'text');
    check([first, second], fill);
    assert.deepEqual([first, second, other].map(existsSync), [false, false, true]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test('removes the directories behind work that succeeds or fails, and gives its result', () => {
  for (const result of [true, false]) {
    among((directories, fill) => {
      const given = withoutLeftovers(directories, () => {
        assert.deepEqual(directories.map(existsSync), [false, false]);
        fill();
        return result;
      });
      assert.equal(given, result);
    });
  }
});

test('removes the directories behind work that throws, and passes the error on', () => {
  among((directories, fill) => {
    const work = (): void => {
      fill();
      throw new Error('no archive');
    };
    assert.throws(() => withoutLeftovers(directories, work), /no archive/u);
  });
});
