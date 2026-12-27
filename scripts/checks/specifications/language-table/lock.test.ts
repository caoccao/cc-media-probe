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

// Tests of the lock of a run of the language tables' generator.

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, dirname, join } from 'node:path';
import { test } from 'node:test';

import { emptyLock, isRunning, ownerProcess, releaseLock, takeLock, uniqueName } from './lock.ts';
import { FILE_OPERATIONS, type FileOperations } from './operations.ts';

/** Runs `body` with the path of a lock in a new directory, which is removed afterwards. */
function withLock(body: (lock: string) => void): void {
  const directory = mkdtempSync(join(tmpdir(), 'lock-'));
  try {
    body(join(directory, 'lock'));
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

/** The process number of a process that has ended. */
function endedProcess(): number {
  return spawnSync(process.execPath, ['--version']).pid ?? 0;
}

/** The name of an owner file of the process `owner`. */
function ownerName(owner: number, digits: string = '0123456789ab'): string {
  return `owner.${String(owner)}.${digits}`;
}

/** Makes the lock `lock` as a run whose process has ended leaves it, with a journal; the name of its owner file. */
function staleLock(lock: string): string {
  const owner = ownerName(endedProcess());
  mkdirSync(lock);
  writeFileSync(join(lock, owner), '');
  writeFileSync(join(lock, 'journal.json'), '[]');
  return owner;
}

test('gives names beside a path that differ from run to run', () => {
  const path = join('a', 'b');
  const [first, second] = [uniqueName(path), uniqueName(path)];
  assert.notEqual(first, second);
  assert.equal(dirname(first), 'a');
  assert.ok(first.startsWith(`${path}.${String(process.pid)}.`));
  assert.match(first.slice(path.length), /^\.\d+\.[0-9a-f]{12}$/u);
});

test('tells a running process from one that has ended and from a number that names no process', () => {
  assert.equal(isRunning(process.pid), true);
  assert.equal(isRunning(endedProcess()), false);
  // The fourth review of plan Phase 3, task 10, found 2^31, which `process.kill` refuses, taken as a running process.
  assert.equal(isRunning(2 ** 31), false);
});

test("reads the process of an owner file's name, and none from a name that names no process", () => {
  for (const [name, owner] of [
    ['owner.42.0123456789ab', 42],
    ['owner.2147483647.0123456789ab', 2_147_483_647],
    ['owner.2147483648.0123456789ab', undefined],
    ['owner.0.0123456789ab', undefined],
    ['owner.42.0123456789', undefined],
    ['owner', undefined],
    ['journal.json', undefined],
  ] as const) {
    assert.equal(ownerProcess(name), owner, name);
  }
});

test('takes a free lock, refuses a held one, and releases it with everything in it', () => {
  withLock((lock) => {
    const owner = takeLock(lock, FILE_OPERATIONS);
    assert.equal(ownerProcess(owner), process.pid);
    assert.deepEqual(readdirSync(lock), [owner]);
    assert.throws(() => takeLock(lock, FILE_OPERATIONS), /holds the lock: .*\(\d+\)$/u);
    writeFileSync(join(lock, 'journal.json'), '[]');
    writeFileSync(join(lock, 'previous-0'), 'old');
    releaseLock(lock, owner, FILE_OPERATIONS);
    assert.deepEqual(readdirSync(dirname(lock)), []);
  });
});

test("takes over an ended run's lock where it lies, with its journal, and leaves nothing beside it", () => {
  // The fourth review of plan Phase 3, task 10, found a lock moved aside for its recovery, so that a second run took
  // the free place while the first still restored the tables.
  withLock((lock) => {
    staleLock(lock);
    const owner = takeLock(lock, FILE_OPERATIONS);
    assert.equal(ownerProcess(owner), process.pid);
    assert.deepEqual(readdirSync(lock).sort(), ['journal.json', owner].sort());
    assert.deepEqual(readdirSync(dirname(lock)), ['lock']);
  });
});

test('lets one run alone take over a lock that an ended run left', () => {
  withLock((lock) => {
    const stale = staleLock(lock);
    let other: string | undefined;
    // Another run takes the lock over in the moment before this one renames the ended run's owner file.
    const racing: FileOperations = {
      ...FILE_OPERATIONS,
      rename: (from, to) => {
        if (from === join(lock, stale) && other === undefined) {
          other = takeLock(lock, FILE_OPERATIONS);
        }
        FILE_OPERATIONS.rename(from, to);
      },
    };
    assert.throws(() => takeLock(lock, racing), /holds the lock/u);
    assert.ok(other !== undefined);
    assert.deepEqual(readdirSync(lock).sort(), ['journal.json', other].sort());
    assert.deepEqual(readdirSync(dirname(lock)), ['lock']);
  });
});

test('takes over a lock whose owner names a number that no process has', () => {
  // The fourth review of plan Phase 3, task 10, found such a lock refusing every run.
  withLock((lock) => {
    mkdirSync(lock);
    writeFileSync(join(lock, ownerName(2 ** 31)), '');
    const owner = takeLock(lock, FILE_OPERATIONS);
    assert.deepEqual(readdirSync(lock), [owner]);
  });
});

test('takes a lock that a release left empty, and refuses one that names two owners', () => {
  withLock((lock) => {
    mkdirSync(lock);
    const owner = takeLock(lock, FILE_OPERATIONS);
    assert.deepEqual(readdirSync(lock), [owner]);
    releaseLock(lock, owner, FILE_OPERATIONS);
    mkdirSync(lock);
    writeFileSync(join(lock, ownerName(endedProcess())), '');
    writeFileSync(join(lock, ownerName(endedProcess(), 'ba9876543210')), '');
    assert.throws(() => takeLock(lock, FILE_OPERATIONS), /holds the lock: [^(]*$/u);
    assert.equal(readdirSync(lock).length, 2);
  });
});

test('removes what it made beside the lock where its owner file cannot be created', () => {
  // The fourth review of plan Phase 3, task 10, found the place where a lock is made left behind.
  withLock((lock) => {
    const full: FileOperations = {
      ...FILE_OPERATIONS,
      create: () => {
        throw new Error('no space left on device');
      },
    };
    assert.throws(() => takeLock(lock, full), /no space left/u);
    assert.deepEqual(readdirSync(dirname(lock)), []);
  });
});

test('removes the journal before anything else in the lock, and the owner file last', () => {
  // The fourth review of plan Phase 3, task 10, found a release interrupted after it removed a copy leaving the journal,
  // from which the next run restored one table and not the other.
  withLock((lock) => {
    const owner = takeLock(lock, FILE_OPERATIONS);
    for (const name of ['previous-0', 'journal.json', 'previous-1']) {
      writeFileSync(join(lock, name), '');
    }
    const removed: string[] = [];
    const recording: FileOperations = {
      ...FILE_OPERATIONS,
      remove: (path) => {
        removed.push(basename(path));
        FILE_OPERATIONS.remove(path);
      },
    };
    emptyLock(lock, owner, recording);
    assert.deepEqual(readdirSync(lock), [owner]);
    releaseLock(lock, owner, recording);
    assert.equal(removed[0], 'journal.json');
    assert.equal(removed.at(-1), owner);
    assert.deepEqual(readdirSync(dirname(lock)), []);
  });
});
