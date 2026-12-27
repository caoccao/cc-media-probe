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

// Tests of replacing the language tables as one, under a lock with a journal, with operations that fail at a chosen
// step, as the third review of plan Phase 3, task 10, asked.

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';

import { FILE_OPERATIONS, type FileOperations } from './operations.ts';
import { replaceTables } from './replace.ts';

/** Runs `body` with a new directory and a lock in it, which are removed afterwards. */
function inDirectory(body: (directory: string, lock: string) => void): void {
  const directory = mkdtempSync(join(tmpdir(), 'replace-'));
  try {
    body(directory, join(directory, 'lock'));
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

/** Replaces `tables` of `directory` with `text` under `lock`; whether they were replaced, and the problems. */
function run(
  directory: string,
  lock: string,
  tables: readonly string[][],
  text: string,
  operations: FileOperations = FILE_OPERATIONS,
): { replaced: boolean; problems: string[] } {
  const problems: string[] = [];
  const replaced = replaceTables(
    directory,
    tables,
    lock,
    () => tables.map((table) => ({ table, text })),
    problems,
    operations,
  );
  return { replaced, problems };
}

/** The file system's operations, but a table's rename refused from the `refused`th on, and the removal of a new text's
 * file whose name starts with `stuck` refused. */
function refusing(refused: number, stuck?: string): FileOperations {
  let renames = 0;
  return {
    ...FILE_OPERATIONS,
    rename: (from, to) => {
      renames += from.endsWith('.new') ? 1 : 0;
      if (from.endsWith('.new') && renames >= refused) {
        throw new Error('rename refused');
      }
      FILE_OPERATIONS.rename(from, to);
    },
    remove: (path) => {
      if (stuck !== undefined && basename(path).startsWith(stuck) && path.endsWith('.new')) {
        throw new Error('removal refused');
      }
      FILE_OPERATIONS.remove(path);
    },
  };
}

/** The texts of `tables` in `directory`. */
function texts(directory: string, tables: readonly string[][]): string[] {
  return tables.map((table) => readFileSync(join(directory, ...table), 'utf8'));
}

/** Makes the lock `lock`, which this process holds, one that a process that has ended left. */
function endOwner(lock: string): void {
  const [owner] = readdirSync(lock).filter((name) => name.startsWith('owner.'));
  assert.ok(owner !== undefined);
  const ended = spawnSync(process.execPath, ['--version']).pid;
  renameSync(join(lock, owner), join(lock, `owner.${String(ended)}.0123456789ab`));
}

/** Runs a replacement of `tables` in `directory` with the text `new` in a process that ends after its first rename. */
function interrupt(directory: string, lock: string, tables: readonly string[][]): void {
  const replace = pathToFileURL(join(import.meta.dirname, 'replace.ts')).href;
  const operations = pathToFileURL(join(import.meta.dirname, 'operations.ts')).href;
  const code = [
    `import { replaceTables } from ${JSON.stringify(replace)};`,
    `import { FILE_OPERATIONS } from ${JSON.stringify(operations)};`,
    `const ending = { ...FILE_OPERATIONS, rename: (from, to) => {`,
    `  FILE_OPERATIONS.rename(from, to);`,
    `  if (from.endsWith('.new')) process.exit(1);`,
    `} };`,
    `const tables = ${JSON.stringify(tables)};`,
    `replaceTables(${JSON.stringify(directory)}, tables, ${JSON.stringify(lock)}, () => tables.map((table) => ({ table, text: 'new' })), [], ending);`,
  ].join('\n');
  assert.equal(spawnSync(process.execPath, ['--input-type=module', '--eval', code]).status, 1);
}

const pair = [['first'], ['second']];
const three = [['first'], ['second'], ['third']];

test('replaces every table and leaves nothing beside them', () => {
  inDirectory((directory, lock) => {
    writeFileSync(join(directory, 'first'), 'old');
    assert.deepEqual(run(directory, lock, pair, 'new'), { replaced: true, problems: [] });
    assert.deepEqual(texts(directory, pair), ['new', 'new']);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
  });
});

test('replaces nothing and keeps files it did not make where a text cannot be written', () => {
  // The third review of plan Phase 3, task 10, found a failed preparation removing two `.new` files that it never made.
  inDirectory((directory, lock) => {
    writeFileSync(join(directory, 'first'), 'old');
    writeFileSync(join(directory, 'first.new'), 'someone else');
    writeFileSync(join(directory, 'fourth.new'), 'someone else');
    const tables = [['first'], ['second'], ['missing', 'third'], ['fourth']];
    assert.equal(run(directory, lock, tables, 'new').replaced, false);
    assert.equal(readFileSync(join(directory, 'first'), 'utf8'), 'old');
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'first.new', 'fourth.new']);
  });
});

