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

// Tests of the journal of a run of the language tables' generator.

import assert from 'node:assert/strict';
import {
  chmodSync,
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { attemptAll, preparedPath, recoverJournal, writeJournal } from './journal.ts';
import { FILE_OPERATIONS } from './operations.ts';

/** Runs `body` with a new directory and a lock directory in it, which are removed afterwards. */
function inDirectory(body: (directory: string, lock: string) => void): void {
  const directory = mkdtempSync(join(tmpdir(), 'journal-'));
  const lock = join(directory, 'lock');
  mkdirSync(lock);
  try {
    body(directory, lock);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

test('copies each table that has bytes into the lock and names every table by its path in the checkout', () => {
  inDirectory((directory, lock) => {
    mkdirSync(join(directory, 'tables'));
    writeFileSync(join(directory, 'tables', 'first'), 'old');
    const entries = writeJournal(directory, lock, [
      { table: ['tables', 'first'], text: 'one' },
      { table: ['tables', 'second'], text: 'two' },
    ]);
    assert.deepEqual(
      entries.map(({ previous, text }) => [previous, text]),
      [
        ['previous-0', 'one'],
        [undefined, 'two'],
      ],
    );
    assert.equal(readFileSync(join(lock, 'previous-0'), 'utf8'), 'old');
    const journal = JSON.parse(readFileSync(join(lock, 'journal.json'), 'utf8')) as Record<string, unknown>[];
    assert.deepEqual(
      journal.map((entry) => Object.keys(entry).sort()),
      [['prepared', 'previous', 'table'], ['prepared', 'table']],
    );
    assert.deepEqual(
      journal.map((entry) => entry['table']),
      [
        ['tables', 'first'],
        ['tables', 'second'],
      ],
    );
    assert.match(String(journal[0]?.['prepared']), /^first\.\d+\.[0-9a-f]{12}\.new$/u);
    assert.deepEqual(readdirSync(lock).sort(), ['journal.json', 'previous-0']);
  });
});

test('undoes an interrupted run from its journal, and nothing where it wrote none', () => {
  inDirectory((directory, lock) => {
    const tables = [['first'], ['second']];
    const [first, second] = [join(directory, 'first'), join(directory, 'second')];
    writeFileSync(first, 'old');
    const [entry] = writeJournal(
      directory,
      lock,
      tables.map((table) => ({ table, text: 'new' })),
    );
    assert.ok(entry !== undefined);
    writeFileSync(first, 'new');
    writeFileSync(second, 'new');
    writeFileSync(preparedPath(directory, entry), 'new');
    recoverJournal(directory, lock, tables, FILE_OPERATIONS);
    assert.equal(readFileSync(first, 'utf8'), 'old');
    assert.equal(existsSync(second), false);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'lock']);
    rmSync(join(lock, 'journal.json'));
    writeFileSync(first, 'kept');
    recoverJournal(directory, lock, tables, FILE_OPERATIONS);
    assert.equal(readFileSync(first, 'utf8'), 'kept');
  });
});

test('resolves each table of the journal in the checkout where the run is undone', () => {
  // The fourth review of plan Phase 3, task 10, found the recovery in a copy writing the tables of the checkout that
  // it was copied from, and leaving the copy's own as they were.
  inDirectory((directory) => {
    const [original, copy] = [join(directory, 'original'), join(directory, 'copy')];
    mkdirSync(join(original, 'lock'), { recursive: true });
    writeFileSync(join(original, 'first'), 'old');
    writeJournal(original, join(original, 'lock'), [{ table: ['first'], text: 'new' }]);
    writeFileSync(join(original, 'first'), 'new');
    cpSync(original, copy, { recursive: true });
    writeFileSync(join(original, 'first'), 'independent');
    recoverJournal(copy, join(copy, 'lock'), [['first']], FILE_OPERATIONS);
    assert.equal(readFileSync(join(original, 'first'), 'utf8'), 'independent');
    assert.equal(readFileSync(join(copy, 'first'), 'utf8'), 'old');
  });
});

test('changes nothing where the journal names a file that is not a table of this checkout', () => {
  inDirectory((directory, lock) => {
    writeFileSync(join(directory, 'first'), 'old');
    writeJournal(directory, lock, [{ table: ['first'], text: 'new' }]);
    writeFileSync(join(directory, 'first'), 'new');
    const journal = join(lock, 'journal.json');
    const [entry] = JSON.parse(readFileSync(journal, 'utf8')) as Record<string, unknown>[];
    const texts = [
      JSON.stringify([{ ...entry, table: ['..', 'first'] }]),
      JSON.stringify([{ ...entry, table: ['other'] }]),
      JSON.stringify([{ ...entry, table: 'first' }]),
      JSON.stringify([{ ...entry, prepared: join('..', 'first.1.0123456789ab.new') }]),
      JSON.stringify([{ ...entry, prepared: 'second.1.0123456789ab.new' }]),
      JSON.stringify([{ ...entry, prepared: 'first.1.0123456789ab' }]),
      JSON.stringify([{ ...entry, previous: join('..', 'previous-0') }]),
      JSON.stringify([{ ...entry, previous: 'previous-1' }]),
      JSON.stringify([entry, entry]),
      JSON.stringify([1]),
      '{}',
      '[',
    ];
    for (const text of texts) {
      writeFileSync(journal, text);
      assert.throws(
        () => recoverJournal(directory, lock, [['first']], FILE_OPERATIONS),
        /not a table of this checkout/u,
        text,
      );
      assert.equal(readFileSync(join(directory, 'first'), 'utf8'), 'new', text);
    }
  });
});

test('restores only the tables whose bytes differ from their copies', () => {
  // The fourth review of plan Phase 3, task 10, found an untouched read-only table written while a run was undone.
  inDirectory((directory, lock) => {
    const tables = [['first'], ['second']];
    const [first, second] = [join(directory, 'first'), join(directory, 'second')];
    writeFileSync(first, 'old');
    writeFileSync(second, 'old');
    writeJournal(
      directory,
      lock,
      tables.map((table) => ({ table, text: 'new' })),
    );
    writeFileSync(first, 'new');
    chmodSync(second, 0o444);
    try {
      recoverJournal(directory, lock, tables, FILE_OPERATIONS);
      assert.deepEqual([readFileSync(first, 'utf8'), readFileSync(second, 'utf8')], ['old', 'old']);
    } finally {
      chmodSync(second, 0o644);
    }
  });
});

test('runs every step whatever another gives, and gives the failures in order', () => {
  const ran: number[] = [];
  const failures = attemptAll([
    () => ran.push(1),
    () => {
      throw new Error('second');
    },
    () => ran.push(3),
    () => {
      throw new Error('fourth');
    },
  ]);
  assert.deepEqual(ran, [1, 3]);
  assert.deepEqual(
    failures.map((failure) => (failure as Error).message),
    ['second', 'fourth'],
  );
});