test('gives back only the tables that it replaced, so that a read-only table needs no write', () => {
  // The fourth review of plan Phase 3, task 10, found a run that failed before its first rename writing every table
  // back, which a read-only table refused, so that the run kept its journal.
  inDirectory((directory, lock) => {
    writeFileSync(join(directory, 'first'), 'old');
    writeFileSync(join(directory, 'second'), 'old');
    chmodSync(join(directory, 'first'), 0o444);
    try {
      const { replaced, problems } = run(directory, lock, [...pair, ['missing', 'third']], 'new');
      assert.equal(replaced, false);
      assert.equal(problems.length, 2);
      assert.match(problems[1] ?? '', /ENOENT/u);
      assert.deepEqual(texts(directory, pair), ['old', 'old']);
      assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
    } finally {
      chmodSync(join(directory, 'first'), 0o644);
    }
  });
});

test('gives each replaced table its bytes from before where a later rename fails', () => {
  inDirectory((directory, lock) => {
    writeFileSync(join(directory, 'first'), 'old');
    writeFileSync(join(directory, 'second'), 'old');
    const { replaced, problems } = run(directory, lock, three, 'new', refusing(3));
    assert.equal(replaced, false);
    assert.match(problems.join('\n'), /rename refused/u);
    assert.deepEqual(texts(directory, pair), ['old', 'old']);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
  });
});

test("removes a new text's file that it created where writing into it fails", () => {
  // The fourth review of plan Phase 3, task 10, found a file created by a write that then failed left behind.
  inDirectory((directory, lock) => {
    pair.forEach((table) => writeFileSync(join(directory, ...table), 'old'));
    const full: FileOperations = {
      ...FILE_OPERATIONS,
      write: () => {
        throw new Error('no space left on device');
      },
    };
    assert.equal(run(directory, lock, pair, 'new', full).replaced, false);
    assert.deepEqual(texts(directory, pair), ['old', 'old']);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
  });
});

test('undoes every step whatever another gives, and keeps the journal for what it could not undo', () => {
  // The third review of plan Phase 3, task 10, found a refused removal keeping the first table new and the second old.
  inDirectory((directory, lock) => {
    pair.forEach((table) => writeFileSync(join(directory, ...table), 'old'));
    const { replaced, problems } = run(directory, lock, pair, 'new', refusing(2, 'second'));
    assert.equal(replaced, false);
    assert.match(problems.join('\n'), /could not undo every change/u);
    assert.deepEqual(texts(directory, pair), ['old', 'old']);
    assert.ok(existsSync(join(lock, 'journal.json')));
    // The lock names this process, which runs, so another run is refused until it no longer does.
    assert.match(run(directory, lock, pair, 'newer').problems.join('\n'), /holds the lock/u);
    endOwner(lock);
    assert.deepEqual(run(directory, lock, pair, 'newer'), { replaced: true, problems: [] });
    assert.deepEqual(texts(directory, pair), ['newer', 'newer']);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
  });
});

test('refuses a run while another holds the lock, and touches nothing', () => {
  // The third review of plan Phase 3, task 10, found a stale rollback undoing an overlapping run that succeeded.
  inDirectory((directory, lock) => {
    writeFileSync(join(directory, 'first'), 'old');
    mkdirSync(lock);
    writeFileSync(join(lock, `owner.${String(process.pid)}.0123456789ab`), '');
    const { replaced, problems } = run(directory, lock, [['first']], 'new');
    assert.equal(replaced, false);
    assert.match(problems.join('\n'), /holds the lock/u);
    assert.equal(readFileSync(join(directory, 'first'), 'utf8'), 'old');
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'lock']);
  });
});

test("restores an interrupted run's tables from its journal before the next run replaces them", () => {
  // The third review of plan Phase 3, task 10, found a run ended after its first rename leaving a mixed set, whose
  // tables from before only its memory held.
  inDirectory((directory, lock) => {
    pair.forEach((table) => writeFileSync(join(directory, ...table), 'old'));
    interrupt(directory, lock, pair);
    assert.deepEqual(texts(directory, pair), ['new', 'old']);
    assert.equal(readdirSync(directory).length, 4);
    // The next run first gives both tables their bytes from before and removes the new text left behind; its own
    // rename is then refused, and it undoes itself.
    assert.equal(run(directory, lock, pair, 'newer', refusing(1)).replaced, false);
    assert.deepEqual(texts(directory, pair), ['old', 'old']);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
  });
});

test('holds the lock while it undoes an interrupted run, so that another run is refused meanwhile', () => {
  // The fourth review of plan Phase 3, task 10, found a second run taking the lock while the first restored the
  // tables, so that the second reported success and the pair ended with one of its tables and one old.
  inDirectory((directory, lock) => {
    pair.forEach((table) => writeFileSync(join(directory, ...table), 'old'));
    interrupt(directory, lock, pair);
    let other: { replaced: boolean; problems: string[] } | undefined;
    const meanwhile: FileOperations = {
      ...FILE_OPERATIONS,
      copy: (from, to) => {
        FILE_OPERATIONS.copy(from, to);
        other ??= run(directory, lock, pair, 'other');
      },
    };
    assert.deepEqual(run(directory, lock, pair, 'mine', meanwhile), { replaced: true, problems: [] });
    assert.equal(other?.replaced, false);
    assert.match(other?.problems.join('\n') ?? '', /holds the lock/u);
    assert.deepEqual(texts(directory, pair), ['mine', 'mine']);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
  });
});

test('keeps a journal that it could not undo in its place, where the next run undoes it', () => {
  // The fourth review of plan Phase 3, task 10, found a failed recovery's journal left where no run looked, so that
  // the next run took the mixed tables as its tables from before.
  inDirectory((directory, lock) => {
    pair.forEach((table) => writeFileSync(join(directory, ...table), 'old'));
    interrupt(directory, lock, pair);
    const refused: FileOperations = {
      ...FILE_OPERATIONS,
      copy: (from, to) => {
        if (to === join(directory, 'first')) {
          throw new Error('copy refused');
        }
        FILE_OPERATIONS.copy(from, to);
      },
    };
    const { replaced, problems } = run(directory, lock, pair, 'mine', refused);
    assert.equal(replaced, false);
    assert.match(problems.join('\n'), /could not all be restored[^]*copy refused/u);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'lock', 'second']);
    assert.ok(existsSync(join(lock, 'journal.json')));
    endOwner(lock);
    assert.equal(run(directory, lock, pair, 'newer', refusing(1)).replaced, false);
    assert.deepEqual(texts(directory, pair), ['old', 'old']);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
  });
});

test("retires a finished run's journal before its copies, so that no run undoes it", () => {
  // The fourth review of plan Phase 3, task 10, found a release interrupted after it removed one copy leaving the
  // journal, from which the next run restored one table and could not restore the other.
  inDirectory((directory, lock) => {
    pair.forEach((table) => writeFileSync(join(directory, ...table), 'old'));
    let interrupted = false;
    const ending: FileOperations = {
      ...FILE_OPERATIONS,
      remove: (path) => {
        if (basename(path) === 'previous-0' && !interrupted) {
          interrupted = true;
          throw new Error('interrupted');
        }
        FILE_OPERATIONS.remove(path);
      },
    };
    const { replaced, problems } = run(directory, lock, pair, 'new', ending);
    assert.equal(replaced, true);
    assert.match(problems.join('\n'), /the lock could not be removed[^]*interrupted/u);
    assert.equal(existsSync(join(lock, 'journal.json')), false);
    endOwner(lock);
    assert.equal(run(directory, lock, pair, 'newer', refusing(1)).replaced, false);
    assert.deepEqual(texts(directory, pair), ['new', 'new']);
    assert.deepEqual(readdirSync(directory).sort(), ['first', 'second']);
  });
});

test("undoes a copied checkout's interrupted run in the copy alone", () => {
  // The fourth review of plan Phase 3, task 10, found the copy's recovery writing the tables of the checkout that it was
  // copied from.
  inDirectory((directory) => {
    const [original, copy] = [join(directory, 'original'), join(directory, 'copy')];
    mkdirSync(original);
    pair.forEach((table) => writeFileSync(join(original, ...table), 'old'));
    interrupt(original, join(original, 'lock'), pair);
    cpSync(original, copy, { recursive: true });
    pair.forEach((table) => writeFileSync(join(original, ...table), 'independent'));
    assert.equal(run(copy, join(copy, 'lock'), pair, 'newer', refusing(1)).replaced, false);
    assert.deepEqual(texts(original, pair), ['independent', 'independent']);
    assert.deepEqual(texts(copy, pair), ['old', 'old']);
  });
});

test('reports the tables replaced only once their journal is gone, and undoes them otherwise', () => {
  // A journal left beside replaced tables would have the next run undo them, so a run that cannot remove it undoes
  // itself and says so.
  inDirectory((directory, lock) => {
    pair.forEach((table) => writeFileSync(join(directory, ...table), 'old'));
    const stuck: FileOperations = {
      ...FILE_OPERATIONS,
      remove: (path) => {
        if (basename(path) === 'journal.json' && existsSync(path)) {
          throw new Error('removal refused');
        }
        FILE_OPERATIONS.remove(path);
      },
    };
    const { replaced, problems } = run(directory, lock, pair, 'new', stuck);
    assert.equal(replaced, false);
    assert.match(problems.join('\n'), /not replaced[^]*removal refused[^]*lock could not be removed/u);
    assert.deepEqual(texts(directory, pair), ['old', 'old']);
    assert.ok(existsSync(join(lock, 'journal.json')));
  });
});
